//! Portable and Scoop updates from `iceblyte/portable-releases`.
//!
//! A portable zip checks the repository's release Atom feed for the newest
//! `argus-v<version>` release, downloads `argus-v<version>-windows-x64.zip`
//! and `SHA256SUMS.txt`, verifies the archive's SHA-256 and keeps it under
//! `data/updates`. Installing extracts the archive into `data/updates/staging`
//! and starts the new executable's `--argus-apply-update` helper, which waits
//! for this process to exit, replaces the program files and restarts while
//! keeping `data`.
//!
//! A Scoop installation has `data` persisted by Scoop: it only offers the
//! release and points to `scoop update argus`; it never replaces its own files.
//!
//! The upstream installer's signed update transport stays compiled for the
//! release verification CLI (`--argus-verify-update`); this fork's updater
//! does not use it.

use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::native_runtime::{Host, HostEvent, Url};
use crate::update_archive::{extract_portable_zip, parse_checksum, sha256_hex};
use crate::update_signature::{SIGNATURE, Signatures, TrustedKeys, verify_update};
use crate::update_state::{Inner, Ready};
pub use crate::update_state::{InstallError, ReleaseEntry, UpdatePhase, UpdateStatus, Updates};
use argus_core::tr;
use argus_update_signature::Artifact;
use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};

/// The fork's source repository and the release-asset repository.
pub(crate) const REPO: &str = "https://github.com/iceblyte/Argus";
pub(crate) const RELEASES_REPO: &str = "https://github.com/iceblyte/portable-releases";
const RELEASES_ATOM: &str = "https://github.com/iceblyte/portable-releases/releases.atom";
const RELEASES_DOWNLOAD: &str = "https://github.com/iceblyte/portable-releases/releases/download";
/// Public GitHub proxies that served release downloads byte for byte. Users
/// can enter their own.
pub use argus_app::config::PROXY_PRESETS;
/// Passed to the app the update helper restarts.
pub const UPDATED_ARG: &str = "--updated";
/// The updates folder inside the application data directory.
const UPDATES_DIR: &str = "updates";
const STAGING_DIR: &str = "staging";
const APPLY_FLAG: &str = "--argus-apply-update";

const FIRST_CHECK: Duration = Duration::from_secs(60);
const TICK: Duration = Duration::from_secs(3600);
const CHECK_EVERY_MS: i64 = 24 * 3600 * 1000;
const RETRY_AFTER_MS: i64 = 6 * 3600 * 1000;
const FEED_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const PROGRESS_EVERY: Duration = Duration::from_millis(250);
const MAX_FEED_BYTES: usize = 2 * 1024 * 1024;
const MAX_SUMS_BYTES: usize = 1024 * 1024;
const MAX_ARCHIVE_BYTES: usize = 512 * 1024 * 1024;
/// Bounds on the release notes a feed entry may carry.
const MAX_NOTES_BYTES: usize = 512 * 1024;
const MAX_RELEASES: usize = 50;

/// Release notes as a signed upstream manifest carries them: the exact text
/// that was signed, and its signatures. Kept for `--argus-verify-update`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SignedNotes {
    release_notes: String,
    signature: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_signature: Option<String>,
}

#[derive(Deserialize)]
struct NotesPayload {
    version: String,
    releases: Vec<ReleaseEntry>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Exit 0 means an installation, 1 a portable one; also handles the update
/// helper mode `--argus-apply-update <exe> <pid> [--hidden]`.
pub fn run_mode() -> Option<i32> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let first = args.first()?.to_string_lossy();
    if first == "--argus-updater-check" {
        return Some(if args.len() == 1 {
            i32::from(argus_app::distribution::Distribution::current().is_portable())
        } else {
            87
        });
    }
    if first == APPLY_FLAG {
        return Some(apply_update_mode(&args[1..]));
    }
    None
}

fn apply_update_mode(args: &[std::ffi::OsString]) -> i32 {
    let Some(target) = args.first().map(PathBuf::from) else {
        return 87;
    };
    let Some(pid) = args
        .get(1)
        .and_then(|value| value.to_string_lossy().parse::<u32>().ok())
    else {
        return 87;
    };
    let hidden = args
        .iter()
        .skip(2)
        .any(|arg| arg == std::ffi::OsStr::new("--hidden"));
    let ok = apply_update(&target, pid, hidden);
    if ok { 0 } else { 1 }
}

/// Waits for the running app to exit, copies the staged files beside the
/// target executable and starts it again. The new executable runs from the
/// staging folder, so it can copy its own image but cannot move it.
fn apply_update(target: &Path, pid: u32, hidden: bool) -> bool {
    wait_for_process_exit(pid);
    let Ok(helper) = std::env::current_exe() else {
        return false;
    };
    let Some(source_dir) = helper.parent() else {
        return false;
    };
    let Some(target_dir) = target.parent() else {
        return false;
    };
    let data_dir = target_dir.join(argus_app::distribution::DATA_DIR);
    let log_dir = data_dir.join("logs").join("diagnostics");
    let mut failed = false;
    let entries = match fs::read_dir(source_dir) {
        Ok(entries) => entries.flatten().collect::<Vec<_>>(),
        Err(_) => return false,
    };
    for entry in entries {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name() else {
            continue;
        };
        if name == std::ffi::OsStr::new(argus_app::distribution::DATA_DIR)
            || name.to_string_lossy().ends_with(".old")
            || name.to_string_lossy().ends_with(".tmp")
        {
            continue;
        }
        let destination = target_dir.join(name);
        let staged = destination.with_extension(format!("tmp-{}", std::process::id()));
        let copied = fs::copy(&path, &staged).and_then(|_| replace_file(&staged, &destination));
        if let Err(error) = copied {
            let _ = fs::remove_file(&staged);
            failed = true;
            write_update_log(
                &log_dir,
                &format!("replace {}: {}", destination.display(), error),
            );
        }
    }
    if failed && !target.is_file() {
        return false;
    }
    let mut command = Command::new(target);
    command.arg(UPDATED_ARG);
    if hidden {
        command.arg("--hidden");
    }
    if let Some(dir) = target.parent() {
        command.current_dir(dir);
    }
    match command.spawn() {
        Ok(_) => true,
        Err(error) => {
            write_update_log(&log_dir, &format!("restart {}: {error}", target.display()));
            false
        }
    }
}

fn write_update_log(dir: &Path, message: &str) {
    if fs::create_dir_all(dir).is_ok() {
        let path = dir.join("update.log");
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
            use std::io::Write as _;
            let _ = writeln!(file, "{message}");
        }
    }
}

fn replace_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    use windows::core::PCWSTR;
    let wide = |path: &Path| -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let src_w = wide(src);
    let dst_w = wide(dst);
    let mut last = None;
    for _ in 0..20 {
        let result = unsafe {
            MoveFileExW(
                PCWSTR(src_w.as_ptr()),
                PCWSTR(dst_w.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        match result {
            Ok(()) => return Ok(()),
            Err(error) => {
                last = Some(error);
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
    Err(last
        .map(|error| std::io::Error::from_raw_os_error(error.code().0))
        .unwrap_or_else(|| std::io::Error::other("update file replace failed")))
}

fn wait_for_process_exit(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    if let Ok(handle) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        unsafe {
            let _ = WaitForSingleObject(handle, 30_000);
            let _ = CloseHandle(handle);
        }
    }
}

/// Why this run looks for no update, as the updates card says it; None when
/// it does.
fn disabled_reason(dev_build: bool, settings_unread: bool) -> Option<String> {
    if settings_unread {
        Some(tr!("app.settingsUnread"))
    } else if dev_build {
        Some(tr!("updater.devBuild"))
    } else {
        None
    }
}

/// The updates of this run, and whether they are checked for (`start`).
pub fn init_updates(_identifier: &str, settings_unread: bool) -> (Updates, bool) {
    let distribution = argus_app::distribution::Distribution::current();
    let portable = distribution.is_portable();
    let scoop = distribution.is_scoop();
    let disabled = disabled_reason(cfg!(debug_assertions), settings_unread);
    let status = UpdateStatus {
        state: if disabled.is_some() {
            UpdatePhase::Disabled
        } else {
            UpdatePhase::Idle
        },
        error: disabled.clone(),
        portable,
        scoop,
        ..Default::default()
    };
    let restored = tokio::sync::watch::Sender::new(true);
    (
        Updates(Mutex::new(Inner::new(status)), restored),
        disabled.is_none(),
    )
}

pub fn start(app: &Host) {
    let host = app.clone();
    if std::thread::Builder::new()
        .name("argus-updates".into())
        .spawn(move || {
            let app = host;
            std::thread::sleep(FIRST_CHECK);
            loop {
                let due = app.settings().get().update_check
                    && now_ms() >= app.updates().0.lock().unwrap().next_check;
                if due {
                    crate::async_runtime::block_on(check(&app));
                }
                std::thread::sleep(TICK);
            }
        })
        .is_err()
    {
        // Nothing reads the state; checks simply never start.
    }
}

pub fn status(app: &Host) -> UpdateStatus {
    app.updates().0.lock().unwrap().status.clone()
}

fn publish(app: &Host, status: &UpdateStatus) {
    app.emit(HostEvent::UpdateStatus(status.clone()));
    let offered = status
        .version
        .as_deref()
        .filter(|_| matches!(status.state, UpdatePhase::Ready | UpdatePhase::Available));
    crate::shell::set_tray_update(app, offered);
}

fn update_status(app: &Host, f: impl FnOnce(&mut Inner)) {
    let updates = app.updates();
    let status = {
        let mut inner = updates.0.lock().unwrap();
        f(&mut inner);
        inner.status.clone()
    };
    publish(app, &status);
}

fn update_found(app: &Host, generation: u64, f: impl FnOnce(&mut Inner)) -> bool {
    let updates = app.updates();
    let status = {
        let mut inner = updates.0.lock().unwrap();
        if !inner.current(generation) {
            return false;
        }
        f(&mut inner);
        inner.status.clone()
    };
    publish(app, &status);
    true
}

pub fn reset(app: &Host) {
    let mut forgot = false;
    update_status(app, |inner| forgot = inner.reset());
    if forgot {
        discard(app);
    }
}

fn discard(app: &Host) {
    if let Some(dir) = updates_dir(app)
        && let Err(error) = fs::remove_dir_all(&dir)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        argus_core::diagnostics::file_failure("update cache cleanup", &dir, &error);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ReleaseSource {
    GitHub,
    Proxy(String),
}

impl ReleaseSource {
    fn label(&self) -> String {
        match self {
            Self::GitHub => "GitHub".into(),
            Self::Proxy(prefix) => Url::parse(prefix)
                .ok()
                .and_then(|url| url.host_str().map(str::to_owned))
                .unwrap_or_else(|| "proxy".into()),
        }
    }

    fn feed(&self) -> Result<Url, String> {
        self.via(RELEASES_ATOM)
    }

    fn asset(&self, version: &str, asset: &str) -> Result<Url, String> {
        self.via(&format!("{RELEASES_DOWNLOAD}/argus-v{version}/{asset}"))
    }

    fn via(&self, url: &str) -> Result<Url, String> {
        match self {
            Self::GitHub => Url::parse(url).map_err(|_| tr!("updater.addressInvalid")),
            Self::Proxy(prefix) => Url::parse(&format!("{prefix}{url}")).map_err(|_| {
                if prefix.starts_with("https://") {
                    tr!("updater.addressInvalid")
                } else {
                    tr!("updater.proxyInvalid")
                }
            }),
        }
    }
}

fn sources(route: crate::settings::UpdateRoute, proxy: &str) -> Vec<ReleaseSource> {
    use crate::settings::UpdateRoute;
    match route {
        UpdateRoute::Direct => vec![ReleaseSource::GitHub],
        UpdateRoute::Proxy => vec![ReleaseSource::Proxy(proxy.into())],
        UpdateRoute::Auto => {
            let mut all = vec![ReleaseSource::GitHub, ReleaseSource::Proxy(proxy.into())];
            all.extend(
                PROXY_PRESETS
                    .into_iter()
                    .filter(|preset| *preset != proxy)
                    .map(|preset| ReleaseSource::Proxy(preset.into())),
            );
            all
        }
    }
}

/// Checks that a proxy prefix is an https URL without query or fragment.
pub fn normalize_proxy(proxy: &str) -> Result<String, String> {
    let proxy = proxy.trim();
    let url = Url::parse(proxy).map_err(|_| tr!("updater.proxyInvalid"))?;
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err(tr!("updater.proxyNotHttps"));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(tr!("updater.proxyQuery"));
    }
    Ok(if proxy.ends_with('/') {
        proxy.to_string()
    } else {
        format!("{proxy}/")
    })
}

/// What kept a request from its answer, said in the interface's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestFailure {
    Timeout,
    Dns,
    Connect,
    Status(u16),
    Interrupted,
    Redirects,
    Other,
}

impl RequestFailure {
    fn of(e: &reqwest::Error) -> Self {
        if e.is_timeout() {
            Self::Timeout
        } else if e.is_dns() {
            Self::Dns
        } else if e.is_connect() {
            Self::Connect
        } else if let Some(status) = e.status() {
            Self::Status(status.as_u16())
        } else if e.is_body() || e.is_decode() {
            Self::Interrupted
        } else if e.is_redirect() {
            Self::Redirects
        } else {
            Self::Other
        }
    }

    fn text(self) -> String {
        match self {
            Self::Timeout => tr!("updater.timeout"),
            Self::Dns => tr!("updater.dnsFailed"),
            Self::Connect => tr!("updater.connectFailed"),
            Self::Status(code) => tr!("updater.httpStatus", code = code),
            Self::Interrupted => tr!("updater.interrupted"),
            Self::Redirects => tr!("updater.redirects"),
            Self::Other => tr!("updater.requestFailed"),
        }
    }
}

#[derive(Debug)]
enum Error {
    Reqwest(reqwest::Error),
    TooLarge,
}
impl Error {
    fn shown(&self) -> String {
        match self {
            Self::Reqwest(e) => RequestFailure::of(e).text(),
            Self::TooLarge => tr!("updater.requestFailed"),
        }
    }
    fn logged(&self) -> Cow<'static, str> {
        match self {
            Self::Reqwest(e) => format!(
                "http_status={:?}; timeout={}; connect={}; body={}",
                e.status().map(|s| s.as_u16()),
                e.is_timeout(),
                e.is_connect(),
                e.is_body()
            )
            .into(),
            Self::TooLarge => "update data too large".into(),
        }
    }
}
impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Reqwest(error)
    }
}

fn client(timeout: Duration) -> Result<reqwest::Client, Error> {
    Ok(reqwest::Client::builder()
        .https_only(true)
        .timeout(timeout)
        .user_agent(concat!("Argus/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

async fn read_limited<B: AsRef<[u8]>>(
    total: Option<u64>,
    mut stream: impl Stream<Item = Result<B, reqwest::Error>> + Unpin,
    limit: usize,
    mut progress: impl FnMut(usize, Option<u64>),
) -> Result<Vec<u8>, Error> {
    if total.is_some_and(|length| length > limit as u64) {
        return Err(Error::TooLarge);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        let chunk = chunk.as_ref();
        if chunk.len() > limit.saturating_sub(bytes.len()) {
            return Err(Error::TooLarge);
        }
        bytes.extend_from_slice(chunk);
        progress(chunk.len(), total);
    }
    Ok(bytes)
}

async fn fetch_bytes(url: Url, timeout: Duration, limit: usize) -> Result<Vec<u8>, Error> {
    let response = client(timeout)?.get(url).send().await?.error_for_status()?;
    let total = response.content_length();
    read_limited(total, response.bytes_stream(), limit, |_, _| {}).await
}

async fn download_bytes(
    url: Url,
    timeout: Duration,
    limit: usize,
    mut progress: impl FnMut(usize, Option<u64>),
) -> Result<Vec<u8>, Error> {
    let response = client(timeout)?.get(url).send().await?.error_for_status()?;
    let total = response.content_length();
    read_limited(total, response.bytes_stream(), limit, |len, total| {
        progress(len, total);
    })
    .await
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RemoteRelease {
    version: String,
    date: Option<time::OffsetDateTime>,
    notes: Option<String>,
}

fn xml_tag(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = text.find(&open)?;
    let after_open = text[start..].find('>')? + start + 1;
    let close = text[after_open..].find(&format!("</{tag}>"))? + after_open;
    Some(text[after_open..close].to_owned())
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .replace("&#13;", "")
        .replace("&#10;", "\n")
}

/// Turns the simple release HTML carried by the feed into Markdown for the
/// update dialog.
fn html_to_markdown(html: &str) -> String {
    let mut text = unescape_xml(html);
    for (from, to) in [
        ("<h1>", "# "),
        ("<h2>", "## "),
        ("<h3>", "### "),
        ("</h1>", "\n"),
        ("</h2>", "\n"),
        ("</h3>", "\n"),
        ("<li>", "- "),
        ("</li>", "\n"),
        ("<br>", "\n"),
        ("<br />", "\n"),
        ("<br/>", "\n"),
        ("<p>", ""),
    ] {
        text = text.replace(from, to);
    }
    text = text.replace("</ul>", "\n").replace("</ol>", "\n");
    text = text.replace("<strong>", "**").replace("</strong>", "**");
    text = text.replace("<code>", "`").replace("</code>", "`");
    // Strip remaining simple tags.
    while let Some(start) = text.find('<') {
        let Some(end) = text[start..].find('>') else {
            break;
        };
        text.replace_range(start..start + end + 1, "");
    }
    text.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn parse_atom(
    xml: &str,
    installed: &semver::Version,
    prereleases: bool,
) -> Result<Option<RemoteRelease>, Error> {
    let mut best: Option<RemoteRelease> = None;
    for entry in xml.split("<entry>").skip(1) {
        let Some(entry) = entry.split("</entry>").next() else {
            continue;
        };
        let Some(title) = xml_tag(entry, "title") else {
            continue;
        };
        let title = title.trim();
        let Some(version) = title.strip_prefix("argus-v") else {
            continue;
        };
        let Ok(parsed) = semver::Version::parse(version) else {
            continue;
        };
        if !prereleases && !parsed.pre.is_empty() {
            continue;
        }
        if parsed <= *installed {
            continue;
        }
        let date = xml_tag(entry, "updated").and_then(|value| {
            time::OffsetDateTime::parse(
                value.trim(),
                &time::format_description::well_known::Rfc3339,
            )
            .ok()
        });
        let notes = xml_tag(entry, "content")
            .map(|html| html_to_markdown(&html))
            .filter(|notes| !notes.is_empty())
            .map(|notes| {
                if notes.len() > MAX_NOTES_BYTES {
                    notes.chars().take(MAX_NOTES_BYTES).collect()
                } else {
                    notes
                }
            });
        let release = RemoteRelease {
            version: version.to_owned(),
            date,
            notes,
        };
        if best.as_ref().is_none_or(|current| {
            semver::Version::parse(&current.version).is_ok_and(|known| parsed > known)
        }) {
            best = Some(release);
        }
    }
    Ok(best)
}

fn release_entries(release: &RemoteRelease) -> Vec<ReleaseEntry> {
    let date = release
        .date
        .map(|date| {
            format!(
                "{:04}-{:02}-{:02}",
                date.year(),
                u8::from(date.month()),
                date.day()
            )
        })
        .unwrap_or_default();
    let notes = release.notes.clone().unwrap_or_default();
    let mut entries = vec![ReleaseEntry {
        version: release.version.clone(),
        date,
        notes,
        translations: Default::default(),
    }];
    entries.truncate(MAX_RELEASES);
    entries
}

struct Failed {
    shown: String,
    logged: Cow<'static, str>,
}

impl Failed {
    fn of(e: &Error) -> Self {
        Self {
            shown: e.shown(),
            logged: e.logged(),
        }
    }
}

fn join(failures: &[String]) -> String {
    failures
        .iter()
        .cloned()
        .reduce(|first, second| tr!("app.join", first = first, second = second))
        .unwrap_or_default()
}

async fn find(
    channel: crate::settings::UpdateChannel,
    source: &ReleaseSource,
) -> Result<Option<RemoteRelease>, Failed> {
    use crate::settings::UpdateChannel;
    let url = source.feed().map_err(|shown| Failed {
        shown,
        logged: "invalid update address".into(),
    })?;
    let bytes = fetch_bytes(url, FEED_TIMEOUT, MAX_FEED_BYTES)
        .await
        .map_err(|e| Failed::of(&e))?;
    let xml = String::from_utf8(bytes).map_err(|_| Failed {
        shown: tr!("updater.notFound"),
        logged: "feed is not UTF-8".into(),
    })?;
    let installed = semver::Version::parse(env!("CARGO_PKG_VERSION")).expect("package version");
    parse_atom(&xml, &installed, channel == UpdateChannel::Beta).map_err(|e| Failed::of(&e))
}

pub async fn check(app: &Host) {
    let Some(mut generation) = app.updates().0.lock().unwrap().begin_check() else {
        return;
    };
    loop {
        check_once(app, generation).await;
        let again = app.updates().0.lock().unwrap().end_check(generation);
        match again {
            Some(next) => generation = next,
            None => break,
        }
    }
}

async fn check_once(app: &Host, generation: u64) {
    let mut busy = false;
    let mut scoop = false;
    let mut portable = false;
    update_status(app, |inner| {
        busy = matches!(
            inner.status.state,
            UpdatePhase::Disabled | UpdatePhase::Installing
        );
        scoop = inner.status.scoop;
        portable = inner.status.portable;
        if !busy {
            inner.status = UpdateStatus {
                state: UpdatePhase::Checking,
                portable: inner.status.portable,
                scoop: inner.status.scoop,
                checked_at: inner.status.checked_at,
                ..Default::default()
            };
        }
    });
    if busy {
        return;
    }

    let settings = app.settings().get();
    let order = sources(settings.update_route, &settings.update_proxy);
    let mut failures = Vec::new();
    let mut causes = Vec::new();
    let mut found = None;
    for (index, source) in order.iter().enumerate() {
        match find(settings.update_channel, source).await {
            Ok(release) => {
                found = Some((index, release));
                break;
            }
            Err(e) => {
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = e.shown
                ));
                causes.push(e.logged);
            }
        }
    }

    let now = now_ms();
    let Some((index, release)) = found else {
        log::warn!("update check failed: {}", causes.join("; "));
        update_found(app, generation, |inner| {
            inner.next_check = now + RETRY_AFTER_MS;
            if inner.ready.is_none() {
                inner.status.state = UpdatePhase::Error;
                inner.status.error = Some(join(&failures));
                inner.status.checked_at = Some(now);
            }
        });
        return;
    };
    let source_label = order[index].label();
    let Some(release) = release else {
        update_found(app, generation, |inner| {
            inner.ready = None;
            inner.next_check = now + CHECK_EVERY_MS;
            inner.status = UpdateStatus {
                state: UpdatePhase::UpToDate,
                checked_at: Some(now),
                source: Some(source_label),
                portable: inner.status.portable,
                scoop: inner.status.scoop,
                ..Default::default()
            };
        });
        discard(app);
        return;
    };

    log::info!("update available: {}", release.version);
    let entries = release_entries(&release);
    let date = release.date.map(|d| d.unix_timestamp() * 1000);
    if scoop {
        update_found(app, generation, |inner| {
            inner.next_check = now + CHECK_EVERY_MS;
            inner.ready = None;
            inner.status = UpdateStatus {
                state: UpdatePhase::Available,
                version: Some(release.version.clone()),
                releases: Some(entries.clone()),
                date,
                checked_at: Some(now),
                source: Some(source_label.clone()),
                portable: true,
                scoop: true,
                ..Default::default()
            };
        });
        return;
    }

    update_found(app, generation, |inner| {
        inner.next_check = now + CHECK_EVERY_MS;
        inner.ready = None;
        inner.status = UpdateStatus {
            state: UpdatePhase::Downloading,
            version: Some(release.version.clone()),
            releases: Some(entries.clone()),
            date,
            checked_at: Some(now),
            source: Some(source_label.clone()),
            portable: true,
            scoop: false,
            ..Default::default()
        };
    });
    if !portable {
        // Installed builds are no longer distributed by this fork.
        update_found(app, generation, |inner| {
            inner.status.state = UpdatePhase::Available;
            inner.status.source = Some(source_label.clone());
        });
        return;
    }

    let zip_asset = format!("argus-v{}-windows-x64.zip", release.version);
    let mut order: Vec<_> = order[index..]
        .iter()
        .chain(&order[..index])
        .cloned()
        .collect();
    order.dedup();
    failures.clear();
    causes.clear();
    for source in order {
        let sums_url = match source.asset(&release.version, "SHA256SUMS.txt") {
            Ok(url) => url,
            Err(e) => {
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = e
                ));
                causes.push("invalid asset address".into());
                continue;
            }
        };
        let zip_url = match source.asset(&release.version, &zip_asset) {
            Ok(url) => url,
            Err(e) => {
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = e
                ));
                causes.push("invalid asset address".into());
                continue;
            }
        };
        let sums = match fetch_bytes(sums_url, DOWNLOAD_TIMEOUT, MAX_SUMS_BYTES).await {
            Ok(bytes) => String::from_utf8(bytes).unwrap_or_default(),
            Err(e) => {
                let failed = Failed::of(&e);
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = failed.shown
                ));
                causes.push(failed.logged);
                continue;
            }
        };
        let Some(expected) = parse_checksum(&sums, &zip_asset) else {
            failures.push(tr!(
                "updater.sourceFailed",
                source = source.label(),
                error = tr!("updater.notFound")
            ));
            causes.push("checksum missing".into());
            continue;
        };
        let mut received = 0usize;
        let mut last = Instant::now();
        let bytes = match download_bytes(
            zip_url,
            DOWNLOAD_TIMEOUT,
            MAX_ARCHIVE_BYTES,
            |len, total| {
                received += len;
                if last.elapsed() >= PROGRESS_EVERY {
                    last = Instant::now();
                    update_found(app, generation, |inner| {
                        inner.status.received = received as u64;
                        inner.status.total = total;
                    });
                }
            },
        )
        .await
        {
            Ok(bytes) => bytes,
            Err(e) => {
                let failed = Failed::of(&e);
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = failed.shown
                ));
                causes.push(failed.logged);
                continue;
            }
        };
        if sha256_hex(&bytes) != expected {
            failures.push(tr!(
                "updater.sourceFailed",
                source = source.label(),
                error = tr!("updater.checksumFailed")
            ));
            causes.push("checksum mismatch".into());
            continue;
        }
        let host = source.label();
        match keep(app, &release.version, &bytes, &expected) {
            Ok(ready) => {
                let total = bytes.len() as u64;
                let kept = update_found(app, generation, |inner| {
                    inner.ready = Some(ready);
                    inner.status.state = UpdatePhase::Ready;
                    inner.status.received = total;
                    inner.status.total = Some(total);
                    inner.status.source = Some(host);
                });
                if kept {
                    log::info!("update downloaded");
                } else if app.updates().0.lock().unwrap().generation != generation {
                    discard(app);
                }
                return;
            }
            Err((shown, logged)) => {
                failures.push(tr!(
                    "updater.sourceFailed",
                    source = source.label(),
                    error = shown
                ));
                causes.push(logged);
            }
        }
    }
    log::warn!("update download failed: {}", causes.join("; "));
    let error = tr!("updater.downloadFailed", error = join(&failures));
    update_found(app, generation, |inner| {
        inner.next_check = now + RETRY_AFTER_MS;
        inner.install_failed(false, None);
        inner.status.state = UpdatePhase::Error;
        inner.status.error = Some(error);
    });
}

fn updates_dir(app: &Host) -> Option<PathBuf> {
    app.path()
        .app_local_data_dir()
        .ok()
        .map(|dir| dir.join(UPDATES_DIR))
}

fn keep(
    app: &Host,
    version: &str,
    bytes: &[u8],
    sha256: &str,
) -> Result<Ready, (String, Cow<'static, str>)> {
    let dir = updates_dir(app).ok_or_else(|| {
        (
            tr!("updater.noDataFolder"),
            Cow::Borrowed("application data directory unavailable"),
        )
    })?;
    if fs::create_dir_all(&dir).is_err() {
        return Err((
            tr!("updater.noDataFolder"),
            Cow::Borrowed("update directory creation failed"),
        ));
    }
    let name = format!("argus-v{version}-windows-x64.zip");
    let path = dir.join(&name);
    let partial = path.with_extension("partial");
    let written = fs::write(&partial, bytes).and_then(|_| fs::rename(&partial, &path));
    if let Err(error) = written {
        let _ = fs::remove_file(&partial);
        argus_core::diagnostics::file_failure("update cache write", &path, &error);
        return Err((
            argus_core::os_message::io_error(&error),
            argus_core::diagnostics::failure(&error.to_string()),
        ));
    }
    Ok(Ready {
        version: version.to_owned(),
        path,
        sha256: sha256.to_owned(),
    })
}

/// Starts the staged update helper, which replaces the program files once
/// this process exits and restarts Argus. Exits this process when it started.
pub fn install(app: &Host) -> Result<(), InstallError> {
    let updates = app.updates();
    let ready = {
        let mut inner = updates.0.lock().unwrap();
        let ready = inner
            .start_install()
            .ok_or_else(|| InstallError::failed(tr!("updater.nothingReady")))?;
        let status = inner.status.clone();
        drop(inner);
        publish(app, &status);
        ready
    };
    if let Err((changed, message)) = install_ready(app, &ready) {
        log::warn!("could not start update helper: {message}");
        update_status(app, |inner| {
            inner.install_failed(changed, Some(message.clone()));
        });
        return Err(InstallError::failed(message));
    }
    crate::exit_now(app)
}

/// Returns Err((changed_on_disk, shown_message)).
fn install_ready(_app: &Host, ready: &Ready) -> Result<(), (bool, String)> {
    let bytes = match fs::read(&ready.path) {
        Ok(bytes) => bytes,
        Err(_) => return Err((true, tr!("updater.keptChanged"))),
    };
    if sha256_hex(&bytes) != ready.sha256 {
        return Err((true, tr!("updater.keptChanged")));
    }
    let Some(updates) = updates_dir(_app) else {
        return Err((false, tr!("updater.noDataFolder")));
    };
    let stage = updates.join(STAGING_DIR).join(&ready.version);
    let _ = fs::remove_dir_all(&stage);
    let top = format!("argus-v{}-windows-x64", ready.version);
    if let Err(error) = extract_portable_zip(&bytes, &top, &stage) {
        return Err((false, tr!("updater.installerFailed", error = error)));
    }
    let helper = stage.join("argus.exe");
    if !helper.is_file() {
        return Err((
            false,
            tr!("updater.installerFailed", error = "argus.exe missing"),
        ));
    }
    let target = std::env::current_exe().map_err(|e| {
        (
            false,
            tr!(
                "updater.installerFailed",
                error = argus_core::os_message::io_error(&e)
            ),
        )
    })?;
    let hidden = _app
        .get_window("main")
        .is_some_and(|w| !w.is_visible().unwrap_or(true));
    let mut command = Command::new(&helper);
    command
        .arg(APPLY_FLAG)
        .arg(&target)
        .arg(std::process::id().to_string());
    if hidden {
        command.arg("--hidden");
    }
    if let Some(dir) = stage.parent() {
        command.current_dir(dir);
    }
    if let Err(error) = command.spawn() {
        return Err((
            false,
            tr!(
                "updater.installerFailed",
                error = argus_core::os_message::io_error(&error)
            ),
        ));
    }
    log::info!("installing update");
    Ok(())
}

/// Opens the portable-releases page of `version`.
pub fn open_release_page(version: &str) -> Result<(), String> {
    if !version
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
    {
        return Err(tr!("updater.invalidVersion"));
    }
    crate::shell::open_url(&format!("{RELEASES_REPO}/releases/tag/argus-v{version}"))
}

/// Signed release notes helpers kept for the upstream release verification
/// CLI (`--argus-verify-update`).
pub(crate) fn signed_notes(raw: &serde_json::Value) -> Option<SignedNotes> {
    let mut notes = raw.get("argus")?.clone();
    if let Some(fields) = notes.as_object_mut()
        && let Some(kind) = fields.get("pqSignature").and_then(not_text)
    {
        fields.remove("pqSignature");
        argus_core::diagnostics::warn(
            "update release notes",
            format_args!("pqSignature is {kind}; taken as none"),
        );
    }
    serde_json::from_value(notes).ok()
}

fn not_text(value: &serde_json::Value) -> Option<&'static str> {
    use serde_json::Value;
    match value {
        Value::Bool(_) => Some("a boolean"),
        Value::Number(_) => Some("a number"),
        Value::Array(_) => Some("an array"),
        Value::Object(_) => Some("an object"),
        Value::String(_) | Value::Null => None,
    }
}

pub(crate) fn open_notes(
    notes: &SignedNotes,
    keys: &TrustedKeys,
    version: &str,
) -> Result<Vec<ReleaseEntry>, &'static str> {
    if notes.release_notes.len() > MAX_NOTES_BYTES {
        return Err(SIGNATURE);
    }
    let signatures = Signatures {
        minisign: &notes.signature,
        pq: notes.pq_signature.as_deref(),
    };
    verify_update(
        notes.release_notes.as_bytes(),
        signatures,
        keys,
        Artifact::ReleaseNotes,
        version,
    )?;
    let payload: NotesPayload =
        serde_json::from_str(&notes.release_notes).map_err(|_| "invalid or unsupported data")?;
    if payload.version != version {
        return Err(SIGNATURE);
    }
    let mut releases = payload.releases;
    releases.truncate(MAX_RELEASES);
    Ok(releases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_development_and_unread_settings_disable_checks() {
        assert!(disabled_reason(false, false).is_none());
        assert!(disabled_reason(true, false).is_some());
        assert!(disabled_reason(false, true).is_some());
        assert_eq!(disabled_reason(true, true), disabled_reason(false, true));
    }

    #[test]
    fn sources_follow_the_route() {
        let proxy = "https://example.org/";
        assert_eq!(
            sources(crate::settings::UpdateRoute::Direct, proxy),
            vec![ReleaseSource::GitHub]
        );
        assert_eq!(
            sources(crate::settings::UpdateRoute::Proxy, proxy),
            vec![ReleaseSource::Proxy(proxy.into())]
        );
        let auto = sources(crate::settings::UpdateRoute::Auto, PROXY_PRESETS[1]);
        assert_eq!(auto[0], ReleaseSource::GitHub);
        assert_eq!(auto[1], ReleaseSource::Proxy(PROXY_PRESETS[1].into()));
        assert_eq!(auto.len(), 2 + PROXY_PRESETS.len() - 1);
    }

    #[test]
    fn proxies_prefix_the_release_urls() {
        let feed = ReleaseSource::Proxy("https://gh-proxy.com/".into())
            .feed()
            .unwrap();
        assert_eq!(
            feed.as_str(),
            format!("https://gh-proxy.com/{RELEASES_ATOM}")
        );
        let asset = ReleaseSource::GitHub
            .asset("0.8.1", "argus-v0.8.1-windows-x64.zip")
            .unwrap();
        assert_eq!(
            asset.as_str(),
            "https://github.com/iceblyte/portable-releases/releases/download/argus-v0.8.1/argus-v0.8.1-windows-x64.zip"
        );
        assert_eq!(
            ReleaseSource::Proxy("https://gh-proxy.com/".into()).label(),
            "gh-proxy.com"
        );
    }

    #[test]
    fn proxy_addresses_are_checked() {
        assert_eq!(
            normalize_proxy(" https://p.example ").unwrap(),
            "https://p.example/"
        );
        assert!(normalize_proxy("http://p.example/").is_err());
        assert!(normalize_proxy("https://p.example/?u=").is_err());
        assert!(normalize_proxy("p.example").is_err());
    }

    #[test]
    fn atom_feed_offers_the_newest_argus_release() {
        let xml = r#"<feed>
<entry><title>autosignbjmf-v1.3.3</title><updated>2026-12-17T08:26:43Z</updated><content type="html">&lt;h2&gt;Other&lt;/h2&gt;</content></entry>
<entry><title>argus-v0.8.1</title><updated>2026-12-17T08:00:00Z</updated><content type="html">&lt;h3&gt;Fix&lt;/h3&gt;&lt;ul&gt;&lt;li&gt;&lt;strong&gt;Portable&lt;/strong&gt; update&lt;/li&gt;&lt;/ul&gt;</content></entry>
<entry><title>argus-v0.8.0</title><updated>2026-12-16T08:00:00Z</updated></entry>
</feed>"#;
        let installed = semver::Version::parse("0.8.0").unwrap();
        let found = parse_atom(xml, &installed, false).unwrap().unwrap();
        assert_eq!(found.version, "0.8.1");
        assert_eq!(found.date.unwrap().year(), 2026);
        let notes = found.notes.unwrap();
        assert!(notes.contains("### Fix"));
        assert!(notes.contains("**Portable** update"));
        assert!(
            parse_atom(xml, &semver::Version::parse("0.8.1").unwrap(), false)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn versions_compare_as_semver() {
        let newer = |a: &str, b: &str| {
            semver::Version::parse(a).unwrap() > semver::Version::parse(b).unwrap()
        };
        assert!(newer("0.2.0", "0.1.0"));
        assert!(newer("0.2.0", "0.2.0-beta.2"));
        assert!(!newer("0.1.0", "0.1.0"));
    }
}

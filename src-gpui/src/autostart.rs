//! The sign-in entry of a portable or Scoop copy: a shortcut named after the
//! product in the current account's Startup folder, pointing at the running
//! executable with `--hidden`. Nothing is written to the registry.
//!
//! The installed Argus written by the upstream installer used a `Run` value.
//! This fork keeps the read-only lookup of that installation for callers that
//! need the installed image path, but never writes or removes registry values.

use std::path::{Path, PathBuf};

use argus_core::os_message;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    IPersistFile,
};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Shell::{
    FOLDERID_Startup, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink,
};
use windows::core::{Interface, PCWSTR};

/// The entry starts Argus in the tray.
const ARGS: &str = "--hidden";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn read_registry(
    root: windows::Win32::System::Registry::HKEY,
    key: &[u16],
    name: &str,
) -> Option<String> {
    let name = wide(name);
    let mut size = 0u32;
    let query = |data: Option<*mut core::ffi::c_void>, size: &mut u32| unsafe {
        RegGetValueW(
            root,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            data,
            Some(size),
        )
    };
    if query(None, &mut size).is_err() || size > 64 * 1024 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    query(Some(buf.as_mut_ptr().cast()), &mut size).ok().ok()?;
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// `argus-taskmgr-ui.exe`, as the replacement names its copy (Argus 0.5 and
/// earlier: `argus-taskmgr-ui-<GUID>.exe`), or the name a replaced copy keeps.
pub fn is_interface_copy(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(argus_service::taskmgr::is_interface_name)
}

/// The argus.exe the upstream installer put in place: per machine, so recorded
/// under HKLM, which only administrators can read or change. Read-only.
pub(crate) fn installed(product: &str) -> Option<PathBuf> {
    let key = wide(&format!(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{product}"
    ));
    let path = install_path(
        &read_registry(HKEY_LOCAL_MACHINE, &key, "InstallLocation")?,
        &read_registry(HKEY_LOCAL_MACHINE, &key, "MainBinaryName")?,
    )?;
    path.is_file().then_some(path)
}

/// The executable an uninstall entry's InstallLocation (the installer writes
/// it quoted) and MainBinaryName name.
fn install_path(location: &str, binary: &str) -> Option<PathBuf> {
    let dir = location.trim().trim_matches('"');
    if dir.is_empty() || binary.is_empty() || binary.contains(['\\', '/']) {
        return None;
    }
    let path = Path::new(dir).join(binary);
    (!is_interface_copy(&path)).then_some(path)
}

fn startup_folder() -> Option<PathBuf> {
    let raw = unsafe { SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None) }.ok()?;
    let path = unsafe { raw.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(raw.0.cast())) };
    path.map(Into::into)
}

fn shortcut_name(product: &str) -> String {
    format!("{product}.lnk")
}

fn shortcut_path_in(folder: &Path, product: &str) -> PathBuf {
    folder.join(shortcut_name(product))
}

fn shortcut_path(product: &str) -> Option<PathBuf> {
    Some(shortcut_path_in(&startup_folder()?, product))
}

/// Writes `Argus.lnk` in `folder`, starting `exe` with `args`.
fn write_shortcut(folder: &Path, product: &str, exe: &Path, args: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| os_message::io_error(&e))?;
    let path = shortcut_path_in(folder, product);
    let parent = exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| exe.to_path_buf());
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED);
        if initialized.is_err() && initialized.0 as u32 != 0x8001_0106 {
            return Err(os_message::hresult_text(initialized.0 as u32));
        }
        let result = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(PCWSTR(wide(&exe.to_string_lossy()).as_ptr()))?;
            link.SetArguments(PCWSTR(wide(args).as_ptr()))?;
            link.SetWorkingDirectory(PCWSTR(wide(&parent.to_string_lossy()).as_ptr()))?;
            link.SetDescription(PCWSTR(wide(product).as_ptr()))?;
            link.SetIconLocation(PCWSTR(wide(&exe.to_string_lossy()).as_ptr()), 0)?;
            let file: IPersistFile = link.cast()?;
            file.Save(PCWSTR(wide(&path.to_string_lossy()).as_ptr()), true)?;
            Ok(())
        })();
        if initialized.is_ok() {
            windows::Win32::System::Com::CoUninitialize();
        }
        result.map_err(com_error)?;
    }
    Ok(path)
}

fn com_error(error: windows::core::Error) -> String {
    os_message::hresult_text(error.code().0 as u32)
}

/// Whether the current account's Startup folder holds the shortcut.
pub fn enabled(product: &str) -> bool {
    shortcut_path(product).is_some_and(|path| path.is_file())
}

pub fn enable_current(product: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| os_message::io_error(&e))?;
    let folder = startup_folder()
        .ok_or_else(|| os_message::io_error(&std::io::Error::from_raw_os_error(2)))?;
    write_shortcut(&folder, product, &exe, ARGS).map(|_| ())
}

pub fn disable(product: &str) -> Result<(), String> {
    let Some(path) = shortcut_path(product) else {
        return Ok(());
    };
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(os_message::io_error(&e)),
    }
}

#[cfg(test)]
fn read_shortcut(path: &Path) -> Option<(String, String)> {
    use windows::Win32::System::Com::STGM_READ;
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED);
        let result = (|| -> Option<(String, String)> {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            let file: IPersistFile = link.cast().ok()?;
            file.Load(PCWSTR(wide(&path.to_string_lossy()).as_ptr()), STGM_READ)
                .ok()?;
            let mut target = [0u16; 32768];
            link.GetPath(&mut target, std::ptr::null_mut(), 0).ok()?;
            let mut args = [0u16; 2048];
            let _ = link.GetArguments(&mut args);
            Some((from_wide(&target), from_wide(&args)))
        })();
        if initialized.is_ok() {
            windows::Win32::System::Com::CoUninitialize();
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn interface_copies_are_told_by_name() {
        for copy in [
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.exe",
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui.old-2.exe",
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui-d0a67540-30bd-4012-a790-1e6626c98fd5.exe",
        ] {
            assert!(is_interface_copy(Path::new(copy)), "{copy}");
            assert!(
                is_interface_copy(Path::new(&copy.to_ascii_uppercase())),
                "{copy}"
            );
        }
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus\argus.exe"
        )));
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus Privileged\argus-taskmgr-ui-x.exe"
        )));
        assert!(!is_interface_copy(Path::new(
            r"C:\Program Files\Argus Privileged\argus-taskmgr-launcher.exe"
        )));
    }

    #[test]
    fn the_installed_path_comes_from_the_uninstall_entry() {
        let installed = Some(PathBuf::from(r"C:\Program Files\Argus\argus.exe"));
        assert_eq!(
            install_path(r#""C:\Program Files\Argus""#, "argus.exe"),
            installed
        );
        assert_eq!(
            install_path(r#" "C:\Program Files\Argus\" "#, "argus.exe"),
            installed
        );
        assert_eq!(
            install_path(r"C:\Program Files\Argus", "argus.exe"),
            installed
        );
        for (location, binary) in [
            ("", "argus.exe"),
            (r#""""#, "argus.exe"),
            (r"C:\Program Files\Argus", ""),
            (r"C:\Program Files\Argus", r"..\other.exe"),
            (r"C:\Program Files\Argus", "bin/argus.exe"),
            (
                r"C:\Program Files\Argus Privileged",
                "argus-taskmgr-ui-d0a67540-30bd-4012-a790-1e6626c98fd5.exe",
            ),
        ] {
            assert_eq!(install_path(location, binary), None, "{location} {binary}");
        }
    }

    #[test]
    fn startup_shortcuts_round_trip_in_a_temporary_folder() {
        let folder = std::env::temp_dir().join(format!("argus-startup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("Argus.exe");
        fs::write(&exe, b"x").unwrap();
        let path = write_shortcut(&folder, "Argus", &exe, ARGS).unwrap();
        assert_eq!(path, folder.join("Argus.lnk"));
        assert!(path.is_file());
        let loaded = read_shortcut(&path).unwrap();
        assert_eq!(
            loaded.0.to_ascii_lowercase(),
            exe.to_string_lossy().to_ascii_lowercase()
        );
        assert!(loaded.1.contains("--hidden"));
        fs::remove_file(&path).unwrap();
        fs::remove_dir_all(&folder).unwrap();
    }
}

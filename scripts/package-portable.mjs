// Package the portable Windows release: a single-top-level-folder zip with a
// `portable` marker, licence files and SHA-256 output, plus the AGPL
// corresponding source archive from the current commit.
//
//   node scripts/package-portable.mjs [--arch x64|arm64] [--out <folder>]
//
// Build the release binary first with ARGUS_BUILD_METADATA="" so the build
// reports the plain package version.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { t } from "./lib/console-language.mjs";
import { cleanupTestProfile } from "./lib/owned-test.mjs";
import { parseArchFlag, resolveWindowsTarget, verifyPeArchitecture } from "./lib/windows-target.mjs";

const root = resolve(import.meta.dirname, "..");

export function readVersions(rootDir = root) {
  const pkg = JSON.parse(readFileSync(join(rootDir, "package.json"), "utf8"));
  const app = JSON.parse(readFileSync(join(rootDir, "resources/app.json"), "utf8"));
  const cargo = readFileSync(join(rootDir, "Cargo.toml"), "utf8");
  const match = cargo.match(/\[workspace\.package\][^[]*?\nversion = "([^"]+)"/);
  if (!match) throw new Error("Cargo.toml has no workspace package version");
  if (pkg.version !== app.version || pkg.version !== match[1]) {
    throw new Error(`Version mismatch: package.json=${pkg.version}, app.json=${app.version}, Cargo.toml=${match[1]}`);
  }
  return pkg.version;
}

export function archiveNames(version, arch = "x64") {
  const top = `argus-v${version}-windows-${arch}`;
  return {
    top,
    zip: `${top}.zip`,
    source: `argus-v${version}-source.zip`,
    sourcePrefix: `argus-v${version}-source/`,
  };
}

export function sha256(file) {
  const hash = createHash("sha256");
  const data = readFileSync(file);
  hash.update(data);
  return hash.digest("hex");
}

function readBuildInfo(binary, version) {
  const identifier = `dev.argus.taskmanager.test.portable-info-${process.pid}`;
  try {
    const result = spawnSync(
      binary,
      ["--argus-build-info", "--hidden", "--test", "--identifier", identifier],
      { encoding: "utf8", windowsHide: true, timeout: 10000 },
    );
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error(`Executable build information failed (${result.status})`);
    const info = JSON.parse(result.stdout);
    if (info.version !== version || info.build !== version || info.buildKind !== "stable") {
      throw new Error(
        `Release executable must report ${version} (stable). Build with ARGUS_BUILD_METADATA="". Got ${JSON.stringify(info)}`,
      );
    }
    return info;
  } finally {
    cleanupTestProfile(identifier);
  }
}

function run(program, args, options = {}) {
  const result = spawnSync(program, args, { cwd: root, stdio: "inherit", windowsHide: true, ...options });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${program} exited with ${result.status}`);
}

export function packagePortable(argv = process.argv.slice(2)) {
  if (process.platform !== "win32") throw new Error("Portable packaging supports Windows only.");
  const { arch: requestedArch } = parseArchFlag(argv);
  const target = resolveWindowsTarget(requestedArch);
  let outDir = null;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--out") outDir = resolve(argv[++i] ?? "");
    else if (argv[i].startsWith("--out=")) outDir = resolve(argv[i].slice("--out=".length));
  }
  const version = readVersions();
  const names = archiveNames(version, target.arch);
  const profileDir = target.cross ? join(root, "target", target.rustTarget, "release") : join(root, "target/release");
  const binary = join(profileDir, "argus.exe");
  if (!existsSync(binary)) throw new Error(`Release binary not found: ${binary}`);
  const image = readFileSync(binary);
  verifyPeArchitecture(image, target.arch);
  readBuildInfo(binary, version);

  const outputDir = outDir ?? join(profileDir, "portable");
  mkdirSync(outputDir, { recursive: true });
  const stageDir = join(outputDir, names.top);
  rmSync(stageDir, { recursive: true, force: true });
  mkdirSync(stageDir, { recursive: true });
  copyFileSync(binary, join(stageDir, "argus.exe"));
  writeFileSync(join(stageDir, "portable"), "");
  for (const file of ["LICENSE", "THIRD-PARTY-NOTICES.txt"]) {
    const source = join(root, file);
    if (!existsSync(source)) throw new Error(`Required file missing: ${file}`);
    copyFileSync(source, join(stageDir, file));
  }

  const zipPath = join(outputDir, names.zip);
  rmSync(zipPath, { force: true });
  run("tar.exe", ["-a", "-c", "-f", zipPath, "-C", outputDir, names.top]);
  const listing = spawnSync("tar.exe", ["-tf", zipPath], { encoding: "utf8", windowsHide: true });
  if (listing.error) throw listing.error;
  if (listing.status !== 0) throw new Error("Could not list the portable zip");
  const entries = listing.stdout.split(/\r?\n/).filter(Boolean);
  const files = entries.filter((entry) => !entry.endsWith("/"));
  for (const entry of entries) {
    if (entry !== `${names.top}/` && !entry.startsWith(`${names.top}/`)) {
      throw new Error(`Zip entry outside ${names.top}: ${entry}`);
    }
  }
  for (const required of ["argus.exe", "portable", "LICENSE", "THIRD-PARTY-NOTICES.txt"]) {
    if (!files.includes(`${names.top}/${required}`)) {
      throw new Error(`Portable zip is missing ${names.top}/${required}`);
    }
  }

  const sourceZip = join(outputDir, names.source);
  rmSync(sourceZip, { force: true });
  run("git", ["archive", "--format=zip", `--prefix=${names.sourcePrefix}`, "-o", sourceZip, "HEAD"]);
  if (!statSync(sourceZip).isFile()) throw new Error("Source archive was not created");

  console.log(
    `${t("便携包", "Portable zip")}: ${zipPath}\n` +
      `${t("源码包", "Source zip")}: ${sourceZip}\n` +
      `SHA-256 ${names.zip}: ${sha256(zipPath)}\n` +
      `SHA-256 ${names.source}: ${sha256(sourceZip)}`,
  );
  return { zipPath, sourceZip, top: names.top, version };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  packagePortable();
}

//! How this copy of Argus is distributed: the per-machine installation, a
//! portable folder next to a `portable` marker, or that same folder managed
//! by Scoop with its persisted `data` directory.

use std::path::{Path, PathBuf};

/// The marker file a portable release carries beside `argus.exe`.
pub const PORTABLE_MARKER: &str = "portable";
/// The data folder inside a portable folder (a Scoop `persist` entry).
pub const DATA_DIR: &str = "data";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Distribution {
    /// Installed under Program Files (or a development build without marker).
    Installed,
    Portable {
        /// `<folder>\data`, or the folder Scoop links there.
        data_dir: PathBuf,
        /// Managed by Scoop (`apps\argus\current` or a persist junction).
        scoop: bool,
    },
}

impl Distribution {
    /// The distribution of the running executable.
    pub fn current() -> Self {
        match std::env::current_exe() {
            Ok(exe) => Self::from_exe(&exe),
            Err(_) => Self::Installed,
        }
    }

    pub fn from_exe(exe: &Path) -> Self {
        let Some(folder) = exe.parent() else {
            return Self::Installed;
        };
        if !folder.join(PORTABLE_MARKER).is_file() {
            return Self::Installed;
        }
        let data_dir = folder.join(DATA_DIR);
        let scoop = is_scoop_path(folder) || persisted_by_scoop(&data_dir);
        Self::Portable { data_dir, scoop }
    }

    pub fn portable_data_dir(&self) -> Option<&Path> {
        match self {
            Self::Installed => None,
            Self::Portable { data_dir, .. } => Some(data_dir),
        }
    }

    pub fn is_portable(&self) -> bool {
        self.portable_data_dir().is_some()
    }

    pub fn is_scoop(&self) -> bool {
        matches!(self, Self::Portable { scoop: true, .. })
    }
}

fn normalized(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase()
}

/// `<scoop>\apps\argus\current` (or its version folder), as Scoop lays it out.
fn is_scoop_path(folder: &Path) -> bool {
    let text = normalized(folder);
    let parts: Vec<&str> = text.split('/').filter(|p| !p.is_empty()).collect();
    parts
        .windows(3)
        .any(|w| w[0] == "apps" && w[1] == "argus" && w[2] == "current")
        || parts
            .windows(4)
            .any(|w| w[0] == "apps" && w[1] == "argus" && w[2] != "current" && w[3] == DATA_DIR)
        || text.contains("/persist/argus/data")
}

/// Scoop's `persist: data` links the app's `data` folder to the persist store.
fn persisted_by_scoop(data_dir: &Path) -> bool {
    std::fs::canonicalize(data_dir).is_ok_and(|real| {
        let text = normalized(&real);
        text.contains("/persist/argus/data")
    })
}

#[cfg(test)]
mod tests {
    use super::{DATA_DIR, Distribution, PORTABLE_MARKER};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("argus-distribution-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_folder_without_the_marker_is_installed() {
        let dir = scratch("installed");
        let exe = dir.join("argus.exe");
        assert_eq!(Distribution::from_exe(&exe), Distribution::Installed);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_marker_puts_data_beside_the_executable() {
        let dir = scratch("portable");
        fs::write(dir.join(PORTABLE_MARKER), b"").unwrap();
        let exe = dir.join("argus.exe");
        let found = Distribution::from_exe(&exe);
        assert_eq!(
            found,
            Distribution::Portable {
                data_dir: dir.join(DATA_DIR),
                scoop: false,
            }
        );
        assert!(found.is_portable());
        assert!(!found.is_scoop());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn scoop_folders_are_recognized_by_layout() {
        let exe = Path::new(r"C:\Users\a\scoop\apps\argus\current\argus.exe");
        assert_eq!(
            Distribution::from_exe(exe),
            Distribution::Installed,
            "no marker beside the executable"
        );
        let dir = scratch("scoop");
        // Build a fake folder whose components spell apps\argus\current.
        let current = dir.join("apps").join("argus").join("current");
        fs::create_dir_all(&current).unwrap();
        fs::write(current.join(PORTABLE_MARKER), b"").unwrap();
        let found = Distribution::from_exe(&current.join("argus.exe"));
        assert_eq!(
            found,
            Distribution::Portable {
                data_dir: current.join(DATA_DIR),
                scoop: true,
            }
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

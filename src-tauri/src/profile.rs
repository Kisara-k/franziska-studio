//! Data profile: identity, directory and the exclusive lock that makes one process its owner.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

pub struct Profile {
    pub name: String,
    pub dir: PathBuf,
    _lock: File,
}

/// The profile name follows from the application identifier, which the dev and test
/// configuration overlays change. Anything else is the personal profile.
pub fn profile_name(identifier: &str) -> &'static str {
    if identifier.ends_with(".dev") {
        "dev"
    } else if identifier.ends_with(".test") {
        "test"
    } else {
        "personal"
    }
}

impl Profile {
    /// Creates the directory if needed and takes the exclusive lock. Fails when another
    /// process already owns this profile.
    pub fn open(name: &str, dir: &Path) -> Result<Profile, String> {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let lock_path = dir.join("profile.lock");
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| format!("cannot open {}: {e}", lock_path.display()))?;
        lock.try_lock()
            .map_err(|_| format!("profile '{name}' is already in use by another process"))?;
        Ok(Profile {
            name: name.to_string(),
            dir: dir.to_path_buf(),
            _lock: lock,
        })
    }

    pub fn db_path(&self) -> PathBuf {
        self.dir.join("franziska.db")
    }

    pub fn characters_dir(&self) -> PathBuf {
        self.dir.join("characters")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.dir.join("backups")
    }

    #[allow(dead_code)]
    pub fn models_dir(&self) -> PathBuf {
        self.dir.join("models")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifier_selects_profile() {
        assert_eq!(profile_name("studio.franziska.app"), "personal");
        assert_eq!(profile_name("studio.franziska.app.dev"), "dev");
        assert_eq!(profile_name("studio.franziska.app.test"), "test");
    }

    #[test]
    fn second_open_of_same_profile_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let first = Profile::open("test", dir.path()).unwrap();
        assert!(Profile::open("test", dir.path()).is_err());
        drop(first);
        assert!(Profile::open("test", dir.path()).is_ok());
    }

    #[test]
    fn profiles_use_separate_files() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let pa = Profile::open("personal", a.path()).unwrap();
        let pb = Profile::open("dev", b.path()).unwrap();
        assert_ne!(pa.db_path(), pb.db_path());
    }
}

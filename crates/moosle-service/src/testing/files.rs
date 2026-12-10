use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use moosle_core::{AccountId, CourseFile, FileStore, Result};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A file store in its own temporary folder, deleted when it is dropped.
///
/// Each account's copies sit in a folder named after its username.
pub(crate) struct FakeFiles {
    pub root: PathBuf,
}

impl Default for FakeFiles {
    fn default() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("moosle-files-{}-{n}", std::process::id()));
        Self { root }
    }
}

impl Drop for FakeFiles {
    fn drop(&mut self) {
        // Only test scratch space is lost if this fails.
        if let Err(e) = std::fs::remove_dir_all(&self.root) {
            assert_eq!(e.kind(), std::io::ErrorKind::NotFound, "{e}");
        }
    }
}

impl FakeFiles {
    fn account_dir(&self, account: &AccountId) -> PathBuf {
        let user = account.as_str().split('@').next().unwrap();
        self.root.join(user)
    }
}

impl FileStore for FakeFiles {
    fn place(
        &self,
        account: &AccountId,
        module: i64,
        file: &CourseFile,
    ) -> Result<(PathBuf, bool)> {
        let dir = self
            .account_dir(account)
            .join(module.to_string())
            .join(file.modified.to_string());
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(&file.name);
        let there = path.exists();
        Ok((path, there))
    }

    fn save_copy(
        &self,
        source: &Path,
        folder: &Path,
        subfolder: &str,
        name: &str,
    ) -> Result<PathBuf> {
        let folder = folder.join(subfolder);
        std::fs::create_dir_all(&folder).unwrap();
        let dest = folder.join(name);
        std::fs::copy(source, &dest).unwrap();
        Ok(dest)
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        let dir = self.account_dir(account);
        if dir.exists() {
            std::fs::remove_dir_all(dir).unwrap();
        }
        Ok(())
    }
}

use std::io;
use std::path::{Path, PathBuf};

use moosle_core::{AccountId, CourseFile, Error, FileStore, Result};

// Names Windows keeps for devices, which no file may take, whatever its extension.
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Keeps the course files the user opened under `files/` in the app's local
/// data folder.
///
/// Each account has its own folder, named by its id in hexadecimal so any id
/// is a valid name. Inside it, a file sits at
/// `<module>/<modified>/<folders…>/<name>`, every part made safe by
/// [`safe_name`].
pub struct LocalFileStore {
    root: PathBuf,
}

impl LocalFileStore {
    pub fn new(local_dir: &Path) -> Self {
        Self {
            root: local_dir.join("files"),
        }
    }

    // Where every account's files are, for letting the window load them.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn account_dir(&self, account: &AccountId) -> PathBuf {
        let hex: String = account
            .as_str()
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        self.root.join(hex)
    }
}

impl FileStore for LocalFileStore {
    fn place(
        &self,
        account: &AccountId,
        module: i64,
        file: &CourseFile,
    ) -> Result<(PathBuf, bool)> {
        let mut dir = self
            .account_dir(account)
            .join(module.to_string())
            .join(file.modified.to_string());
        for part in file.path.split('/').filter(|p| !p.is_empty()) {
            dir.push(safe_name(part));
        }
        std::fs::create_dir_all(&dir).map_err(|e| failed(&dir, &e))?;
        let path = dir.join(safe_name(&file.name));
        let there = path.is_file();
        Ok((path, there))
    }

    fn save_copy(
        &self,
        source: &Path,
        folder: &Path,
        subfolder: &str,
        name: &str,
    ) -> Result<PathBuf> {
        let folder = &folder.join(safe_name(subfolder));
        std::fs::create_dir_all(folder).map_err(|e| failed(folder, &e))?;
        let name = safe_name(name);
        let (stem, extension) = match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{ext}")),
            _ => (name.clone(), String::new()),
        };
        for n in 1..1000 {
            let candidate = if n == 1 {
                folder.join(&name)
            } else {
                folder.join(format!("{stem} ({n}){extension}"))
            };
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
            {
                Ok(_) => {
                    std::fs::copy(source, &candidate).map_err(|e| failed(&candidate, &e))?;
                    return Ok(candidate);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(failed(&candidate, &e)),
            }
        }
        Err(Error::Storage(format!(
            "{} already holds too many copies of {name}.",
            folder.display()
        )))
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        let dir = self.account_dir(account);
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(failed(&dir, &e)),
        }
    }
}

// A name from the site made safe as one file or folder name on every
// platform: no separators or characters Windows forbids, no trailing dots or
// spaces, not "." or "..", and not a name Windows keeps for devices.
pub fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']);
    let stem = trimmed.split('.').next().unwrap_or_default();
    if trimmed.is_empty() {
        "_".into()
    } else if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(stem)) {
        format!("_{trimmed}")
    } else {
        trimmed.to_string()
    }
}

fn failed(path: &Path, error: &io::Error) -> Error {
    Error::Storage(format!(
        "Could not save files in {}: {error}",
        path.display()
    ))
}

#[cfg(test)]
mod tests {
    use moosle_core::SiteUrl;

    use super::*;

    fn file(name: &str, path: &str) -> CourseFile {
        CourseFile {
            name: name.into(),
            path: path.into(),
            size: 1,
            mime: String::new(),
            modified: 5,
            url: String::new(),
        }
    }

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("moosle-files-{name}-{}", std::process::id()))
    }

    #[test]
    fn makes_names_from_the_site_safe() {
        assert_eq!(safe_name("Lab 1: intro?.pdf"), "Lab 1_ intro_.pdf");
        assert_eq!(safe_name("../../etc/passwd"), ".._.._etc_passwd");
        assert_eq!(safe_name(".."), "_");
        assert_eq!(safe_name("notes. "), "notes");
        assert_eq!(safe_name("con.txt"), "_con.txt");
        assert_eq!(safe_name("week\u{0}1"), "week_1");
    }

    #[test]
    fn keeps_each_files_copy_inside_the_accounts_folder() {
        let root = temp("place");
        let store = LocalFileStore::new(&root);
        let account = AccountId::new(&SiteUrl::parse("s.test").unwrap(), "me");
        let (path, there) = store
            .place(&account, 7, &file("a.pdf", "/../images/"))
            .unwrap();
        assert!(!there);
        assert!(path.starts_with(root.join("files")));
        let tail = ["7", "5", "_", "images", "a.pdf"]
            .iter()
            .collect::<PathBuf>();
        assert!(path.ends_with(tail), "{}", path.display());
        assert!(path.parent().unwrap().is_dir());
        std::fs::write(&path, "x").unwrap();
        assert!(
            store
                .place(&account, 7, &file("a.pdf", "/../images/"))
                .unwrap()
                .1
        );
        store.forget(&account).unwrap();
        assert!(!path.exists());
        store.forget(&account).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_copy_never_replaces_a_file_already_there() {
        let root = temp("copy");
        let store = LocalFileStore::new(&root);
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("source");
        std::fs::write(&source, "new").unwrap();
        let first = store.save_copy(&source, &root, "../out", "a.pdf").unwrap();
        let second = store.save_copy(&source, &root, "../out", "a.pdf").unwrap();
        assert_eq!(first, root.join(".._out").join("a.pdf"));
        assert_eq!(second, root.join(".._out").join("a (2).pdf"));
        assert_eq!(std::fs::read_to_string(second).unwrap(), "new");
        std::fs::remove_dir_all(&root).unwrap();
    }
}

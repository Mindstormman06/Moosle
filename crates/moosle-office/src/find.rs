use std::env;
use std::path::{Path, PathBuf};

// The names LibreOffice's program goes by on the PATH.
#[cfg(target_os = "windows")]
const NAMES: &[&str] = &["soffice.exe"];
#[cfg(not(target_os = "windows"))]
const NAMES: &[&str] = &["soffice", "libreoffice"];

// Where LibreOffice's program is, if it's installed: in the place its
// installer puts it, or else on the PATH.
pub(crate) fn soffice() -> Option<PathBuf> {
    installed()
        .into_iter()
        .chain(on_path())
        .find(|path| path.is_file())
}

fn on_path() -> Vec<PathBuf> {
    let Some(path) = env::var_os("PATH") else {
        return Vec::new();
    };
    env::split_paths(&path)
        .flat_map(|dir| NAMES.iter().map(move |name| dir.join(name)))
        .collect()
}

#[cfg(target_os = "windows")]
fn installed() -> Vec<PathBuf> {
    ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(env::var_os)
        .map(|dir| {
            Path::new(&dir)
                .join("LibreOffice")
                .join("program")
                .join("soffice.exe")
        })
        .collect()
}

#[cfg(target_os = "macos")]
fn installed() -> Vec<PathBuf> {
    let app = Path::new("LibreOffice.app/Contents/MacOS/soffice");
    let mut places = vec![Path::new("/Applications").join(app)];
    if let Some(home) = env::var_os("HOME") {
        places.push(Path::new(&home).join("Applications").join(app));
    }
    places
}

#[cfg(target_os = "linux")]
fn installed() -> Vec<PathBuf> {
    let mut places: Vec<PathBuf> = [
        "/usr/lib/libreoffice/program/soffice",
        "/usr/lib64/libreoffice/program/soffice",
        "/snap/bin/libreoffice",
        "/var/lib/flatpak/exports/bin/org.libreoffice.LibreOffice",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    // LibreOffice's own packages install to /opt/libreoffice<version>.
    if let Ok(entries) = std::fs::read_dir("/opt") {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|dir| {
                dir.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("libreoffice"))
            })
            .map(|dir| dir.join("program").join("soffice"))
            .collect();
        versions.sort_by(|a, b| b.cmp(a));
        places.extend(versions);
    }
    places
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn installed() -> Vec<PathBuf> {
    Vec::new()
}

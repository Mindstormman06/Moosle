mod find;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use moosle_core::{DocumentConverter, Error, Result};
use tokio::process::Command;
use tokio::sync::Mutex;
use url::Url;

// A cold start of LibreOffice and a large deck can take a while; past this,
// something is stuck.
const TIME_LIMIT: Duration = Duration::from_secs(120);

/// LibreOffice, run headless to turn office files into PDFs.
///
/// It runs with a profile of its own under Moosle's local data, so it never
/// touches the user's LibreOffice settings and never waits on a LibreOffice
/// window they have open. One conversion runs at a time, since LibreOffice
/// can't share a profile between two processes.
pub struct LibreOffice {
    profile: PathBuf,
    running: Mutex<()>,
}

impl LibreOffice {
    pub fn new(local_dir: &Path) -> Self {
        Self {
            profile: local_dir.join("office-profile"),
            running: Mutex::new(()),
        }
    }

    fn command(&self, program: &Path, source: &Path, folder: &Path) -> Result<Command> {
        let profile = Url::from_directory_path(&self.profile).map_err(|()| {
            Error::Platform(format!(
                "{} isn't a folder LibreOffice can use.",
                self.profile.display()
            ))
        })?;
        let mut command = Command::new(program);
        command
            .arg(format!("-env:UserInstallation={profile}"))
            .args([
                "--headless",
                "--norestore",
                "--nolockcheck",
                "--convert-to",
                "pdf",
                "--outdir",
            ])
            .arg(folder)
            .arg(source)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        hide_window(&mut command);
        Ok(command)
    }
}

// LibreOffice is a console program on Windows; without this a console window
// would flash up for each file.
#[cfg(target_os = "windows")]
fn hide_window(command: &mut Command) {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(target_os = "windows"))]
fn hide_window(_command: &mut Command) {}

// Where LibreOffice writes the PDF of `source`: its name with a .pdf ending.
fn pdf_path(source: &Path, folder: &Path) -> Result<PathBuf> {
    let name = source
        .file_name()
        .ok_or_else(|| Error::InvalidInput(format!("{} has no file name.", source.display())))?;
    Ok(folder.join(Path::new(name).with_extension("pdf")))
}

impl DocumentConverter for LibreOffice {
    fn available(&self) -> bool {
        find::soffice().is_some()
    }

    async fn to_pdf(&self, source: &Path, folder: &Path) -> Result<PathBuf> {
        let program = find::soffice()
            .ok_or_else(|| Error::Unavailable("LibreOffice isn't installed.".into()))?;
        let output = pdf_path(source, folder)?;
        let _one_at_a_time = self.running.lock().await;
        std::fs::create_dir_all(folder)
            .map_err(|e| Error::Storage(format!("Could not make {}: {e}", folder.display())))?;
        let run = self.command(&program, source, folder)?.output();
        let finished = tokio::time::timeout(TIME_LIMIT, run)
            .await
            .map_err(|_| Error::Platform("LibreOffice took too long to convert the file.".into()))?
            .map_err(|e| Error::Platform(format!("Could not start LibreOffice: {e}")))?;
        if finished.status.success() && output.is_file() {
            return Ok(output);
        }
        let said = String::from_utf8_lossy(&finished.stderr);
        log::warn!(
            "LibreOffice could not convert {}: {} {said}",
            source.display(),
            finished.status
        );
        Err(Error::Platform(
            "LibreOffice could not convert this file.".into(),
        ))
    }
}

#[cfg(test)]
mod tests;

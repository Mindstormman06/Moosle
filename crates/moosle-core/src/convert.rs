use std::future::Future;
use std::path::{Path, PathBuf};

use crate::error::Result;

/// Turns office files Moosle can't draw itself, such as slides and
/// spreadsheets, into PDFs it can.
///
/// `available` says whether the program that converts is installed right now,
/// since the user may install it while Moosle runs. `to_pdf` writes the PDF
/// into `folder`, named as the source with a `.pdf` ending, and returns where
/// it went.
pub trait DocumentConverter: Send + Sync {
    fn available(&self) -> bool;

    fn to_pdf(&self, source: &Path, folder: &Path) -> impl Future<Output = Result<PathBuf>> + Send;
}

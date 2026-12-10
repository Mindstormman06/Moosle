// Switches that let tests drive a development build without touching the
// user's own copy of Moosle. Release builds have none of them.

use std::path::PathBuf;

// MOOSLE_DATA_DIR keeps accounts, settings, the cache and the log in that
// folder instead of the user's, and lets the build run beside the user's own copy.
#[cfg(debug_assertions)]
pub(crate) fn data_dir() -> Option<PathBuf> {
    std::env::var_os("MOOSLE_DATA_DIR").map(PathBuf::from)
}

#[cfg(not(debug_assertions))]
pub(crate) fn data_dir() -> Option<PathBuf> {
    None
}

// MOOSLE_NO_BROWSER logs the links and files Moosle would open in other apps
// instead of opening them.
#[cfg(debug_assertions)]
pub(crate) fn browser_disabled() -> bool {
    std::env::var_os("MOOSLE_NO_BROWSER").is_some()
}

#[cfg(not(debug_assertions))]
pub(crate) fn browser_disabled() -> bool {
    false
}

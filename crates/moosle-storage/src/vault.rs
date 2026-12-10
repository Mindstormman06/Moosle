use moosle_core::{Error, Result, Token};

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
const SERVICE: &str = "app.moosle.desktop";

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub(crate) fn read(account: &str) -> Result<Option<Token>> {
    match entry(account)?.get_password() {
        Ok(secret) => Ok(Some(Token::from_secret(&secret))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(vault_error(&e)),
    }
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub(crate) fn write(account: &str, token: &Token) -> Result<()> {
    entry(account)?
        .set_password(&token.to_secret())
        .map_err(|e| vault_error(&e))
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub(crate) fn delete(account: &str) -> Result<()> {
    match entry(account)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(vault_error(&e)),
    }
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn entry(account: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, account).map_err(|e| vault_error(&e))
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn vault_error(error: &keyring::Error) -> Error {
    Error::Storage(format!("The system credential store failed: {error}"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub(crate) fn read(_account: &str) -> Result<Option<Token>> {
    Ok(None)
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub(crate) fn write(_account: &str, _token: &Token) -> Result<()> {
    Err(Error::Storage(
        "Staying signed in is not available on this platform.".into(),
    ))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub(crate) fn delete(_account: &str) -> Result<()> {
    Ok(())
}

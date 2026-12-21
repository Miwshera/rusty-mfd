//! The game passphrase in the OS keyring: Windows Credential Manager, the Secret Service on Linux
//! or the macOS Keychain. It is never written to the config and never logged.
//!
//! The entry is per game address, because each game installation has its own passphrase.

const SERVICE: &str = "rusty-mfd";

fn entry(game_addr: &str) -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, &format!("game-passphrase:{game_addr}"))
}

/// The stored passphrase for `game_addr`, or `None` if there is none or no keyring is available.
#[must_use]
pub fn load(game_addr: &str) -> Option<String> {
    match entry(game_addr).and_then(|e| e.get_password()) {
        Ok(p) => Some(p),
        Err(keyring::Error::NoEntry) => None,
        Err(e) => {
            tracing::warn!("cannot read the passphrase from the OS keyring: {e}");
            None
        }
    }
}

/// Stores the passphrase for `game_addr`. Fails when the system has no keyring, for example a
/// Linux server without a Secret Service.
pub fn store(game_addr: &str, passphrase: &str) -> keyring::Result<()> {
    entry(game_addr)?.set_password(passphrase)
}

/// Removes the stored passphrase. Removing a missing one is not an error.
pub fn delete(game_addr: &str) -> keyring::Result<()> {
    match entry(game_addr)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e),
    }
}

//! Start only what we signed.
//!
//! The firmware checks flint and the Linux kernel. It checks no other file,
//! so flint does that itself. The fingerprint of `flint.txt` is a part of
//! flint, and `flint.txt` holds the fingerprints of the other files. So the
//! signature on flint covers them all.

use crate::disk::Reason;
use flint::sha256::Fingerprint;

/// Filled in by `cargo run -- sign` when it builds flint. The flint that
/// `cargo run -- start` builds has nothing here, and checks nothing.
const SETTINGS: Option<&str> = option_env!("FLINT_SETTINGS");

/// Is this the `flint.txt` that flint was built for?
pub fn check_settings(text: &str) -> Result<(), Reason> {
    match SETTINGS {
        Some(expected) if !is(text.as_bytes(), expected) => {
            Err("flint.txt has been changed since it was signed")
        }
        _ => Ok(()),
    }
}

/// Is this the file that `flint.txt` means?
pub fn check(file: &[u8], expected: &str) -> Result<(), Reason> {
    if SETTINGS.is_none() {
        return Ok(());
    }
    if expected.is_empty() {
        return Err("flint.txt has no fingerprint for a file");
    }
    if !is(file, expected) {
        return Err("a file has been changed since it was signed");
    }
    Ok(())
}

fn is(file: &[u8], expected: &str) -> bool {
    Fingerprint::read(expected) == Some(Fingerprint::of(file))
}

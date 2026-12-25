//! Makes a signed copy of the disk.
//!
//! The fingerprint of every file that the firmware does not check goes into
//! `flint.txt`. The fingerprint of `flint.txt` goes into flint. Then flint
//! and the Linux kernels are signed.

use crate::key::{self, Certificate};
use crate::{Problem, disk, signature};
use flint::settings;
use flint::sha256::Fingerprint;
use std::fs;
use std::path::{Path, PathBuf};

/// The folder with the signed disk.
pub fn folder() -> PathBuf {
    disk::code().join("signed")
}

/// Build everything, copy the disk and sign the copy.
pub fn sign(signed: &Path) -> Result<(), Problem> {
    disk::prepare()?;
    disk::copy_folder(&disk::folder(), signed)
        .map_err(|error| format!("cannot copy the disk: {error}"))?;
    seal(signed)
}

/// Write the fingerprints that are missing, and sign what is not signed.
pub fn seal(signed: &Path) -> Result<(), Problem> {
    let owner = key::certificate()?;
    let place = signed.join("flint.txt");
    let text = read(&place)?;
    let text = String::from_utf8(text).map_err(|error| error.to_string())?;
    let entries = settings::read(&text)
        .map_err(|mistake| format!("flint.txt, line {}", mistake.line))?;
    for entry in entries.entries().iter().filter(|e| !e.linux.is_empty()) {
        sign_program(&signed.join(entry.linux), &owner)?;
    }

    let text = with_fingerprints(&text, |name| {
        Ok(Fingerprint::of(&read(&signed.join(name))?).to_string())
    })?;
    write(&place, text.as_bytes())?;

    let fingerprint = Fingerprint::of(text.as_bytes()).to_string();
    let flint = disk::build_flint(Some(&fingerprint))?;
    let place = signed.join("EFI/BOOT/BOOTX64.EFI");
    write(&place, &read(&flint)?)?;
    sign_program(&place, &owner)
}

/// Sign a program, unless it is signed already.
fn sign_program(place: &Path, owner: &Certificate) -> Result<(), Problem> {
    let program = read(place)?;
    if signature::is_signed(&program)? {
        return Ok(());
    }
    write(place, &signature::add(&program, owner)?)
}

/// Add a line `sha256` after each file that has none yet.
fn with_fingerprints(
    text: &str,
    fingerprint_of: impl Fn(&str) -> Result<String, Problem>,
) -> Result<String, Problem> {
    let mut lines = text.lines().map(str::trim).peekable();
    let mut result = String::new();
    while let Some(line) = lines.next() {
        result += &format!("{line}\n");
        let (word, name) = line.split_once(' ').unwrap_or((line, ""));
        let known = lines.peek().is_some_and(|next| next.starts_with("sha256"));
        if ["kernel", "initrd"].contains(&word) && !known {
            result += &format!("sha256 {}\n", fingerprint_of(name.trim())?);
        }
    }
    Ok(result)
}

/// Change one bit in the middle of a file on the signed disk.
pub fn spoil(name: &str) -> Result<(), Problem> {
    let place = folder().join(name);
    let mut bytes = read(&place)?;
    let middle = bytes.len() / 2;
    let byte = bytes.get_mut(middle).ok_or("the file is empty")?;
    *byte ^= 1;
    write(&place, &bytes)?;
    println!("Changed one bit of signed/{name}, in byte {middle}.");
    println!("The same command again changes it back.");
    Ok(())
}

fn read(place: &Path) -> Result<Vec<u8>, Problem> {
    fs::read(place).map_err(|error| cannot("read", place, error))
}

fn write(place: &Path, bytes: &[u8]) -> Result<(), Problem> {
    fs::write(place, bytes).map_err(|error| cannot("write", place, error))
}

fn cannot(what: &str, place: &Path, error: std::io::Error) -> Problem {
    let name = place.strip_prefix(disk::code()).unwrap_or(place);
    format!("cannot {what} {}: {error}", name.display())
}

#[cfg(test)]
mod tests {
    use super::with_fingerprints;

    #[test]
    fn only_missing_fingerprints_are_added() {
        let text = "wait 5\nname A\nkernel a\nname B\nlinux k\ninitrd  i\n\
                    options quiet\n";
        let once = with_fingerprints(text, |name| Ok(format!("<{name}>")));
        let expected = "wait 5\nname A\nkernel a\nsha256 <a>\nname B\n\
                        linux k\ninitrd  i\nsha256 <i>\noptions quiet\n";
        assert_eq!(once.as_deref(), Ok(expected));
        let twice = with_fingerprints(expected, |_| Err("asked".to_string()));
        assert_eq!(twice.as_deref(), Ok(expected));
    }
}

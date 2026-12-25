//! Our key. `openssl` makes it, and does the one step that needs the secret
//! half of it.

use crate::{Problem, der, disk};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The public half, together with a name.
pub struct Certificate {
    pub bytes: Vec<u8>,
    /// Number and issuer, which together say which certificate it is.
    pub issuer: Vec<u8>,
    pub number: Vec<u8>,
}

fn place(name: &str) -> PathBuf {
    disk::code().join("keys").join(name)
}

/// Read the certificate. The first time, make the key.
pub fn certificate() -> Result<Certificate, Problem> {
    if !place("library.crt").is_file() {
        make()?;
    }
    let bytes = fs::read(place("library.crt"))
        .map_err(|error| format!("cannot read keys/library.crt: {error}"))?;
    let (issuer, number) =
        look_inside(&bytes).ok_or("keys/library.crt is not a certificate")?;
    Ok(Certificate {
        bytes,
        issuer,
        number,
    })
}

fn make() -> Result<(), Problem> {
    fs::create_dir_all(place(""))
        .map_err(|error| format!("cannot make the folder keys: {error}"))?;
    let output = Command::new("openssl")
        .args(["req", "-new", "-x509", "-newkey", "rsa:2048", "-sha256"])
        .args(["-nodes", "-days", "3650", "-subj", "/CN=The library"])
        .args(["-outform", "DER", "-out"])
        .arg(place("library.crt"))
        .arg("-keyout")
        .arg(place("library.key"))
        .output()
        .map_err(|error| format!("openssl does not start: {error}"))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(format!("openssl made no key:\n{why}"));
    }
    eprintln!(
        "Made a key: keys/library.key is secret, keys/library.crt is not"
    );
    Ok(())
}

/// Find issuer and number in a certificate.
fn look_inside(certificate: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let (_, whole, _) = der::unpack(certificate)?;
    let (_, facts, _) = der::unpack(whole)?;
    // Some programs put a version number first, and some leave it out.
    let (first, _, rest) = der::unpack(facts)?;
    let facts = if first[0] == der::FIELD_0 {
        rest
    } else {
        facts
    };
    let (number, _, rest) = der::unpack(facts)?;
    let (_method, _, rest) = der::unpack(rest)?;
    let (issuer, _, _) = der::unpack(rest)?;
    Some((issuer.to_vec(), number.to_vec()))
}

/// Take the fingerprint of a message and sign it with the secret key.
pub fn sign(message: &[u8]) -> Result<Vec<u8>, Problem> {
    let mut openssl = Command::new("openssl")
        .args(["dgst", "-sha256", "-sign"])
        .arg(place("library.key"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("openssl does not start: {error}"))?;
    let mut input = openssl.stdin.take().unwrap();
    let sent = input.write_all(message);
    drop(input);
    let output = openssl.wait_with_output().map_err(|e| e.to_string())?;
    if sent.is_err() || !output.status.success() {
        return Err("openssl could not sign".to_string());
    }
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::look_inside;
    use crate::der::{FIELD_0, LIST, NUMBER, pack};

    /// LibreSSL leaves the version out, OpenSSL writes it.
    #[test]
    fn issuer_and_number_are_found_with_and_without_a_version() {
        let version = pack(FIELD_0, &[&pack(NUMBER, &[&[2]])]);
        let number = pack(NUMBER, &[&[7]]);
        let method = pack(LIST, &[]);
        let issuer = pack(LIST, &[b"the library"]);
        for version in [&version[..], &[]] {
            let parts = [version, &number, &method, &issuer];
            let certificate = pack(LIST, &[&pack(LIST, &parts)]);
            let found = Some((issuer.clone(), number.clone()));
            assert_eq!(look_inside(&certificate), found);
        }
    }
}

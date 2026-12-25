//! Fetches Linux: one fixed version of Alpine, a small Linux system.

use crate::{Problem, disk};
use flint::sha256::Fingerprint;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const ADDRESS: &str = "https://dl-cdn.alpinelinux.org/alpine/v3.25/\
                       releases/x86_64/netboot-3.25.1";

/// The files, with the fingerprints that they had when this was written.
const FILES: [(&str, &str); 2] = [
    (
        "vmlinuz-virt",
        "e0d2b6564c86a6979191387635e362b980ae948046dc0e4c85112064245adea2",
    ),
    (
        "initramfs-virt",
        "229a8c43670fb2bebcfa8d8970cd91db64475b96ac00e7b949f6b681ff61c878",
    ),
];

/// Where a downloaded file is kept.
fn place(name: &str) -> PathBuf {
    disk::code().join("downloads").join(name)
}

/// The kernel and the initial disk, if they have been fetched.
pub fn files() -> Option<(PathBuf, PathBuf)> {
    let [kernel, initrd] = FILES.map(|(name, _)| place(name));
    (kernel.is_file() && initrd.is_file()).then_some((kernel, initrd))
}

/// Fetch what is not there yet, and check it.
pub fn get() -> Result<(), Problem> {
    fs::create_dir_all(disk::code().join("downloads"))
        .map_err(|error| format!("cannot make the folder: {error}"))?;
    for (name, expected) in FILES {
        if !place(name).is_file() {
            fetch(name)?;
        }
        let bytes = fs::read(place(name)).map_err(|e| e.to_string())?;
        let found = Fingerprint::of(&bytes).to_string();
        if found != expected {
            return Err(format!(
                "downloads/{name} is not the file we want.\n  \
                 wanted {expected}\n  found  {found}\n\
                 Delete it and try again."
            ));
        }
        println!("{name}: {} bytes, and the right ones", bytes.len());
    }
    Ok(())
}

fn fetch(name: &str) -> Result<(), Problem> {
    println!("Fetching {name} from dl-cdn.alpinelinux.org ...");
    // Under another name first, so that half a file is never taken for one.
    let half = place(&format!("{name}.part"));
    let status = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location"])
        .arg("--output")
        .arg(&half)
        .arg(format!("{ADDRESS}/{name}"))
        .status()
        .map_err(|error| format!("curl does not start: {error}"))?;
    if !status.success() {
        return Err(format!("{name} could not be fetched, see above"));
    }
    fs::rename(half, place(name)).map_err(|error| error.to_string())
}

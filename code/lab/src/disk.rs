//! Builds flint and puts it on the disk of the pretend PC. That disk is a
//! folder on your computer: `disk/`. QEMU shows it to the PC as a disk.

use crate::{Problem, linux};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

/// The folder `code/`.
pub fn code() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The folder that the pretend PC sees as its disk.
pub fn folder() -> PathBuf {
    code().join("disk")
}

/// Where cargo puts what it builds. This program was built there too.
pub fn target() -> PathBuf {
    let lab = std::env::current_exe().expect("this program has a path");
    lab.ancestors().nth(2).unwrap().to_path_buf()
}

/// Build everything and put it on the disk.
pub fn prepare() -> Result<(), Problem> {
    let flint = build_flint(None)?;
    // This is the one place where every PC looks for a file to start.
    put(&flint, "EFI/BOOT/BOOTX64.EFI")?;
    let spark = build(
        Command::new("cargo"),
        "spark",
        "x86_64-unknown-none",
        "spark",
    )?;
    put(&spark, "spark")?;
    if let Some((kernel, initrd)) = linux::files() {
        put(&kernel, "system-1/vmlinuz")?;
        put(&initrd, "system-1/initrd")?;
    }
    Ok(())
}

/// Build flint. With a fingerprint of `flint.txt`, it accepts only that one.
pub fn build_flint(settings: Option<&str>) -> Result<PathBuf, Problem> {
    let mut cargo = Command::new("cargo");
    match settings {
        Some(fingerprint) => cargo.env("FLINT_SETTINGS", fingerprint),
        None => cargo.env_remove("FLINT_SETTINGS"),
    };
    build(cargo, "flint", "x86_64-unknown-uefi", "flint.efi")
}

/// Build one of our programs for the pretend PC.
fn build(
    mut cargo: Command,
    name: &str,
    target_name: &str,
    file: &str,
) -> Result<PathBuf, Problem> {
    let status = cargo
        .args(["build", "--quiet", "--release", "--package", name])
        .args(["--target", target_name])
        .current_dir(code())
        .status()
        .map_err(|error| format!("cargo does not start: {error}"))?;
    if !status.success() {
        return Err(format!("{name} could not be built, see above"));
    }
    Ok(target().join(target_name).join("release").join(file))
}

/// Copy a file to a place on the disk.
fn put(file: &Path, place: &str) -> Result<(), Problem> {
    let place_on_disk = folder().join(place);
    fs::create_dir_all(place_on_disk.parent().unwrap())
        .and_then(|()| fs::copy(file, &place_on_disk))
        .map(|_| ())
        .map_err(|error| format!("cannot write disk/{place}: {error}"))
}

/// Make `copy` the same as `folder`, whatever was in it before.
pub fn copy_folder(folder: &Path, copy: &Path) -> io::Result<()> {
    if copy.exists() {
        fs::remove_dir_all(copy)?;
    }
    fs::create_dir_all(copy)?;
    for item in fs::read_dir(folder)? {
        let item = item?;
        let place = copy.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_folder(&item.path(), &place)?;
        } else {
            fs::copy(item.path(), &place)?;
        }
    }
    Ok(())
}

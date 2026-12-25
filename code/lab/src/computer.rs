//! The pretend PC: finds QEMU and its firmware, and starts them.

use crate::{Problem, disk};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const QEMU: &str = "qemu-system-x86_64";

const NO_QEMU: &str = "\
QEMU, the pretend PC, is not installed yet.
  On a Mac:            brew install qemu
  On Debian, Ubuntu:   sudo apt install qemu-system-x86 ovmf
  On Fedora:           sudo dnf install qemu-system-x86 edk2-ovmf";

const NO_FIRMWARE: &str = "\
QEMU is installed, but its UEFI firmware is not.
  On Debian, Ubuntu:   sudo apt install ovmf
  On Fedora:           sudo dnf install edk2-ovmf";

/// Where Linux systems keep the firmware: the program, and an empty memory
/// for its settings.
const ON_LINUX: [(&str, &str); 4] = [
    (
        "/usr/share/OVMF/OVMF_CODE_4M.fd",
        "/usr/share/OVMF/OVMF_VARS_4M.fd",
    ),
    (
        "/usr/share/OVMF/OVMF_CODE.fd",
        "/usr/share/OVMF/OVMF_VARS.fd",
    ),
    (
        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
    ),
    (
        "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
        "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
    ),
];

/// The files that the pretend PC is made of.
pub struct Parts {
    qemu: PathBuf,
    firmware: PathBuf,
    empty_settings: PathBuf,
}

/// Look for QEMU and its firmware.
pub fn find() -> Result<Parts, Problem> {
    let folders = std::env::var_os("PATH").unwrap_or_default();
    let qemu = std::env::split_paths(&folders)
        .map(|folder| folder.join(QEMU))
        .find(|file| file.is_file())
        .and_then(|file| file.canonicalize().ok())
        .ok_or(NO_QEMU)?;

    // Homebrew's QEMU brings the firmware along, in a folder beside it.
    let beside = qemu.ancestors().nth(2).unwrap().join("share/qemu");
    let mut places = vec![(
        beside.join("edk2-x86_64-code.fd"),
        beside.join("edk2-i386-vars.fd"),
    )];
    places.extend(ON_LINUX.map(|(code, vars)| (code.into(), vars.into())));
    let (firmware, empty_settings) = places
        .into_iter()
        .find(|(code, vars)| code.is_file() && vars.is_file())
        .ok_or(NO_FIRMWARE)?;
    Ok(Parts {
        qemu,
        firmware,
        empty_settings,
    })
}

/// The command that starts the PC with this folder as its disk. The PC
/// keeps its own files in the folder `place`.
pub fn command(
    parts: &Parts,
    disk: &Path,
    place: &Path,
) -> Result<Command, Problem> {
    // The firmware writes its settings, so it gets a copy of its own.
    let settings = place.join("settings.fd");
    fs::create_dir_all(place)
        .and_then(|()| fs::read(&parts.empty_settings))
        .and_then(|empty| fs::write(&settings, empty))
        .map_err(|error| format!("cannot prepare the PC: {error}"))?;

    let firmware = in_an_option(&parts.firmware);
    let settings = in_an_option(&settings);
    let disk = in_an_option(disk);
    let mut qemu = Command::new(&parts.qemu);
    qemu.args(["-machine", "q35", "-m", "512M", "-net", "none"])
        .args(["-vga", "virtio", "-name", "The library's computer"])
        .arg("-drive")
        .arg(format!("if=pflash,format=raw,readonly=on,file={firmware}"))
        .arg("-drive")
        .arg(format!("if=pflash,format=raw,file={settings}"))
        .arg("-drive")
        .arg(format!("format=raw,file=fat:rw:{disk}"))
        // What the PC writes also appears here, in the terminal.
        .args(["-serial", "stdio"]);
    Ok(qemu)
}

/// QEMU's options are split at commas. Two commas stand for one.
fn in_an_option(file: &Path) -> String {
    file.display().to_string().replace(',', ",,")
}

/// Start the PC in a window and wait until it is switched off.
pub fn start(parts: &Parts, disk: &Path) -> Result<(), Problem> {
    command(parts, disk, &disk::target().join("computer"))?
        .status()
        .map(|_| ())
        .map_err(|error| format!("QEMU does not start: {error}"))
}

//! The pretend PC: finds QEMU and its firmware, and starts them.

use crate::key::Certificate;
use crate::{Problem, chip, disk};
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

/// Where Linux systems keep the firmware: the program, the same program
/// with Secure Boot, and an empty memory for its settings.
const ON_LINUX: [[&str; 3]; 4] = [
    [
        "/usr/share/OVMF/OVMF_CODE_4M.fd",
        "/usr/share/OVMF/OVMF_CODE_4M.secboot.fd",
        "/usr/share/OVMF/OVMF_VARS_4M.fd",
    ],
    [
        "/usr/share/OVMF/OVMF_CODE.fd",
        "/usr/share/OVMF/OVMF_CODE.secboot.fd",
        "/usr/share/OVMF/OVMF_VARS.fd",
    ],
    [
        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
        "/usr/share/edk2/ovmf/OVMF_CODE.secboot.fd",
        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
    ],
    [
        "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
        "/usr/share/edk2/x64/OVMF_CODE.secboot.4m.fd",
        "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
    ],
];

/// The files that the pretend PC is made of.
pub struct Parts {
    qemu: PathBuf,
    firmware: PathBuf,
    /// The firmware that starts only signed programs.
    checking_firmware: PathBuf,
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
    let mut places = vec![
        [
            "edk2-x86_64-code.fd",
            "edk2-x86_64-secure-code.fd",
            "edk2-i386-vars.fd",
        ]
        .map(|name| beside.join(name)),
    ];
    places.extend(ON_LINUX.map(|files| files.map(PathBuf::from)));
    let [firmware, checking_firmware, empty_settings] = places
        .into_iter()
        .find(|files| files.iter().all(|file| file.is_file()))
        .ok_or(NO_FIRMWARE)?;
    Ok(Parts {
        qemu,
        firmware,
        checking_firmware,
        empty_settings,
    })
}

/// The command that starts the PC with this folder as its disk. The PC
/// keeps its own files in the folder `place`. With an owner, the PC has
/// Secure Boot switched on and trusts only that owner. A notebook is one
/// more disk.
pub fn command(
    parts: &Parts,
    disk: &Path,
    place: &Path,
    owner: Option<&Certificate>,
    notebook: Option<&Path>,
) -> Result<Command, Problem> {
    // The firmware writes its settings, so it gets a copy of its own.
    let settings = place.join("settings.fd");
    let cannot = |error| format!("cannot prepare the PC: {error}");
    let mut chip = fs::read(&parts.empty_settings).map_err(cannot)?;
    if let Some(owner) = owner {
        chip::add_certificate(&mut chip, &owner.bytes)?;
    }
    fs::create_dir_all(place)
        .and_then(|()| fs::write(&settings, chip))
        .map_err(cannot)?;

    let (firmware, machine) = match owner {
        Some(_) => (&parts.checking_firmware, "q35,smm=on"),
        None => (&parts.firmware, "q35"),
    };
    let firmware = in_an_option(firmware);
    let settings = in_an_option(&settings);
    let disk = in_an_option(disk);
    let mut qemu = Command::new(&parts.qemu);
    qemu.args(["-machine", machine, "-m", "512M", "-net", "none"])
        .args(["-vga", "virtio", "-name", "The library's computer"])
        .arg("-drive")
        .arg(format!("if=pflash,format=raw,readonly=on,file={firmware}"))
        .arg("-drive")
        .arg(format!("if=pflash,format=raw,file={settings}"))
        .arg("-drive")
        .arg(format!("format=raw,file=fat:rw:{disk}"))
        // What the PC writes also appears here, in the terminal.
        .args(["-serial", "stdio"]);
    if owner.is_some() {
        // Only the firmware may change its settings, not the system.
        let protected = "driver=cfi.pflash01,property=secure,value=on";
        qemu.args(["-global", protected]);
    }
    if let Some(notebook) = notebook {
        let notebook = in_an_option(notebook);
        qemu.arg("-drive")
            .arg(format!("if=virtio,format=raw,file={notebook}"));
    }
    Ok(qemu)
}

/// QEMU's options are split at commas. Two commas stand for one.
fn in_an_option(file: &Path) -> String {
    file.display().to_string().replace(',', ",,")
}

/// Start the PC in a window and wait until it is switched off.
pub fn start(
    parts: &Parts,
    disk: &Path,
    owner: Option<&Certificate>,
    notebook: Option<&Path>,
) -> Result<(), Problem> {
    let place = disk::target().join("computer");
    command(parts, disk, &place, owner, notebook)?
        .status()
        .map(|_| ())
        .map_err(|error| format!("QEMU does not start: {error}"))
}

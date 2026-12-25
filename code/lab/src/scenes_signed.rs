//! The scenes with a firmware that checks what it starts.

use crate::check::Step::{Picture, Press, Save, See};
use crate::check::{On, Scene};
use crate::scenes::{DOWN, ENTER};
use std::path::PathBuf;
use std::{fs, io};

/// Change one bit in the middle of a file.
fn spoil(place: PathBuf) -> io::Result<()> {
    let mut bytes = fs::read(&place)?;
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    fs::write(place, bytes)
}

pub fn all() -> Vec<Scene> {
    let start_linux = [See("in 5 s."), Press(DOWN), Press(ENTER)];
    vec![
        Scene {
            name: "the firmware refuses a flint without a signature",
            on: On::PlainDiskChecked,
            change: |_| Ok(()),
            steps: vec![
                See("Access Denied"),
                Save("ch08-unsigned"),
                Picture("ch08-unsigned"),
            ],
        },
        Scene {
            name: "everything is signed, and Linux starts",
            on: On::SignedDisk,
            change: |_| Ok(()),
            steps: [&start_linux[..], &[See("~ #"), Save("ch08-signed")]]
                .concat(),
        },
        Scene {
            name: "everything is signed, and spark starts",
            on: On::SignedDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("The picture is ready."),
            ],
        },
        Scene {
            name: "one bit of flint",
            on: On::SignedDisk,
            change: |disk| spoil(disk.join("EFI/BOOT/BOOTX64.EFI")),
            steps: vec![See("Access Denied"), Save("ch08-flint-changed")],
        },
        Scene {
            name: "one bit of the Linux kernel",
            on: On::SignedDisk,
            change: |disk| spoil(disk.join("system-1/vmlinuz")),
            steps: [
                &start_linux[..],
                &[
                    See("the firmware refuses the kernel."),
                    Save("ch08-kernel-changed"),
                ],
            ]
            .concat(),
        },
        Scene {
            name: "a Linux kernel without a signature",
            on: On::SignedDisk,
            change: |disk| {
                let unsigned = crate::linux::files().unwrap().0;
                fs::copy(unsigned, disk.join("system-1/vmlinuz")).map(|_| ())
            },
            steps: [
                &start_linux[..],
                &[See("the firmware refuses the kernel.")],
            ]
            .concat(),
        },
        Scene {
            name: "one bit of the initial disk",
            on: On::SignedDisk,
            change: |disk| spoil(disk.join("system-1/initrd")),
            steps: [
                &start_linux[..],
                &[
                    See("a file has been changed since it was signed."),
                    Save("ch08-initial-disk-changed"),
                    Picture("ch08-initial-disk-changed"),
                ],
            ]
            .concat(),
        },
        Scene {
            name: "one bit of spark",
            on: On::SignedDisk,
            change: |disk| spoil(disk.join("spark")),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("a file has been changed since it was signed."),
            ],
        },
        Scene {
            name: "one more word in the settings",
            on: On::SignedDisk,
            change: |disk| {
                let place = disk.join("flint.txt");
                let text = fs::read_to_string(&place)?;
                fs::write(place, text.replace("quiet", "quiet debug"))
            },
            steps: vec![
                See("flint.txt has been changed since it was signed."),
                Save("ch08-settings-changed"),
            ],
        },
    ]
}

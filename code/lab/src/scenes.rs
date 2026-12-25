//! What `cargo run -- check` tries, scene by scene.

use crate::check::Step::{Press, See};
use crate::check::{On, Scene};
use crate::scenes_signed;
use std::fs;

/// What a keyboard sends for these keys.
pub const DOWN: &str = "\x1b[B";
pub const UP: &str = "\x1b[A";
pub const ENTER: &str = "\r";

pub fn all() -> Vec<Scene> {
    let mut scenes = menu();
    scenes.extend(settings());
    scenes.extend(spark());
    scenes.extend(linux());
    scenes.extend(scenes_signed::all());
    scenes
}

fn menu() -> Vec<Scene> {
    vec![Scene {
        name: "down, up, down, down, Enter",
        on: On::PlainDisk,
        change: |_| Ok(()),
        steps: vec![
            See("in 5 s."),
            Press(DOWN),
            See("> Linux, system 1"),
            Press(UP),
            See("> Spark, a kernel of our own"),
            Press(DOWN),
            // The mark stops at the last line.
            Press(DOWN),
            See("> Linux, system 1"),
            Press(ENTER),
            See("You chose: Linux, system 1"),
        ],
    }]
}

fn settings() -> Vec<Scene> {
    vec![
        Scene {
            name: "Martha edits the file",
            on: On::PlainDisk,
            change: |disk| {
                let text = "wait 9\nname Good morning, Martha\nname Games\n";
                fs::write(disk.join("flint.txt"), text)
            },
            steps: vec![
                See("> Good morning, Martha"),
                See("in 9 s."),
                // One letter fewer, and nothing is left of the longer text.
                See("in 8 s."),
            ],
        },
        Scene {
            name: "a mistake in the file",
            on: On::PlainDisk,
            change: |disk| {
                let text = "wait 5\n\nnmae Good morning, Martha\n";
                fs::write(disk.join("flint.txt"), text)
            },
            steps: vec![
                See("flint.txt, line 3: flint does not know the first word."),
                See("Nothing was started: there is a mistake in flint.txt."),
            ],
        },
        Scene {
            name: "no file",
            on: On::PlainDisk,
            change: |disk| fs::remove_file(disk.join("flint.txt")),
            steps: vec![See(
                "Nothing was started: the file is not on the disk.",
            )],
        },
        Scene {
            name: "a file that is too long",
            on: On::PlainDisk,
            change: |disk| {
                let text = "# still going\n".repeat(400);
                fs::write(disk.join("flint.txt"), text)
            },
            steps: vec![See("Nothing was started: the file is too long.")],
        },
    ]
}

fn spark() -> Vec<Scene> {
    vec![
        Scene {
            name: "spark starts by itself after the countdown",
            on: On::PlainDisk,
            change: |_| Ok(()),
            steps: vec![
                See("Hello from spark, a kernel of our own."),
                See("The picture is ready."),
            ],
        },
        Scene {
            name: "a kernel's file that is only text",
            on: On::PlainDisk,
            change: |disk| fs::write(disk.join("spark"), "Not a kernel."),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("Nothing was started: the file is not a kernel."),
            ],
        },
        Scene {
            name: "a kernel that is not there",
            on: On::PlainDisk,
            change: |disk| fs::remove_file(disk.join("spark")),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("Nothing was started: the file is not on the disk."),
            ],
        },
    ]
}

fn linux() -> Vec<Scene> {
    vec![
        Scene {
            name: "Linux starts and answers",
            on: On::PlainDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Press(DOWN),
                See("> Linux, system 1"),
                Press(ENTER),
                See("~ #"),
                Press("busybox uname -a\r"),
                See("7.3.9-0-virt"),
                Press("busybox ls\r"),
                See("media"),
                Press("busybox mount -t proc proc /proc\r"),
                Press("busybox cat /proc/cmdline\r"),
                See("quiet rdinit=/bin/sh"),
                // Linux can also use the window, once it has the right parts.
                Press("busybox mount -t devtmpfs dev /dev\r"),
                Press("busybox modprobe virtio-gpu\r"),
                Press("busybox uname -a > /dev/tty0; echo ready\r"),
                See("ready\n~ #"),
            ],
        },
        Scene {
            name: "a Linux kernel with its first letter changed",
            on: On::PlainDisk,
            change: |disk| {
                let file = disk.join("system-1/vmlinuz");
                let mut kernel = fs::read(&file)?;
                kernel[0] = b'X';
                fs::write(&file, kernel)
            },
            steps: vec![
                See("in 5 s."),
                Press(DOWN),
                Press(ENTER),
                See(
                    "Nothing was started: the firmware cannot load the kernel.",
                ),
            ],
        },
    ]
}

//! The scenes with two systems on the disk.

use crate::check::Step::{Note, Picture, PowerCut, Press, Save, SaveNote, See};
use crate::check::{On, Scene};
use crate::scenes::{DOWN, ENTER, UP};
use crate::scenes_signed::spoil;
use std::fs;

pub fn all() -> Vec<Scene> {
    vec![
        Scene {
            name: "a good update says so itself",
            on: On::UpdatedDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Save("ch09-two-systems"),
                Picture("ch09-two-systems"),
                See("notebook: system-2 tries left: 2"),
                See("This is system 2.\n"),
                See("~ #"),
                Save("ch09-good"),
                Picture("ch09-good"),
                Note("notebook: system-2 is good"),
                SaveNote("ch09-note-good"),
                // The next morning flint reads that, and counts from 3 again.
                PowerCut,
                See("notebook: system-2 tries left: 2"),
                See("~ #"),
                Note("notebook: system-2 is good"),
            ],
        },
        Scene {
            name: "a broken update fails three times, and the old one starts",
            on: On::BrokenUpdate,
            change: |_| Ok(()),
            steps: vec![
                See("notebook: system-3 tries left: 2"),
                See("System 3 does not work."),
                Save("ch09-broken"),
                See("notebook: system-3 tries left: 1"),
                See("System 3 does not work."),
                See("notebook: system-3 tries left: 0"),
                See("System 3 does not work."),
                See("> Linux, system 2"),
                See("in 5 s."),
                Save("ch09-back"),
                Picture("ch09-back"),
                See("This is system 2.\n"),
                See("~ #"),
                Save("ch09-back-started"),
                Note("notebook: system-3 tries left: 0"),
                SaveNote("ch09-note-back"),
                // It stays that way: the broken system is not tried again.
                PowerCut,
                See("> Linux, system 2"),
                See("in 5 s."),
                Press(ENTER),
                See("This is system 2.\n"),
            ],
        },
        Scene {
            name: "a power cut before Linux starts is a try as well",
            on: On::UpdatedDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("notebook: system-2 tries left: 2"),
                PowerCut,
                Note("notebook: system-2 tries left: 2"),
                See("in 5 s."),
                Press(ENTER),
                See("notebook: system-2 tries left: 1"),
                PowerCut,
                See("in 5 s."),
                Press(ENTER),
                See("notebook: system-2 tries left: 0"),
                PowerCut,
                See("> Linux, system 1"),
                Press(ENTER),
                See("~ #"),
            ],
        },
        Scene {
            name: "a power cut in the menu is no try",
            on: On::UpdatedDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 4 s."),
                PowerCut,
                Note("notebook: empty"),
                See("> Linux, system 2"),
            ],
        },
        Scene {
            name: "a new system that was changed is refused, then left alone",
            on: On::UpdatedDisk,
            change: |disk| spoil(disk.join("system-2/initrd")),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("system-2 tries left: 2"),
                See("a file has been changed since it was signed."),
                Press(ENTER),
                See("in 5 s."),
                Press(ENTER),
                See("system-2 tries left: 1"),
                See("a file has been changed since it was signed."),
                Press(ENTER),
                See("in 5 s."),
                Press(ENTER),
                See("system-2 tries left: 0"),
                See("a file has been changed since it was signed."),
                Press(ENTER),
                See("> Linux, system 1"),
            ],
        },
        Scene {
            name: "without the notebook the old system starts",
            on: On::UpdatedDisk,
            change: |disk| {
                let notebook = disk.with_file_name("notebook.txt");
                fs::write(
                    notebook,
                    "Shopping list".to_string() + &" ".repeat(499),
                )
            },
            steps: vec![
                See("> Linux, system 1"),
                See("in 5 s."),
                Press(ENTER),
                See("~ #"),
            ],
        },
        Scene {
            name: "a person may still choose the system that failed",
            on: On::UpdatedDisk,
            change: |disk| {
                let line = "notebook: system-2 tries left: 0";
                let notebook = disk.with_file_name("notebook.txt");
                fs::write(notebook, format!("{line:511}\n"))
            },
            steps: vec![
                See("> Linux, system 1"),
                Press(UP),
                See("> Linux, system 2"),
                Press(ENTER),
                See("notebook: system-2 tries left: 0"),
                See("This is system 2.\n"),
                See("~ #"),
                Note("notebook: system-2 is good"),
            ],
        },
        Scene {
            name: "spark is still in the menu",
            on: On::UpdatedDisk,
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Press(DOWN),
                Press(DOWN),
                See("> Spark, a kernel of our own"),
                Press(ENTER),
                See("The picture is ready."),
                Note("notebook: empty"),
            ],
        },
    ]
}

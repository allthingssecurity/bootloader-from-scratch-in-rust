//! What `cargo run -- check` tries, scene by scene.

use crate::check::Scene;
use crate::check::Step::{Picture, Press, Save, See};
use std::fs;

/// What a keyboard sends for these keys.
const DOWN: &str = "\x1b[B";
const UP: &str = "\x1b[A";
const ENTER: &str = "\r";

pub fn all() -> Vec<Scene> {
    let mut scenes = menu();
    scenes.extend(settings());
    scenes.extend(spark());
    scenes
}

fn menu() -> Vec<Scene> {
    vec![Scene {
        name: "down, up, down, down, Enter",
        change: |_| Ok(()),
        steps: vec![
            See("in 5 s."),
            Save("ch05-menu"),
            Press(DOWN),
            See("> Start the library's computer"),
            Press(UP),
            See("> Spark, a kernel of our own"),
            Press(DOWN),
            // The mark stops at the last line.
            Press(DOWN),
            See("> Start the library's computer"),
            Press(ENTER),
            See("You chose: Start the library's computer"),
            See("Nothing was started: this name has no kernel yet."),
            Press(ENTER),
            See("in 5 s."),
        ],
    }]
}

fn settings() -> Vec<Scene> {
    vec![
        Scene {
            name: "Martha edits the file",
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
            change: |disk| fs::remove_file(disk.join("flint.txt")),
            steps: vec![See(
                "Nothing was started: the file is not on the disk.",
            )],
        },
        Scene {
            name: "a file that is too long",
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
            change: |_| Ok(()),
            steps: vec![
                See("Hello from spark, a kernel of our own."),
                Save("ch05-spark"),
                Picture("ch05-spark"),
            ],
        },
        Scene {
            name: "a kernel's file that is only text",
            change: |disk| fs::write(disk.join("spark"), "Not a kernel."),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("Nothing was started: the file is not a kernel."),
                Save("ch05-not-a-kernel"),
            ],
        },
        Scene {
            name: "a kernel that is not there",
            change: |disk| fs::remove_file(disk.join("spark")),
            steps: vec![
                See("in 5 s."),
                Press(ENTER),
                See("Nothing was started: the file is not on the disk."),
            ],
        },
    ]
}

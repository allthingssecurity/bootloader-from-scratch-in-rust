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
    scenes
}

fn menu() -> Vec<Scene> {
    vec![
        Scene {
            name: "nobody touches a key",
            change: |_| Ok(()),
            steps: vec![
                See("in 5 s."),
                Save("ch04-menu"),
                Picture("ch04-menu"),
                See("You chose: Start the library's computer"),
            ],
        },
        Scene {
            name: "down, down, down, up, Enter",
            change: |_| Ok(()),
            steps: vec![
                See("in 4 s."),
                Press(DOWN),
                See("Arrow keys move"),
                Press(DOWN),
                See("> Look for mistakes"),
                // The mark stops at the last line.
                Press(DOWN),
                Press(UP),
                See("> Try the new system"),
                Press(ENTER),
                See("You chose: Try the new system"),
                Press(ENTER),
                See("in 5 s."),
            ],
        },
    ]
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
                Save("ch04-edited"),
                Picture("ch04-edited"),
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
                Save("ch04-mistake"),
            ],
        },
        Scene {
            name: "no file",
            change: |disk| fs::remove_file(disk.join("flint.txt")),
            steps: vec![
                See("Nothing was started: the file is not on the disk."),
                Save("ch04-no-file"),
            ],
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

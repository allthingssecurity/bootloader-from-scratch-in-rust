//! What `cargo run -- check` tries, scene by scene.

use crate::check::Scene;
use crate::check::Step::{Picture, Press, Save, See};

/// What a keyboard sends for these keys.
const DOWN: &str = "\x1b[B";
const UP: &str = "\x1b[A";
const ENTER: &str = "\r";

pub fn all() -> Vec<Scene> {
    vec![
        Scene {
            name: "nobody touches a key",
            steps: vec![
                See("in 5 s"),
                Save("ch03-menu"),
                Picture("ch03-menu"),
                See("in 3 s"),
                Save("ch03-counting"),
                See("You chose: Start the library's computer"),
                Save("ch03-by-itself"),
            ],
        },
        Scene {
            name: "down, down, down, up, Enter",
            steps: vec![
                See("in 4 s"),
                Press(DOWN),
                See("Arrow keys move"),
                Press(DOWN),
                See("> Look for mistakes"),
                // The mark stops at the last line.
                Press(DOWN),
                Press(UP),
                See("> Try the new system"),
                Save("ch03-moved"),
                Picture("ch03-moved"),
                Press(ENTER),
                See("You chose: Try the new system"),
                Save("ch03-chosen"),
                Press(ENTER),
                See("in 5 s"),
            ],
        },
    ]
}

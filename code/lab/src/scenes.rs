//! What `cargo run -- check` tries, scene by scene.

use crate::check::Scene;
use crate::check::Step::{Picture, Save, See};

pub fn all() -> Vec<Scene> {
    vec![Scene {
        name: "hello",
        steps: vec![
            See("Hello from flint."),
            Save("ch02-hello"),
            Picture("ch02-hello"),
        ],
    }]
}

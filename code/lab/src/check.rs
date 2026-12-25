//! Plays scenes on pretend PCs that have no window, up to three at a time.

use crate::computer::{self, Parts};
use crate::pc::Pc;
use crate::{Problem, disk, key, linux, scenes, seal};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, io, thread};

const AT_ONCE: usize = 3;

pub struct Scene {
    pub name: &'static str,
    pub on: On,
    /// What to change on the disk before the PC is switched on.
    pub change: fn(disk: &Path) -> io::Result<()>,
    pub steps: Vec<Step>,
}

/// The disk, and whether the firmware checks what it starts.
#[derive(Clone, Copy, PartialEq)]
pub enum On {
    /// The disk that `start` uses.
    PlainDisk,
    /// The same disk, but the firmware checks.
    PlainDiskChecked,
    /// The signed disk, and the firmware checks.
    SignedDisk,
}

#[derive(Clone, Copy)]
pub enum Step {
    /// Wait until this text is on the screen.
    See(&'static str),
    /// Press these keys, one after the other.
    Press(&'static str),
    /// Save the text on the screen under this name.
    Save(&'static str),
    /// Save a picture of the window under this name.
    Picture(&'static str),
}

/// Play every scene. With a folder, also save its texts and pictures there.
pub fn all(results: Option<&Path>) -> Result<(), Problem> {
    let parts = computer::find()?;
    linux::files().ok_or("Linux is missing: cargo run -- get-linux")?;
    // This also makes the plain disk.
    seal::sign(&signed())?;
    if let Some(folder) = results {
        fs::create_dir_all(folder)
            .map_err(|error| format!("cannot make the folder: {error}"))?;
    }

    let scenes = scenes::all();
    let next = AtomicUsize::new(0);
    let outcomes = Mutex::new(vec![Ok(()); scenes.len()]);
    thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                // Each of the three takes the next scene until none is left.
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    let Some(scene) = scenes.get(number) else {
                        break;
                    };
                    let place = format!("check/scene-{number}");
                    let place = disk::target().join(place);
                    let outcome = play(&parts, scene, &place, results);
                    outcomes.lock().unwrap()[number] = outcome;
                }
            });
        }
    });

    let mut failed = 0;
    for (scene, outcome) in scenes.iter().zip(outcomes.into_inner().unwrap()) {
        match outcome {
            Ok(()) => println!("ok      {}", scene.name),
            Err(problem) => {
                println!("FAILED  {}\n{problem}\n", scene.name);
                failed += 1;
            }
        }
    }
    match failed {
        0 => Ok(()),
        number => Err(format!("{number} failed")),
    }
}

/// The checks have a signed disk of their own, so that yours stays as it is.
fn signed() -> PathBuf {
    disk::target().join("check/signed")
}

fn play(
    parts: &Parts,
    scene: &Scene,
    place: &Path,
    results: Option<&Path>,
) -> Result<(), Problem> {
    // Each scene has a disk of its own, so that it can change it.
    let disk = place.join("disk");
    let original = match scene.on {
        On::PlainDisk | On::PlainDiskChecked => disk::folder(),
        On::SignedDisk => signed(),
    };
    disk::copy_folder(&original, &disk)
        .and_then(|()| (scene.change)(&disk))
        .map_err(|error| format!("cannot prepare the disk: {error}"))?;
    let owner = match scene.on {
        On::PlainDisk => None,
        On::PlainDiskChecked | On::SignedDisk => Some(key::certificate()?),
    };
    let mut pc = Pc::switch_on(parts, &disk, place, owner.as_ref())?;
    for step in &scene.steps {
        match step {
            Step::See(text) => pc.wait_for(text)?,
            Step::Press(keys) => pc.press(keys)?,
            Step::Save(name) => {
                if let Some(folder) = results {
                    let file = folder.join(format!("{name}.txt"));
                    fs::write(file, pc.screen.text() + "\n")
                        .map_err(|error| error.to_string())?;
                }
            }
            Step::Picture(name) => {
                if let Some(folder) = results {
                    pc.take_picture(&folder.join(format!("{name}.png")))?;
                }
            }
        }
    }
    Ok(())
}

//! Plays scenes on pretend PCs that have no window, up to three at a time.

use crate::computer::{self, Parts};
use crate::pc::Pc;
use crate::{Problem, disk, key, linux, scenes, seal, update};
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
    /// The signed disk with system 2 beside system 1.
    UpdatedDisk,
    /// System 2 has proved that it works, and system 3 cannot start.
    BrokenUpdate,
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
    /// Is this the line in the notebook?
    Note(&'static str),
    /// Save the line in the notebook under this name.
    SaveNote(&'static str),
    /// Pull the plug, and switch the PC on again.
    PowerCut,
}

/// Play every scene. With a folder, also save its texts and pictures there.
pub fn all(results: Option<&Path>) -> Result<(), Problem> {
    let parts = computer::find()?;
    linux::files().ok_or("Linux is missing: cargo run -- get-linux")?;
    // This also makes the plain disk.
    seal::sign(&signed())?;
    make_updates()?;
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
                // The last scenes are the longest, so they come first.
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    if number >= scenes.len() {
                        break;
                    }
                    let number = scenes.len() - 1 - number;
                    let scene = &scenes[number];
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

const SYSTEM_2_IS_GOOD: &str = "system-2 is good";

/// The same disk after one update, and after a second one that is broken.
fn make_updates() -> Result<(), Problem> {
    let notebook = disk::target().join("check/notebook.txt");
    let steps = [
        (On::SignedDisk, On::UpdatedDisk, "empty", false),
        (On::UpdatedDisk, On::BrokenUpdate, SYSTEM_2_IS_GOOD, true),
    ];
    for (before, after, note, broken) in steps {
        let after = original(after);
        disk::copy_folder(&original(before), &after)
            .map_err(|error| format!("cannot copy the disk: {error}"))?;
        update::new_notebook(&notebook, note)?;
        update::install(&after, &notebook, broken)?;
    }
    Ok(())
}

/// The folder that a scene gets a copy of.
fn original(on: On) -> PathBuf {
    match on {
        On::PlainDisk | On::PlainDiskChecked => disk::folder(),
        On::SignedDisk => signed(),
        On::UpdatedDisk => disk::target().join("check/updated"),
        On::BrokenUpdate => disk::target().join("check/broken"),
    }
}

fn play(
    parts: &Parts,
    scene: &Scene,
    place: &Path,
    results: Option<&Path>,
) -> Result<(), Problem> {
    // Each scene has a disk of its own, so that it can change it.
    let disk = place.join("disk");
    let notebook = place.join("notebook.txt");
    disk::copy_folder(&original(scene.on), &disk)
        .map_err(|error| format!("cannot copy the disk: {error}"))?;
    let note = match scene.on {
        On::BrokenUpdate => SYSTEM_2_IS_GOOD,
        _ => "empty",
    };
    update::new_notebook(&notebook, note)?;
    (scene.change)(&disk)
        .map_err(|error| format!("cannot prepare the disk: {error}"))?;
    let owner = match scene.on {
        On::PlainDisk => None,
        _ => Some(key::certificate()?),
    };
    let switch_on =
        || Pc::switch_on(parts, &disk, place, owner.as_ref(), Some(&notebook));
    let mut pc = switch_on()?;
    for step in &scene.steps {
        match step {
            Step::See(text) => pc.wait_for(text)?,
            Step::Press(keys) => pc.press(keys)?,
            Step::Note(expected) => {
                let note = update::note(&notebook)?;
                if note != *expected {
                    return Err(format!("the notebook says \"{note}\""));
                }
            }
            Step::SaveNote(name) => {
                if let Some(folder) = results {
                    let file = folder.join(format!("{name}.txt"));
                    fs::write(file, update::note(&notebook)? + "\n")
                        .map_err(|error| error.to_string())?;
                }
            }
            Step::PowerCut => {
                drop(pc);
                pc = switch_on()?;
            }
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

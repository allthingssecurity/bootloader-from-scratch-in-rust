//! Plays scenes on pretend PCs that have no window, up to three at a time.

use crate::computer::{self, Parts};
use crate::screen::Screen;
use crate::{Problem, disk, scenes};
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

const AT_ONCE: usize = 3;
const PATIENCE: Duration = Duration::from_secs(90);
/// When nothing new comes for this long, the screen is finished.
const QUIET: Duration = Duration::from_millis(200);

pub struct Scene {
    pub name: &'static str,
    /// What to change on the disk before the PC is switched on.
    pub change: fn(disk: &Path) -> io::Result<()>,
    pub steps: Vec<Step>,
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
    disk::prepare()?;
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

fn play(
    parts: &Parts,
    scene: &Scene,
    place: &Path,
    results: Option<&Path>,
) -> Result<(), Problem> {
    // Each scene has a disk of its own, so that it can change it.
    let disk = place.join("disk");
    disk::copy_folder(&disk::folder(), &disk)
        .and_then(|()| (scene.change)(&disk))
        .map_err(|error| format!("cannot prepare the disk: {error}"))?;
    let mut pc = Pc::switch_on(parts, &disk, place)?;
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

/// A running pretend PC. It is switched off when this value goes away.
struct Pc {
    qemu: Child,
    keyboard: ChildStdin,
    letters: Receiver<char>,
    screen: Screen,
    /// QEMU takes orders here, such as "take a picture".
    orders: PathBuf,
}

impl Drop for Pc {
    fn drop(&mut self) {
        let _ = self.qemu.kill();
        let _ = self.qemu.wait();
        let _ = fs::remove_file(&self.orders);
    }
}

impl Pc {
    fn switch_on(
        parts: &Parts,
        disk: &Path,
        place: &Path,
    ) -> Result<Pc, Problem> {
        // The name of this file has to be short, or the system refuses it.
        let name = place.file_name().unwrap().to_string_lossy();
        let number = std::process::id();
        let orders = std::env::temp_dir().join(format!("{number}-{name}"));
        let mut qemu = computer::command(parts, disk, place)?
            .args(["-display", "none", "-monitor"])
            .arg(format!("unix:{},server,nowait", orders.display()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("QEMU does not start: {error}"))?;

        let keyboard = qemu.stdin.take().unwrap();
        let mut output = qemu.stdout.take().unwrap();
        let (send, letters) = mpsc::channel();
        thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(count @ 1..) = output.read(&mut bytes) {
                for &byte in &bytes[..count] {
                    if send.send(char::from(byte)).is_err() {
                        return;
                    }
                }
            }
        });
        let screen = Screen::new();
        Ok(Pc {
            qemu,
            keyboard,
            letters,
            screen,
            orders,
        })
    }

    /// Wait until the text is on the screen and nothing more is coming.
    fn wait_for(&mut self, text: &str) -> Result<(), Problem> {
        let end = Instant::now() + PATIENCE;
        loop {
            let there = self.screen.text().contains(text);
            let left = end.saturating_duration_since(Instant::now());
            let patience = if there { QUIET.min(left) } else { left };
            match self.letters.recv_timeout(patience) {
                Ok(letter) => self.screen.receive(letter),
                Err(_) if there => return Ok(()),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("QEMU stopped by itself".to_string());
                }
            }
        }
        let screen = self.screen.text();
        Err(format!("\"{text}\" did not appear. The screen:\n{screen}"))
    }

    fn press(&mut self, keys: &str) -> Result<(), Problem> {
        self.keyboard
            .write_all(keys.as_bytes())
            .and_then(|()| self.keyboard.flush())
            .map_err(|error| format!("cannot press a key: {error}"))
    }

    fn take_picture(&self, file: &Path) -> Result<(), Problem> {
        let file = std::path::absolute(file).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&file);
        UnixStream::connect(&self.orders)
            .and_then(|mut orders| {
                writeln!(orders, "screendump \"{}\" -f png", file.display())?;
                // QEMU repeats the order and then shows its prompt again.
                orders.set_read_timeout(Some(Duration::from_millis(500)))?;
                let mut answer = [0; 4096];
                while let Ok(1..) = orders.read(&mut answer) {}
                Ok(())
            })
            .map_err(|error| format!("no picture: {error}"))?;
        file.is_file()
            .then_some(())
            .ok_or("QEMU took no picture".to_string())
    }
}

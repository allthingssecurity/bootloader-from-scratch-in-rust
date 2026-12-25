//! A pretend PC without a window: the lab reads its screen and presses keys.

use crate::Problem;
use crate::computer::{self, Parts};
use crate::key::Certificate;
use crate::screen::Screen;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(90);
/// When nothing new comes for this long, the screen is finished.
const QUIET: Duration = Duration::from_millis(200);

/// A running pretend PC. It is switched off when this value goes away.
pub struct Pc {
    qemu: Child,
    keyboard: ChildStdin,
    letters: Receiver<char>,
    pub screen: Screen,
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
    pub fn switch_on(
        parts: &Parts,
        disk: &Path,
        place: &Path,
        owner: Option<&Certificate>,
        notebook: Option<&Path>,
    ) -> Result<Pc, Problem> {
        // The name of this file has to be short, or the system refuses it.
        let name = place.file_name().unwrap().to_string_lossy();
        let number = std::process::id();
        let orders = std::env::temp_dir().join(format!("{number}-{name}"));
        let mut qemu = computer::command(parts, disk, place, owner, notebook)?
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
    pub fn wait_for(&mut self, text: &str) -> Result<(), Problem> {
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

    pub fn press(&mut self, keys: &str) -> Result<(), Problem> {
        self.keyboard
            .write_all(keys.as_bytes())
            .and_then(|()| self.keyboard.flush())
            .map_err(|error| format!("cannot press a key: {error}"))
    }

    pub fn take_picture(&self, file: &Path) -> Result<(), Problem> {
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

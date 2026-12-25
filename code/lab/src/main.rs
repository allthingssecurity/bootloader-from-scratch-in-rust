//! The lab: everything that runs on your own computer.
//!
//! `cargo run -- start` builds flint and starts it in QEMU, a pretend PC.

mod check;
mod chip;
mod computer;
mod der;
mod disk;
mod key;
mod linux;
mod pc;
mod scenes;
mod scenes_signed;
mod screen;
mod seal;
mod signature;

use std::path::Path;
use std::process::ExitCode;

/// What went wrong, in words for the person at the keyboard.
type Problem = String;

const HELP: &str = "\
Usage: cargo run -- WORD

  get-linux  fetch a small Linux, about 23 MB
  start      build flint and start it in a window
  sign       sign a copy of the disk with a key of your own
  secure     start the signed disk; the firmware checks it
  spoil FILE change one bit of a file on the signed disk
  check      try every scene without a window and compare";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["start"] => start(),
        ["get-linux"] => linux::get(),
        ["sign"] => sign(),
        ["secure"] => secure(&seal::folder()),
        ["secure", "disk"] => secure(&disk::folder()),
        ["spoil", file] => seal::spoil(file),
        ["check"] => check::all(None),
        ["check", folder] => check::all(Some(Path::new(folder))),
        _ => Err(HELP.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<(), Problem> {
    let parts = computer::find()?;
    disk::prepare()?;
    if linux::files().is_none() {
        println!("Linux is not here yet: cargo run -- get-linux");
    }
    println!("Starting the pretend PC. Close its window to switch it off.");
    println!("Linux will talk to you here, in the terminal.");
    computer::start(&parts, &disk::folder(), None)
}

fn sign() -> Result<(), Problem> {
    seal::sign(&seal::folder())?;
    println!("Done. The signed copy of the disk is in the folder signed.");
    Ok(())
}

/// Start a PC whose firmware trusts only our key. Nothing is built, so the
/// files stay as they are.
fn secure(disk: &Path) -> Result<(), Problem> {
    let parts = computer::find()?;
    if !disk.is_dir() {
        return Err("Nothing is signed yet: cargo run -- sign".to_string());
    }
    let owner = key::certificate()?;
    println!("Starting the pretend PC. It checks what it starts.");
    computer::start(&parts, disk, Some(&owner))
}

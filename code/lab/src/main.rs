//! The lab: everything that runs on your own computer.
//!
//! `cargo run -- start` builds flint and starts it in QEMU, a pretend PC.

mod check;
mod computer;
mod disk;
mod linux;
mod pc;
mod scenes;
mod screen;

use std::path::Path;
use std::process::ExitCode;

/// What went wrong, in words for the person at the keyboard.
type Problem = String;

const HELP: &str = "\
Usage: cargo run -- WORD

  get-linux  fetch a small Linux, about 23 MB
  start      build flint and start it in a window
  check      try every scene without a window and compare";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["start"] => start(),
        ["get-linux"] => linux::get(),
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
    computer::start(&parts, &disk::folder())
}

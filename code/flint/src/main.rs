//! flint, a small bootloader.

#![no_std]
#![no_main]

mod disk;
mod goodbye;
mod guard;
mod initial_disk;
mod kernel;
mod keyboard;
mod linux;
mod memory;
mod menu;
mod notebook;
mod protocols;
mod screen;
mod uefi;

use core::panic::PanicInfo;
use disk::Reason;
use flint::settings::{self, Mistake};
use flint::tries;
use notebook::Notebook;
use uefi::{Handle, Status, SystemTable};

/// The firmware starts flint here.
#[unsafe(no_mangle)]
extern "efiapi" fn efi_main(flint: Handle, firmware: &SystemTable) -> Status {
    firmware.stop_watchdog();
    loop {
        firmware.clear_screen();
        if let Err(reason) = start_a_system(flint, firmware) {
            firmware.say(format_args!("\nNothing was started: {reason}.\n"));
        }
        menu::pause(firmware);
    }
}

/// Read the settings, show the menu and do what was chosen.
fn start_a_system(flint: Handle, firmware: &SystemTable) -> Result<(), Reason> {
    let disk = firmware.open_disk(flint)?;
    let mut room = [0; 4096];
    let text = disk.read_text("flint.txt", &mut room)?;
    guard::check_settings(text)?;
    let settings = settings::read(text).map_err(|mistake| {
        let Mistake { line, what } = mistake;
        firmware.say(format_args!("\nflint.txt, line {line}: {what}.\n"));
        "there is a mistake in flint.txt"
    })?;

    let entries = settings.entries();
    let names = &settings.names()[..entries.len()];
    let mut notebook = firmware.find_notebook();
    let note = notebook.as_ref().and_then(Notebook::text);
    let first = tries::first_to_start(entries, note);
    let chosen = menu::choose(firmware, names, first, settings.seconds);
    let entry = entries[chosen];
    firmware.say(format_args!("\nYou chose: {}\n", entry.name));
    if entry.tries > 0 {
        let notebook = notebook.as_mut().ok_or("the notebook is missing")?;
        notebook.count_one_try(&entry)?;
        firmware.say(format_args!("  {}\n", notebook.text().unwrap_or("")));
    }
    if !entry.linux.is_empty() {
        return firmware.start_linux(flint, &disk, &entry);
    }
    if entry.kernel.is_empty() {
        return Err("this name has no kernel yet");
    }
    firmware.start_kernel(flint, &disk, &entry)
}

/// Do nothing, so that the text stays on the screen.
fn stay_here() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Rust needs to know what to do when the program cannot go on.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    stay_here()
}

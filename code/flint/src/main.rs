//! flint, a small bootloader.

#![no_std]
#![no_main]

mod keyboard;
mod menu;
mod screen;
mod uefi;

use core::panic::PanicInfo;
use uefi::{Status, SystemTable};

const CHOICES: [&str; 3] = [
    "Start the library's computer",
    "Try the new system",
    "Look for mistakes",
];
const SECONDS_TO_CHOOSE: u32 = 5;

/// The firmware starts flint here.
#[unsafe(no_mangle)]
extern "efiapi" fn efi_main(_flint: usize, firmware: &SystemTable) -> Status {
    firmware.stop_watchdog();
    loop {
        firmware.clear_screen();
        let chosen = menu::choose(firmware, &CHOICES, SECONDS_TO_CHOOSE);
        let choice = CHOICES[chosen];
        firmware.say(format_args!("\nYou chose: {choice}\n"));
        menu::pause(firmware);
    }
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

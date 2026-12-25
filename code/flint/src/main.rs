//! flint, a small bootloader.

#![no_std]
#![no_main]

mod screen;
mod uefi;

use core::panic::PanicInfo;
use uefi::{Status, SystemTable};

/// The firmware starts flint here.
#[unsafe(no_mangle)]
extern "efiapi" fn efi_main(_flint: usize, firmware: &SystemTable) -> Status {
    firmware.print("Hello from flint.\n");
    stay_here()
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

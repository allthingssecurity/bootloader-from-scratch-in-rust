//! spark, a tiny kernel. It says one thing and stops.

#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

/// flint jumps here.
#[unsafe(no_mangle)]
extern "sysv64" fn _start() -> ! {
    say("Hello from spark, a kernel of our own.\r\n");
    stop()
}

fn say(text: &str) {
    for letter in text.bytes() {
        send(letter);
    }
}

/// Send one letter out of the computer's serial port, number 0x3f8.
fn send(letter: u8) {
    // SAFETY: this hands a byte to the serial port and touches no memory.
    unsafe { asm!("out dx, al", in("dx") 0x3f8_u16, in("al") letter) };
}

/// Let the processor sleep, for ever.
fn stop() -> ! {
    loop {
        // SAFETY: `hlt` waits for something to happen, and changes nothing.
        unsafe { asm!("hlt") };
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    stop()
}

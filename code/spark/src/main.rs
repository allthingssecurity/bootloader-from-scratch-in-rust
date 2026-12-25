//! spark, a tiny kernel. It says one thing, draws one picture and stops.

#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;
use flint::canvas::Canvas;

const STEEL_BLUE: u32 = 0x27_50_6e;
const YELLOW: u32 = 0xff_d2_30;

/// The picture. Each `#` becomes a yellow square.
const PICTURE: [&str; 11] = [
    ".....####.",
    "....####..",
    "...####...",
    "..####....",
    ".########.",
    "....####..",
    "...####...",
    "..####....",
    "..###.....",
    ".##.......",
    ".#........",
];

/// flint jumps here.
#[unsafe(no_mangle)]
extern "sysv64" fn _start(canvas: &Canvas) -> ! {
    say("Hello from spark, a kernel of our own.\r\n");
    draw(canvas);
    say("The picture is ready.\r\n");
    stop()
}

/// Paint the whole screen, then the picture in the middle of it.
fn draw(canvas: &Canvas) {
    fill(canvas, 0, 0, canvas.width, canvas.height, STEEL_BLUE);
    let square = canvas.height / 20;
    let left = (canvas.width - PICTURE[0].len() * square) / 2;
    let top = (canvas.height - PICTURE.len() * square) / 2;
    for (row, line) in PICTURE.iter().enumerate() {
        for (column, letter) in line.bytes().enumerate() {
            if letter == b'#' {
                let x = left + column * square;
                let y = top + row * square;
                fill(canvas, x, y, square, square, YELLOW);
            }
        }
    }
}

/// Give all dots of a rectangle the same colour.
fn fill(
    canvas: &Canvas,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    colour: u32,
) {
    for y in top..top + height {
        for x in left..left + width {
            // SAFETY: flint gave us this memory, and `draw` stays inside.
            unsafe {
                let dot = canvas.first_dot.add(y * canvas.dots_per_row + x);
                dot.write_volatile(colour);
            }
        }
    }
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

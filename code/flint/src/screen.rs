//! Writing on the screen.

use crate::uefi::SystemTable;
use core::fmt;

#[derive(Clone, Copy)]
pub enum Colour {
    Grey = 7,
    Yellow = 14,
}

impl SystemTable {
    /// Write on the screen. `\n` starts a new line.
    pub fn print(&self, text: &str) {
        for letter in text.encode_utf16() {
            if letter == u16::from(b'\n') {
                self.print_letter(u16::from(b'\r'));
            }
            self.print_letter(letter);
        }
    }

    fn print_letter(&self, letter: u16) {
        // The firmware reads letters until it meets a zero.
        let letter_and_end = [letter, 0];
        // SAFETY: the firmware gave us this function, and the text ends
        // with a zero.
        unsafe {
            (self.output.output_string)(self.output, letter_and_end.as_ptr())
        };
    }

    /// Write text with values in it: `say(format_args!("{seconds} s"))`.
    pub fn say(&self, text: fmt::Arguments) {
        struct Writer<'a>(&'a SystemTable);
        impl fmt::Write for Writer<'_> {
            fn write_str(&mut self, piece: &str) -> fmt::Result {
                self.0.print(piece);
                Ok(())
            }
        }
        // Printing never fails here, so there is no error to look at.
        let _ = fmt::write(&mut Writer(self), text);
    }

    pub fn clear_screen(&self) {
        (self.output.clear_screen)(self.output);
    }

    pub fn go_to_top(&self) {
        (self.output.set_cursor_position)(self.output, 0, 0);
    }

    pub fn set_colour(&self, colour: Colour) {
        (self.output.set_attribute)(self.output, colour as usize);
    }
}

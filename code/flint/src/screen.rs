//! Writing on the screen.

use crate::uefi::SystemTable;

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
}

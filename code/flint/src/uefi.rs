//! What the firmware can do for us. Only the parts that flint uses.

/// The firmware's answer to a request. Zero means that it worked.
pub type Status = usize;

/// The list that the firmware hands to flint.
#[repr(C)]
pub struct SystemTable {
    _about_the_firmware: [usize; 5],
    _keyboard: [usize; 2],
    _screen_number: usize,
    pub output: &'static TextOutput,
}

/// The part of the list that is about writing on the screen.
#[repr(C)]
pub struct TextOutput {
    _reset: usize,
    pub output_string:
        unsafe extern "efiapi" fn(&TextOutput, *const u16) -> Status,
}

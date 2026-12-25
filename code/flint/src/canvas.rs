//! What flint tells spark about the screen. Both programs use this file, so
//! that both have the same idea of it.

/// The memory whose bytes are the dots on the screen. Each dot has four:
/// blue, green, red, and one that is not used.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Canvas {
    pub first_dot: *mut u32,
    pub width: usize,
    pub height: usize,
    /// How many dots it is from one dot to the dot below it.
    pub dots_per_row: usize,
}

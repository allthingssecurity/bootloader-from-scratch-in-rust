//! Tables that belong to one thing, such as a disk. The firmware calls them
//! protocols, and finds them by a number.

use crate::uefi::{Handle, Status};
use core::cell::Cell;

/// The number of a protocol. No two protocols in the world have the same.
#[repr(C)]
pub struct Guid(u32, u16, u16, [u8; 8]);

/// A table of functions that is found by its number.
pub trait Protocol {
    const NUMBER: Guid;
}

/// What the firmware knows about a program that it has loaded.
#[repr(C)]
pub struct LoadedImage {
    _revision_parent_and_system: [usize; 3],
    pub disk: Handle,
    _path: [usize; 2],
    /// Text that the program reads when it starts. We may change it.
    pub options_size: Cell<u32>,
    pub options: Cell<*const u16>,
}

impl Protocol for LoadedImage {
    const NUMBER: Guid = Guid(
        0x5b1b_31a1,
        0x9562,
        0x11d2,
        [0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
    );
}

/// The files on a disk.
#[repr(C)]
pub struct FileSystem {
    _revision: u64,
    pub open_volume:
        extern "efiapi" fn(&FileSystem, &mut Option<&'static File>) -> Status,
}

impl Protocol for FileSystem {
    const NUMBER: Guid = Guid(
        0x964e_5b22,
        0x6459,
        0x11d2,
        [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
    );
}

/// An open file or folder.
#[repr(C)]
pub struct File {
    _revision: u64,
    pub open: unsafe extern "efiapi" fn(
        &File,
        found: &mut Option<&'static File>,
        name: *const u16,
        mode: u64,
        attributes: u64,
    ) -> Status,
    pub close: extern "efiapi" fn(&File) -> Status,
    _delete: usize,
    pub read: unsafe extern "efiapi" fn(
        &File,
        size: &mut usize,
        room: *mut u8,
    ) -> Status,
    _write: usize,
    pub get_position: extern "efiapi" fn(&File, &mut u64) -> Status,
    pub set_position: extern "efiapi" fn(&File, u64) -> Status,
}

/// The screen as a field of dots.
#[repr(C)]
pub struct Graphics {
    _functions: [usize; 3],
    pub mode: &'static GraphicsMode,
}

#[repr(C)]
pub struct GraphicsMode {
    _numbers: [u32; 2],
    pub shape: &'static ScreenShape,
    _size_of_shape: usize,
    pub first_dot: usize,
}

#[repr(C)]
pub struct ScreenShape {
    _version: u32,
    pub width: u32,
    pub height: u32,
    pub colour_order: u32,
    _masks: [u32; 4],
    pub dots_per_row: u32,
}

impl Protocol for Graphics {
    const NUMBER: Guid = Guid(
        0x9042_a9de,
        0x23dc,
        0x4a38,
        [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
    );
}

/// A disk as a row of blocks, without files.
#[repr(C)]
pub struct BlockDisk {
    _revision: u64,
    pub media: &'static Media,
    _reset: usize,
    pub read: unsafe extern "efiapi" fn(
        &BlockDisk,
        media: u32,
        first_block: u64,
        size: usize,
        room: *mut u8,
    ) -> Status,
    pub write: unsafe extern "efiapi" fn(
        &BlockDisk,
        media: u32,
        first_block: u64,
        size: usize,
        bytes: *const u8,
    ) -> Status,
    pub flush: extern "efiapi" fn(&BlockDisk) -> Status,
}

#[repr(C)]
pub struct Media {
    pub number: u32,
    _yes_or_no: [u8; 5],
    pub block_size: u32,
}

impl Protocol for BlockDisk {
    const NUMBER: Guid = Guid(
        0x964e_5b21,
        0x6459,
        0x11d2,
        [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
    );
}

/// The number that belongs to the name of a place.
pub const PATH: Guid = Guid(
    0x0957_6e91,
    0x6d3f,
    0x11d2,
    [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
);

/// The number of "somebody here can load a file for you".
pub const LOAD_FILE: Guid = Guid(
    0x4006_c0c1,
    0xfcb3,
    0x403e,
    [0x99, 0x6d, 0x4a, 0x6c, 0x87, 0x24, 0xe0, 0x6d],
);

/// The number that Linux has chosen for its initial disk.
pub const LINUX_INITIAL_DISK: Guid = Guid(
    0x5568_e427,
    0x68fc,
    0x4f3d,
    [0xac, 0x74, 0xca, 0x55, 0x52, 0x31, 0xcc, 0x68],
);

//! Linux's initial disk. Linux asks the firmware for it by a number, and the
//! firmware passes the question on to us.

use crate::protocols::{Guid, LINUX_INITIAL_DISK, LOAD_FILE, PATH};
use crate::uefi::{Handle, Status, SystemTable};

/// The table that Linux gets when it asks. The rules describe only the
/// function; the bytes behind it are for us.
#[repr(C)]
pub struct InitialDisk {
    load_file: unsafe extern "efiapi" fn(
        &InitialDisk,
        path: usize,
        from_boot_list: bool,
        size: &mut usize,
        room: *mut u8,
    ) -> Status,
    bytes: &'static [u8],
}

impl InitialDisk {
    pub fn new(bytes: &'static [u8]) -> InitialDisk {
        InitialDisk {
            load_file: hand_over,
            bytes,
        }
    }
}

/// Linux calls this twice: first without any room, to learn the size, and
/// then with enough room.
unsafe extern "efiapi" fn hand_over(
    disk: &InitialDisk,
    _path: usize,
    _from_boot_list: bool,
    size: &mut usize,
    room: *mut u8,
) -> Status {
    const TOO_SMALL: Status = 1 << 63 | 5;
    let there_is_room = !room.is_null() && *size >= disk.bytes.len();
    *size = disk.bytes.len();
    if !there_is_room {
        return TOO_SMALL;
    }
    // SAFETY: Linux says that it has room for this many bytes.
    unsafe { room.copy_from(disk.bytes.as_ptr(), disk.bytes.len()) };
    0
}

/// The name of a place, as the firmware writes it: a list of parts, each
/// with its kind and its length, and a part that says "the end".
#[repr(C)]
struct Path {
    kind_and_length: [u8; 4],
    number: Guid,
    end: [u8; 4],
}

/// The place where Linux looks for its initial disk.
static PLACE: Path = Path {
    kind_and_length: [4, 3, 20, 0],
    number: LINUX_INITIAL_DISK,
    end: [0x7f, 0xff, 4, 0],
};

impl SystemTable {
    /// Tell the firmware that we have the initial disk.
    pub fn offer(&self, disk: &InitialDisk) -> Handle {
        let mut offer = 0;
        // SAFETY: each table belongs to its number, and both stay where they
        // are until `withdraw`.
        unsafe {
            let install = self.boot.install_protocol;
            install(&mut offer, &PATH, 0, &raw const PLACE as usize);
            install(&mut offer, &LOAD_FILE, 0, &raw const *disk as usize);
        }
        offer
    }

    pub fn withdraw(&self, offer: Handle, disk: &InitialDisk) {
        let uninstall = self.boot.uninstall_protocol;
        uninstall(offer, &LOAD_FILE, &raw const *disk as usize);
        uninstall(offer, &PATH, &raw const PLACE as usize);
    }
}

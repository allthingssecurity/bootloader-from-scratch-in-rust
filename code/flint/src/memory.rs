//! Asking the firmware for memory. It gives whole pages of 4,096 bytes.

use crate::disk::Reason;
use crate::uefi::SystemTable;

pub const PAGE: usize = 4096;

/// Tells the firmware that the memory holds a program.
const FOR_A_PROGRAM: u32 = 1;

impl SystemTable {
    /// At least this many bytes, anywhere.
    pub fn memory(&self, bytes: usize) -> Result<&'static mut [u8], Reason> {
        const ANYWHERE: u32 = 0;
        self.pages(ANYWHERE, 0, bytes)
    }

    /// At least this many bytes, at exactly this address. The address has to
    /// be the beginning of a page.
    pub fn memory_at(
        &self,
        address: usize,
        bytes: usize,
    ) -> Result<&'static mut [u8], Reason> {
        const EXACTLY_THERE: u32 = 2;
        self.pages(EXACTLY_THERE, address, bytes)
    }

    fn pages(
        &self,
        how: u32,
        address: usize,
        bytes: usize,
    ) -> Result<&'static mut [u8], Reason> {
        let count = bytes.div_ceil(PAGE).max(1);
        let mut address = address as u64;
        let status =
            (self.boot.allocate_pages)(how, FOR_A_PROGRAM, count, &mut address);
        if status != 0 {
            return Err("the memory is not free");
        }
        let start = address as *mut u8;
        // SAFETY: the firmware has just given us these pages, and to nobody
        // else. We never give them back.
        unsafe {
            // They still hold whatever was there before.
            start.write_bytes(0, count * PAGE);
            Ok(core::slice::from_raw_parts_mut(start, count * PAGE))
        }
    }
}

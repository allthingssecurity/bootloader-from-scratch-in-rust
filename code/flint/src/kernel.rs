//! Starting a kernel of our own.

use crate::disk::{Disk, Reason};
use crate::guard;
use crate::memory::PAGE;
use crate::uefi::{Handle, SystemTable};
use flint::canvas::Canvas;
use flint::elf::{self, Kernel};
use flint::settings::Entry;

impl SystemTable {
    /// Start a kernel. This comes back only if something is wrong.
    pub fn start_kernel(
        &self,
        flint: Handle,
        disk: &Disk,
        entry: &Entry,
    ) -> Result<(), Reason> {
        let file = disk.read_file(self, entry.kernel)?;
        guard::check(file, entry.fingerprint)?;
        let kernel = elf::read(file)?;
        self.put_in_place(&kernel)?;
        let canvas = self.canvas()?;

        // SAFETY: the kernel's file says that the program begins here, and
        // its pieces are in their places.
        let start = unsafe {
            core::mem::transmute::<usize, extern "sysv64" fn(&Canvas) -> !>(
                kernel.entry,
            )
        };
        self.say_goodbye(flint)?;
        start(&canvas)
    }

    /// Copy each piece of the kernel to its address.
    fn put_in_place(&self, kernel: &Kernel) -> Result<(), Reason> {
        let (from, to) = kernel.from_to();
        let from = from - from % PAGE;
        // This memory is all zeros, so only the bytes have to be copied.
        let memory = self.memory_at(from, to - from)?;
        for piece in kernel.pieces() {
            let start = piece.address - from;
            let end = start + piece.bytes.len();
            memory[start..end].copy_from_slice(piece.bytes);
            self.say(format_args!(
                "  {} bytes at {:#x}\n",
                piece.bytes.len(),
                piece.address,
            ));
        }
        Ok(())
    }
}

//! Starting Linux. Its kernel is also a program for the firmware, so the
//! firmware can load it, and Linux says goodbye to the firmware itself.

use crate::disk::{Disk, Reason};
use crate::guard;
use crate::initial_disk::InitialDisk;
use crate::protocols::LoadedImage;
use crate::uefi::{ACCESS_DENIED, Handle, SECURITY_VIOLATION, SystemTable};
use flint::settings::Entry;

const LONGEST_OPTIONS: usize = 1000;

impl SystemTable {
    /// Start Linux. This comes back only if something is wrong.
    pub fn start_linux(
        &self,
        flint: Handle,
        disk: &Disk,
        entry: &Entry,
    ) -> Result<(), Reason> {
        let kernel = disk.read_file(self, entry.linux)?;
        let initrd = disk.read_file(self, entry.initrd)?;
        guard::check(initrd, entry.fingerprint)?;
        let initial_disk = InitialDisk::new(initrd);
        let linux = self.load(flint, kernel)?;

        // The command line, two bytes for each letter, and a zero.
        let mut options = [0u16; LONGEST_OPTIONS + 1];
        if entry.options.len() > LONGEST_OPTIONS {
            return Err("the options are too long");
        }
        let letters = entry.options.encode_utf16();
        for (place, letter) in options.iter_mut().zip(letters) {
            *place = letter;
        }
        let image: &LoadedImage =
            self.table_of(linux).ok_or("the kernel was not loaded")?;
        image.options.set(options.as_ptr());
        image.options_size.set(entry.options.len() as u32 * 2 + 2);

        let offer = self.offer(&initial_disk);
        (self.boot.start_image)(linux, 0, 0);
        // If all is well, nobody ever gets here.
        self.withdraw(offer, &initial_disk);
        Err("Linux gave up")
    }

    /// Let the firmware take the kernel's file apart, as it did with flint.
    fn load(&self, flint: Handle, kernel: &[u8]) -> Result<Handle, Reason> {
        let mut program = 0;
        // SAFETY: the file is as long as we say.
        let status = unsafe {
            let (file, size) = (kernel.as_ptr(), kernel.len());
            (self.boot.load_image)(false, flint, 0, file, size, &mut program)
        };
        match status {
            0 => Ok(program),
            ACCESS_DENIED | SECURITY_VIOLATION => {
                Err("the firmware refuses the kernel")
            }
            _ => Err("the firmware cannot load the kernel"),
        }
    }
}

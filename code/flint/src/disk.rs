//! Reading files from the disk that flint was started from.

use crate::protocols::{File, FileSystem, LoadedImage, Protocol};
use crate::uefi::{Handle, SystemTable};

/// Why something did not work, for the person at the screen.
pub type Reason = &'static str;

const LONGEST_NAME: usize = 64;

pub struct Disk {
    top_folder: &'static File,
}

impl SystemTable {
    /// Ask the firmware for one of the tables that belong to a thing.
    pub fn table_of<T: Protocol>(&self, thing: Handle) -> Option<&'static T> {
        let mut table = None;
        // SAFETY: the number says which table we get, and `Protocol` keeps
        // number and table together.
        unsafe {
            let place = (&raw mut table).cast();
            (self.boot.handle_protocol)(thing, &T::NUMBER, place);
        }
        table
    }

    /// Open the disk that flint itself came from.
    pub fn open_disk(&self, flint: Handle) -> Result<Disk, Reason> {
        let image: &LoadedImage =
            self.table_of(flint).ok_or("flint does not know its disk")?;
        let files: &FileSystem = self
            .table_of(image.disk)
            .ok_or("there are no files on the disk")?;
        let mut top_folder = None;
        (files.open_volume)(files, &mut top_folder);
        let top_folder = top_folder.ok_or("the disk does not open")?;
        Ok(Disk { top_folder })
    }
}

impl Disk {
    /// Read a short text file into `room`.
    pub fn read_text<'a>(
        &self,
        name: &str,
        room: &'a mut [u8],
    ) -> Result<&'a str, Reason> {
        let file = self.open(name)?;
        let mut size = room.len();
        // SAFETY: the firmware writes at most `size` bytes, and there is
        // room for that many. It changes `size` to what it has written.
        let status = unsafe { (file.read)(file, &mut size, room.as_mut_ptr()) };
        (file.close)(file);
        if status != 0 {
            return Err("the file cannot be read");
        }
        if size == room.len() {
            return Err("the file is too long");
        }
        str::from_utf8(&room[..size]).map_err(|_| "the file is not plain text")
    }

    /// Read a file of any size into memory of its own.
    pub fn read_file(
        &self,
        firmware: &SystemTable,
        name: &str,
    ) -> Result<&'static [u8], Reason> {
        const THE_END: u64 = u64::MAX;
        let file = self.open(name)?;
        // The place where a file ends is also its size.
        let mut end = 0;
        (file.set_position)(file, THE_END);
        (file.get_position)(file, &mut end);
        (file.set_position)(file, 0);

        let mut size = end as usize;
        let room = firmware.memory(size)?;
        // SAFETY: there is room for `size` bytes.
        let status = unsafe { (file.read)(file, &mut size, room.as_mut_ptr()) };
        (file.close)(file);
        if status != 0 || size as u64 != end {
            return Err("the file cannot be read");
        }
        Ok(&room[..size])
    }

    fn open(&self, name: &str) -> Result<&'static File, Reason> {
        const TO_READ: u64 = 1;
        // The firmware wants two bytes for each letter, and a zero at the end.
        let mut wide_name = [0u16; LONGEST_NAME + 1];
        if name.len() > LONGEST_NAME {
            return Err("the file's name is too long");
        }
        for (place, letter) in wide_name.iter_mut().zip(name.encode_utf16()) {
            // Between a folder and its file the firmware wants a `\`.
            let slash = letter == u16::from(b'/');
            *place = if slash { u16::from(b'\\') } else { letter };
        }
        let mut file = None;
        // SAFETY: the name ends with a zero.
        unsafe {
            let folder = self.top_folder;
            (folder.open)(folder, &mut file, wide_name.as_ptr(), TO_READ, 0)
        };
        file.ok_or("the file is not on the disk")
    }
}

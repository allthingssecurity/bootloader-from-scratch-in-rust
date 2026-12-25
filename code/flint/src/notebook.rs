//! The notebook is a tiny disk of its own, without files: one page of text.
//! Linux can write on it as easily as flint can.

use crate::disk::Reason;
use crate::protocols::{BlockDisk, Protocol};
use crate::uefi::SystemTable;
use flint::settings::Entry;
use flint::tries::{self, PAGE_SIZE, Page};

pub struct Notebook {
    disk: &'static BlockDisk,
    page: Page,
}

impl SystemTable {
    /// Look at the first block of each disk until one is our notebook.
    pub fn find_notebook(&self) -> Option<Notebook> {
        const BY_PROTOCOL: u32 = 2;
        let mut disks = [0; 32];
        let mut size = size_of_val(&disks);
        // SAFETY: the firmware writes at most `size` bytes into the list.
        let status = unsafe {
            let list = disks.as_mut_ptr();
            let find = self.boot.locate_handle;
            find(BY_PROTOCOL, &BlockDisk::NUMBER, 0, &mut size, list)
        };
        if status != 0 {
            return None;
        }
        let count = size / size_of_val(&disks[0]);
        disks[..count].iter().find_map(|&disk| {
            let disk: &BlockDisk = self.table_of(disk)?;
            let page = disk.read_first_block()?;
            page.text()?;
            Some(Notebook { disk, page })
        })
    }
}

impl Notebook {
    pub fn text(&self) -> Option<&str> {
        self.page.text()
    }

    /// Write down that one try fewer is left. This has to be on the disk
    /// before the system starts, or a crash would not count.
    pub fn count_one_try(&mut self, entry: &Entry) -> Result<(), Reason> {
        let left = tries::left(entry, self.text().unwrap_or(""));
        let left = left.saturating_sub(1);
        let system = entry.system;
        self.page = Page::new(format_args!("{system} tries left: {left}"));
        self.disk.write_first_block(&self.page)
    }
}

impl BlockDisk {
    fn read_first_block(&self) -> Option<Page> {
        if self.media.block_size as usize != PAGE_SIZE {
            return None;
        }
        let mut page = Page([0; PAGE_SIZE]);
        // SAFETY: a page has room for one block.
        let status = unsafe {
            let (number, place) = (self.media.number, page.0.as_mut_ptr());
            (self.read)(self, number, 0, PAGE_SIZE, place)
        };
        (status == 0).then_some(page)
    }

    fn write_first_block(&self, page: &Page) -> Result<(), Reason> {
        // SAFETY: a page is as long as one block.
        let written = unsafe {
            let (number, place) = (self.media.number, page.0.as_ptr());
            (self.write)(self, number, 0, PAGE_SIZE, place)
        };
        // The disk may keep the text in its own memory for a while. Not now.
        if written != 0 || (self.flush)(self) != 0 {
            return Err("the notebook cannot be written");
        }
        Ok(())
    }
}

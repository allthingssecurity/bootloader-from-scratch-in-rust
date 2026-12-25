//! The firmware steps aside.

use crate::disk::Reason;
use crate::memory::PAGE;
use crate::protocols::{Graphics, Protocol};
use crate::uefi::{Handle, SystemTable};
use flint::canvas::Canvas;
use flint::memory_map::{self, megabytes};

/// The firmware's list of who uses which memory.
struct MemoryMap {
    size: usize,
    line_length: usize,
    /// Changes whenever the list changes.
    ticket: usize,
}

impl SystemTable {
    /// Find the memory that is shown on the screen.
    pub fn canvas(&self) -> Result<Canvas, Reason> {
        const BLUE_GREEN_RED: u32 = 1;
        let mut graphics: Option<&Graphics> = None;
        // SAFETY: the number says which table we get.
        unsafe {
            let place = (&raw mut graphics).cast();
            (self.boot.locate_protocol)(&Graphics::NUMBER, 0, place);
        }
        let mode = graphics.ok_or("there is no screen to draw on")?.mode;
        let shape = mode.shape;
        if shape.colour_order != BLUE_GREEN_RED {
            return Err("the screen's colours are in another order");
        }
        Ok(Canvas {
            first_dot: mode.first_dot as *mut u32,
            width: shape.width as usize,
            height: shape.height as usize,
            dots_per_row: shape.dots_per_row as usize,
        })
    }

    /// Show who uses the memory, then ask the firmware to stop working.
    /// After this, nothing in `SystemTable` may be used.
    pub fn say_goodbye(&self, flint: Handle) -> Result<(), Reason> {
        // Ask for the room first: asking for memory changes the list.
        let room = self.memory(16 * PAGE)?;
        let map = self.memory_map(room)?;
        let users = memory_map::count(&room[..map.size], map.line_length);
        for (pages, user) in [
            (users.nobody, "nobody's"),
            (users.flint, "flint's"),
            (users.firmware_for_now, "the firmware's, until the goodbye"),
            (users.firmware_for_good, "the firmware's, for good"),
        ] {
            let size = megabytes(pages);
            self.say(format_args!("  {size:4} MB of memory: {user}\n"));
        }

        // If the list has changed since we got it, the firmware says no. Then
        // we need a new one.
        for _ in 0..3 {
            let Ok(map) = self.memory_map(room) else {
                break;
            };
            if (self.boot.exit_boot_services)(flint, map.ticket) == 0 {
                return Ok(());
            }
        }
        // After a first "no" the firmware may not even print. Stop here.
        crate::stay_here()
    }

    /// Get the list, and the ticket that comes with it.
    fn memory_map(&self, room: &mut [u8]) -> Result<MemoryMap, Reason> {
        let mut map = MemoryMap {
            size: room.len(),
            line_length: 0,
            ticket: 0,
        };
        // SAFETY: the firmware writes at most `size` bytes.
        let status = unsafe {
            (self.boot.get_memory_map)(
                &mut map.size,
                room.as_mut_ptr(),
                &mut map.ticket,
                &mut map.line_length,
                &mut 0,
            )
        };
        if status != 0 {
            return Err("the firmware does not show its list of memory");
        }
        Ok(map)
    }
}

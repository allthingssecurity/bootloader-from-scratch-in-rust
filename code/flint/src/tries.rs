//! The notebook: one line of text that says how the newest system is doing.
//!
//! Before each start flint counts one try down. A system that has started
//! well says so itself. So a start that fails, for whatever reason, is a try
//! that is gone.

use crate::settings::Entry;
use core::fmt;

pub const PAGE_SIZE: usize = 512;
const TITLE: &str = "notebook:";

/// The only page of the notebook: a line of text, spaces, and an end.
#[repr(C, align(512))]
pub struct Page(pub [u8; PAGE_SIZE]);

impl Page {
    /// Write the whole page. What does not fit is left out.
    pub fn new(text: fmt::Arguments) -> Page {
        struct Pen {
            page: Page,
            place: usize,
        }
        impl fmt::Write for Pen {
            fn write_str(&mut self, piece: &str) -> fmt::Result {
                for &byte in piece.as_bytes() {
                    if self.place < PAGE_SIZE - 1 {
                        self.page.0[self.place] = byte;
                        self.place += 1;
                    }
                }
                Ok(())
            }
        }
        let mut page = Page([b' '; PAGE_SIZE]);
        page.0[PAGE_SIZE - 1] = b'\n';
        let mut pen = Pen { page, place: 0 };
        let _ = fmt::write(&mut pen, format_args!("{TITLE} {text}"));
        pen.page
    }

    /// The line, if this is a page of our notebook.
    pub fn text(&self) -> Option<&str> {
        let line = self.0.split(|&byte| byte == b'\n').next()?;
        let text = str::from_utf8(line).ok()?.trim_end();
        text.starts_with(TITLE).then_some(text)
    }
}

/// How often this system may still be tried.
pub fn left(entry: &Entry, note: &str) -> u32 {
    let note = note.strip_prefix(TITLE).unwrap_or("").trim_start();
    let (system, how_it_does) = note.split_once(' ').unwrap_or((note, ""));
    if system != entry.system {
        // The note is about another system, so this one is new.
        return entry.tries;
    }
    if how_it_does == "is good" {
        return entry.tries;
    }
    // A line that makes no sense is no reason to go on trying.
    let number = how_it_does.strip_prefix("tries left: ");
    number.and_then(|number| number.parse().ok()).unwrap_or(0)
}

/// Which entry to start if nobody chooses: the first that is not counted or
/// has tries left. If there is none, the last one.
pub fn first_to_start(entries: &[Entry], note: Option<&str>) -> usize {
    let may_start = |entry: &Entry| match note {
        _ if entry.tries == 0 => true,
        Some(note) => left(entry, note) > 0,
        // Without the notebook nobody can count.
        None => false,
    };
    let first = entries.iter().position(may_start);
    first.unwrap_or(entries.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW: Entry = Entry {
        name: "new",
        system: "system-2",
        tries: 3,
        kernel: "",
        linux: "",
        initrd: "",
        options: "",
        fingerprint: "",
    };
    const OLD: Entry = Entry {
        name: "old",
        system: "",
        tries: 0,
        ..NEW
    };

    #[test]
    fn a_page_can_be_written_and_read() {
        let page = Page::new(format_args!("system-2 tries left: {}", 2));
        assert_eq!(page.text(), Some("notebook: system-2 tries left: 2"));
        assert_eq!(page.0[PAGE_SIZE - 1], b'\n');
        assert_eq!(Page([0; PAGE_SIZE]).text(), None);
        let long = "x".repeat(600);
        let page = Page::new(format_args!("{long}"));
        assert_eq!(page.text().unwrap().len(), PAGE_SIZE - 1);
    }

    #[test]
    fn the_note_says_how_many_tries_are_left() {
        assert_eq!(left(&NEW, "notebook: empty"), 3);
        assert_eq!(left(&NEW, "notebook: system-1 tries left: 0"), 3);
        assert_eq!(left(&NEW, "notebook: system-2 tries left: 1"), 1);
        assert_eq!(left(&NEW, "notebook: system-2 tries left: 0"), 0);
        assert_eq!(left(&NEW, "notebook: system-2 is good"), 3);
        assert_eq!(left(&NEW, "notebook: system-2 tries left: many"), 0);
        assert_eq!(left(&NEW, "notebook: system-2"), 0);
    }

    #[test]
    fn the_old_system_starts_when_no_tries_are_left() {
        let both = [NEW, OLD];
        let used_up = Some("notebook: system-2 tries left: 0");
        assert_eq!(first_to_start(&both, Some("notebook: empty")), 0);
        assert_eq!(first_to_start(&both, used_up), 1);
        assert_eq!(first_to_start(&both, None), 1);
        assert_eq!(first_to_start(&[NEW], used_up), 0);
    }
}

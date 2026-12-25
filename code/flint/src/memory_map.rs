//! Reads the firmware's list of who uses which part of the memory.

const PAGES_PER_MEGABYTE: u64 = 256;

/// How many pages each of them has.
#[derive(Debug, Default, PartialEq)]
pub struct Users {
    pub nobody: u64,
    pub flint: u64,
    /// The firmware, until we say goodbye.
    pub firmware_for_now: u64,
    /// The firmware and the hardware, for good.
    pub firmware_for_good: u64,
}

/// Add up the pages. The firmware says how long each line of its list is,
/// because newer firmware may have longer lines than we know.
pub fn count(list: &[u8], line_length: usize) -> Users {
    let mut users = Users::default();
    for line in list.chunks_exact(line_length) {
        let pages = number(&line[24..32]);
        match number(&line[0..4]) {
            1 | 2 => users.flint += pages,
            3 | 4 => users.firmware_for_now += pages,
            5 | 6 | 9 | 10 => users.firmware_for_good += pages,
            7 => users.nobody += pages,
            // Not memory at all, or broken.
            _ => {}
        }
    }
    users
}

/// Pages as megabytes, rounded up.
pub fn megabytes(pages: u64) -> u64 {
    pages.div_ceil(PAGES_PER_MEGABYTE)
}

/// A number that is stored with its small end first.
fn number(bytes: &[u8]) -> u64 {
    let from_the_top = bytes.iter().rev();
    from_the_top.fold(0, |number, &byte| (number << 8) + u64::from(byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_added_up() {
        // Lines of 48 bytes: the kind at the front, the pages at 24.
        let line = |kind: u8, pages: u64| {
            let mut line = [0xee; 48];
            line[..4].copy_from_slice(&[kind, 0, 0, 0]);
            line[24..32].copy_from_slice(&pages.to_le_bytes());
            line
        };
        let list = [
            line(7, 1000),
            line(4, 20),
            line(0, 99999),
            line(1, 3),
            line(7, 24),
            line(6, 5),
        ];
        let users = count(&list.concat(), 48);
        let expected = Users {
            nobody: 1024,
            flint: 3,
            firmware_for_now: 20,
            firmware_for_good: 5,
        };
        assert_eq!(users, expected);
        assert_eq!(megabytes(1024), 4);
        assert_eq!(megabytes(1), 1);
    }
}

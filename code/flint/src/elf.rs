//! Reads the list at the front of a kernel's file. It says which piece of
//! the file belongs at which address. A file of this shape is called ELF.

const MOST_PIECES: usize = 8;
const BROKEN: &str = "the kernel's file is broken";

/// One piece of the kernel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Piece<'a> {
    pub address: usize,
    pub bytes: &'a [u8],
    /// Larger than the bytes when a piece ends with zeros, because the file
    /// does not store those.
    pub size_in_memory: usize,
}

#[derive(Debug, Default)]
pub struct Kernel<'a> {
    /// The address where the kernel begins to run.
    pub entry: usize,
    pieces: [Piece<'a>; MOST_PIECES],
    count: usize,
}

impl<'a> Kernel<'a> {
    pub fn pieces(&self) -> &[Piece<'a>] {
        &self.pieces[..self.count]
    }

    /// The address of the first byte, and the address after the last one.
    pub fn from_to(&self) -> (usize, usize) {
        let pieces = self.pieces().iter();
        let from = pieces.clone().map(|piece| piece.address).min();
        let to = pieces.map(|piece| piece.address + piece.size_in_memory);
        (from.unwrap_or(0), to.max().unwrap_or(0))
    }
}

/// Find the pieces of a kernel in its file.
pub fn read(file: &[u8]) -> Result<Kernel<'_>, &'static str> {
    // After the name come a 2 for 64 bits and a 1 for "small end first".
    if !file.starts_with(b"\x7fELF\x02\x01") {
        return Err("the file is not a kernel");
    }
    const PC: usize = 62;
    const FIXED_PLACE: usize = 2;
    if number(file, 18, 2)? != PC {
        return Err("the kernel is made for another computer");
    }
    if number(file, 16, 2)? != FIXED_PLACE {
        return Err("the kernel does not say where in memory it belongs");
    }
    let mut kernel = Kernel {
        entry: number(file, 24, 8)?,
        ..Default::default()
    };
    let list = number(file, 32, 8)?;
    let line_length = number(file, 54, 2)?;
    for index in 0..number(file, 56, 2)? {
        const LOAD_ME: usize = 1;
        let line = part(file, list, (index + 1) * line_length)?;
        let line = &line[index * line_length..];
        if number(line, 0, 4)? != LOAD_ME {
            continue;
        }
        let piece = Piece {
            address: number(line, 24, 8)?,
            bytes: part(file, number(line, 8, 8)?, number(line, 32, 8)?)?,
            size_in_memory: number(line, 40, 8)?,
        };
        let end = piece.address.checked_add(piece.size_in_memory);
        if end.is_none() || piece.bytes.len() > piece.size_in_memory {
            return Err(BROKEN);
        }
        let place = kernel.pieces.get_mut(kernel.count);
        *place.ok_or("the kernel has too many pieces")? = piece;
        kernel.count += 1;
    }
    let (from, to) = kernel.from_to();
    if !(from..to).contains(&kernel.entry) {
        return Err(BROKEN);
    }
    Ok(kernel)
}

/// So many bytes of the file, if they are there.
fn part(file: &[u8], start: usize, size: usize) -> Result<&[u8], &'static str> {
    let end = start.checked_add(size).ok_or(BROKEN)?;
    file.get(start..end).ok_or(BROKEN)
}

/// A number that is stored in the file, with its small end first.
fn number(file: &[u8], at: usize, size: usize) -> Result<usize, &'static str> {
    let bytes = part(file, at, size)?.iter().rev();
    Ok(bytes.fold(0, |number, &byte| (number << 8) + usize::from(byte)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with one piece: the 4 bytes at 120, placed at 0x2000000,
    /// where they are followed by 12 zeros.
    fn small() -> Vec<u8> {
        let mut file = vec![0; 124];
        file[..6].copy_from_slice(b"\x7fELF\x02\x01");
        file[120..].copy_from_slice(b"code");
        // Where each number goes, how many bytes it has, and the number.
        let numbers: [(usize, usize, u64); 11] = [
            (16, 2, 2),
            (18, 2, 62),
            (24, 8, 0x200_0002),
            (32, 8, 64),
            (54, 2, 56),
            (56, 2, 1),
            (64, 4, 1),
            (72, 8, 120),
            (88, 8, 0x200_0000),
            (96, 8, 4),
            (104, 8, 16),
        ];
        for (at, size, number) in numbers {
            let bytes = &number.to_le_bytes()[..size];
            file[at..at + size].copy_from_slice(bytes);
        }
        file
    }

    #[test]
    fn a_piece_is_found() {
        let file = small();
        let kernel = read(&file).unwrap();
        assert_eq!(kernel.entry, 0x200_0002);
        let bytes: &[u8] = b"code";
        let address = 0x200_0000;
        let piece = Piece {
            address,
            bytes,
            size_in_memory: 16,
        };
        assert_eq!(kernel.pieces(), [piece]);
        assert_eq!(kernel.from_to(), (address, address + 16));
    }

    #[test]
    fn other_files_are_refused() {
        assert_eq!(read(b"MZ").unwrap_err(), "the file is not a kernel");
        let other = "the kernel is made for another computer";
        let anywhere = "the kernel does not say where in memory it belongs";
        for (at, byte, what) in [(18, 183, other), (16, 3, anywhere)] {
            let mut file = small();
            file[at] = byte;
            assert_eq!(read(&file).unwrap_err(), what);
        }
    }

    #[test]
    fn a_broken_list_is_refused() {
        // A file that ends too early, at any place.
        let file = small();
        for length in 6..file.len() {
            assert_eq!(read(&file[..length]).unwrap_err(), BROKEN);
        }
        // More bytes than memory, an address past the end of all memory, a
        // piece outside the file, and a beginning outside the pieces.
        for (at, byte) in [(104, 3), (95, 0xff), (72, 121), (24, 0x10)] {
            let mut file = small();
            file[at] = byte;
            if at == 95 {
                file[88..96].fill(0xff);
            }
            assert_eq!(read(&file).unwrap_err(), BROKEN, "byte {at}");
        }
    }
}

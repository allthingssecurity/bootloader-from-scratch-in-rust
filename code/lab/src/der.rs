//! Signatures are stored as boxes in boxes. Each box begins with one byte
//! for its kind and then its length. These rules are called DER.

pub const NUMBER: u8 = 0x02;
pub const BYTES: u8 = 0x04;
pub const NOTHING: &[u8] = &[0x05, 0x00];
pub const NAME: u8 = 0x06;
pub const LIST: u8 = 0x30;
pub const SET: u8 = 0x31;
/// Boxes whose meaning depends on where they are.
pub const FIELD_0: u8 = 0xa0;
pub const FIELD_2: u8 = 0xa2;
pub const TEXT_0: u8 = 0x80;

/// Put parts into a box.
pub fn pack(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let inside = parts.concat();
    let mut packed = vec![kind];
    if inside.len() < 128 {
        packed.push(inside.len() as u8);
    } else {
        // A long length: first how many bytes it has, then those bytes.
        let length = inside.len().to_be_bytes();
        let zeros = length.iter().take_while(|&&byte| byte == 0).count();
        packed.push(0x80 | (length.len() - zeros) as u8);
        packed.extend(&length[zeros..]);
    }
    packed.extend(inside);
    packed
}

/// The first box, what is inside it, and what follows it.
pub fn unpack(bytes: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let first = usize::from(*bytes.get(1)?);
    let (start, length) = if first < 128 {
        (2, first)
    } else {
        let start = 2 + (first - 128);
        let length = bytes.get(2..start)?.iter();
        (
            start,
            length.fold(0, |all, &byte| (all << 8) + usize::from(byte)),
        )
    };
    let inside = bytes.get(start..start + length)?;
    let (whole, rest) = bytes.split_at(start + length);
    Some((whole, inside, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_long_boxes() {
        assert_eq!(pack(NUMBER, &[&[1]]), [2, 1, 1]);
        for (size, head) in [
            (127, vec![4, 127]),
            (128, vec![4, 0x81, 128]),
            (300, vec![4, 0x82, 1, 44]),
        ] {
            let inside = vec![7; size];
            let packed = pack(BYTES, &[&inside]);
            assert_eq!(packed[..head.len()], head);
            let more = [&packed[..], &[9]].concat();
            let expected = (&packed[..], &inside[..], &[9][..]);
            assert_eq!(unpack(&more), Some(expected));
        }
        assert_eq!(unpack(&[4, 5, 1]), None);
    }
}

//! Packs files the way Linux unpacks its initial disk. Linux accepts several
//! such archives one after the other, so ours can follow Alpine's.

/// An archive with these files, each allowed to run as a program.
pub fn pack(files: &[(&str, &str)]) -> Vec<u8> {
    let mut archive = Vec::new();
    for (name, text) in files {
        add(&mut archive, name, text, 0o100755);
    }
    // This name marks the end.
    add(&mut archive, "TRAILER!!!", "", 0);
    archive
}

fn add(archive: &mut Vec<u8>, name: &str, text: &str, mode: usize) {
    // Thirteen numbers of eight digits. Most of them may be zero.
    let mut numbers = [0; 13];
    numbers[1] = mode;
    numbers[4] = 1;
    numbers[6] = text.len();
    numbers[11] = name.len() + 1;
    archive.extend(b"070701");
    for number in numbers {
        archive.extend(format!("{number:08x}").bytes());
    }
    archive.extend(name.bytes().chain([0]));
    fill_up(archive);
    archive.extend(text.bytes());
    fill_up(archive);
}

/// Every part begins at a multiple of four.
pub fn fill_up(archive: &mut Vec<u8>) {
    archive.resize(archive.len().next_multiple_of(4), 0);
}

#[cfg(test)]
mod tests {
    use super::pack;

    #[test]
    fn one_small_file() {
        let archive = pack(&[("start", "hello")]);
        assert_eq!(archive.len() % 4, 0);
        // 6 letters and 13 × 8 digits, the name with its zero, the text.
        assert_eq!(&archive[..6], b"070701");
        assert_eq!(&archive[54..62], b"00000005");
        assert_eq!(&archive[110..116], b"start\0");
        assert_eq!(&archive[116..124], b"hello\0\0\0");
        assert_eq!(&archive[124..130], b"070701");
    }
}

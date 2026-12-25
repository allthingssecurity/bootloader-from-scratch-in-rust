//! Reads `flint.txt`, the file that says what the menu offers.
//!
//! Each line is a word and what belongs to it. Empty lines and lines that
//! begin with `#` are for people.

const MOST_ENTRIES: usize = 8;

/// One line of the menu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Entry<'a> {
    pub name: &'a str,
    /// The file of a kernel of our own.
    pub kernel: &'a str,
    /// The file of a Linux kernel, its initial disk and its command line.
    pub linux: &'a str,
    pub initrd: &'a str,
    pub options: &'a str,
    /// The fingerprint of the kernel of our own, or of the initial disk.
    pub fingerprint: &'a str,
    /// The name that the notebook uses, and how often to try this system.
    /// Zero means that nobody counts.
    pub system: &'a str,
    pub tries: u32,
}

/// Everything the file says.
#[derive(Debug, Default, PartialEq)]
pub struct Settings<'a> {
    /// How long the menu waits for a key.
    pub seconds: u32,
    entries: [Entry<'a>; MOST_ENTRIES],
    count: usize,
}

/// A line that flint does not understand, counted from 1.
#[derive(Debug, PartialEq)]
pub struct Mistake {
    pub line: usize,
    pub what: &'static str,
}

impl<'a> Settings<'a> {
    pub fn entries(&self) -> &[Entry<'a>] {
        &self.entries[..self.count]
    }

    /// The names alone, for the menu. Only the first `entries().len()` count.
    pub fn names(&self) -> [&'a str; MOST_ENTRIES] {
        self.entries.map(|entry| entry.name)
    }

    /// Make room for one more entry.
    fn add(&mut self, entry: Entry<'a>) -> Result<(), &'static str> {
        let place = self.entries.get_mut(self.count);
        *place.ok_or("there is room for eight names only")? = entry;
        self.count += 1;
        Ok(())
    }

    /// The entry that the lines after a name belong to.
    fn last(&mut self) -> Result<&mut Entry<'a>, &'static str> {
        self.entries[..self.count]
            .last_mut()
            .ok_or("a name has to come first")
    }

    /// Follow one line of the file.
    fn follow(&mut self, line: &'a str) -> Result<(), &'static str> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        if rest.is_empty() {
            return Err("something is missing after the first word");
        }
        match word {
            "wait" => {
                self.seconds = rest.parse().map_err(|_| "not a number")?;
            }
            "name" => self.add(Entry {
                name: rest,
                ..Entry::default()
            })?,
            "kernel" => self.last()?.kernel = rest,
            "linux" => self.last()?.linux = rest,
            "initrd" => self.last()?.initrd = rest,
            "options" => self.last()?.options = rest,
            "sha256" => self.last()?.fingerprint = rest,
            "tries" => {
                let (system, tries) =
                    rest.split_once(' ').ok_or("a number is missing")?;
                let entry = self.last()?;
                entry.system = system;
                entry.tries = tries.parse().map_err(|_| "not a number")?;
            }
            _ => return Err("flint does not know the first word"),
        }
        Ok(())
    }
}

/// Read the whole file.
pub fn read(text: &str) -> Result<Settings<'_>, Mistake> {
    let mut settings = Settings::default();
    let mut number = 0;
    for line in text.lines() {
        number += 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let followed = settings.follow(line);
        followed.map_err(|what| Mistake { line: number, what })?;
    }
    if settings.count == 0 {
        let what = "the file ends, and there was no name";
        return Err(Mistake { line: number, what });
    }
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mistake(text: &str) -> (usize, &str) {
        let mistake = read(text).unwrap_err();
        (mistake.line, mistake.what)
    }

    #[test]
    fn the_words_are_understood() {
        let text = "# Our computer\r\nwait 5\r\n\r\nname One\n  name  Two 2 \n";
        let settings = read(text).unwrap();
        assert_eq!(settings.seconds, 5);
        assert_eq!(settings.entries().len(), 2);
        assert_eq!(settings.names()[..2], ["One", "Two 2"]);
    }

    #[test]
    fn mistakes_come_with_their_line() {
        let unknown = "flint does not know the first word";
        assert_eq!(mistake("wait 5\nnmae One"), (2, unknown));
        assert_eq!(mistake("wait five\nname One"), (1, "not a number"));
        let missing = "something is missing after the first word";
        assert_eq!(mistake("name One\n\nname "), (3, missing));
        let empty = "the file ends, and there was no name";
        assert_eq!(mistake("# nothing\n"), (1, empty));
        assert_eq!(mistake(""), (0, empty));
    }

    #[test]
    fn a_kernel_belongs_to_the_name_before_it() {
        let settings = read("name A\nkernel spark\nname B").unwrap();
        assert_eq!(settings.entries()[0].kernel, "spark");
        assert_eq!(settings.entries()[1].kernel, "");
        assert_eq!(mistake("kernel spark"), (1, "a name has to come first"));
    }

    #[test]
    fn linux_has_three_lines() {
        let text = "name L\nlinux a/k\ninitrd a/i\noptions quiet x=/bin/sh\n";
        let settings = read(text).unwrap();
        let entry = settings.entries()[0];
        assert_eq!((entry.linux, entry.initrd), ("a/k", "a/i"));
        assert_eq!(entry.options, "quiet x=/bin/sh");
        let signed = read("name L\nsha256 12ab\n").unwrap();
        assert_eq!(signed.entries()[0].fingerprint, "12ab");
    }

    #[test]
    fn tries_have_a_name_and_a_number() {
        let settings = read("name A\ntries system-2 3").unwrap();
        let entry = settings.entries()[0];
        assert_eq!((entry.system, entry.tries), ("system-2", 3));
        let missing = "a number is missing";
        assert_eq!(mistake("name A\ntries system-2"), (2, missing));
    }

    #[test]
    fn eight_names_fit_and_nine_do_not() {
        assert_eq!(read(&"name x\n".repeat(8)).unwrap().entries().len(), 8);
        let full = "there is room for eight names only";
        assert_eq!(mistake(&"name x\n".repeat(9)), (9, full));
    }
}

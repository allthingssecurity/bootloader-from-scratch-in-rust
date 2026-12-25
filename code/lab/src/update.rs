//! Puts a new system on the signed disk, beside the one that works.
//!
//! There is room for two. The one that is known to work stays, and the new
//! one takes the place of the other.

use crate::{Problem, archive, disk, linux, seal};
use flint::settings::{self, Entry};
use flint::tries::{self, PAGE_SIZE, Page};
use std::fs;
use std::path::{Path, PathBuf};

/// What a new system runs first. `NUMBER` becomes the system's number.
const START: &str = r#"#!/bin/sh
busybox mount -t devtmpfs dev /dev
busybox modprobe -a virtio_blk virtio-gpu

# Without the library's desk this system is of no use.
if ! /desk; then
    echo "System NUMBER does not work. Starting the computer again."
    busybox sleep 3
    busybox reboot -f
fi

# It works. If the notebook is about this system, say so.
read line < /dev/vda
case "$line" in "notebook: system-NUMBER "*)
    busybox printf '%-511s\n' "notebook: system-NUMBER is good" > /dev/vda
esac
exec /bin/sh
"#;

/// The program that the library needs.
const DESK: &str = r#"#!/bin/sh
for screen in /dev/console /dev/tty0; do
    echo "Good morning, Martha. This is system NUMBER." > $screen
done
"#;

/// The notebook of the pretend PC: a disk with one page.
pub fn notebook() -> PathBuf {
    disk::code().join("notebook.txt")
}

/// Write an empty notebook, unless there is one.
pub fn make_notebook(place: &Path) -> Result<(), Problem> {
    if place.is_file() {
        return Ok(());
    }
    new_notebook(place, "empty")
}

pub fn new_notebook(place: &Path, text: &str) -> Result<(), Problem> {
    fs::write(place, Page::new(format_args!("{text}")).0)
        .map_err(|error| format!("cannot write the notebook: {error}"))
}

/// The line in the notebook.
pub fn note(place: &Path) -> Result<String, Problem> {
    let bytes = fs::read(place)
        .map_err(|error| format!("cannot read the notebook: {error}"))?;
    let page = bytes.first_chunk::<PAGE_SIZE>().map(|bytes| Page(*bytes));
    let text = page.as_ref().and_then(Page::text);
    Ok(text.ok_or("this is not our notebook")?.to_string())
}

/// Install a new system. If it is `broken`, a file is missing in it.
pub fn install(
    signed: &Path,
    notebook: &Path,
    broken: bool,
) -> Result<u32, Problem> {
    let place = signed.join("flint.txt");
    let text = fs::read_to_string(&place)
        .map_err(|_| "Nothing is signed yet: cargo run -- sign")?;
    let old = settings::read(&text)
        .map_err(|mistake| format!("flint.txt, line {}", mistake.line))?;
    let systems: Vec<&Entry> = old
        .entries()
        .iter()
        .filter(|entry| !entry.linux.is_empty())
        .collect();
    let stays = which_stays(&systems, &note(notebook)?)?;
    let number = 1 + number_of(systems[0]).ok_or("flint.txt has odd names")?;

    // First the new system's files. Nothing that works is touched yet.
    let folder = format!("system-{number}");
    let (kernel, initrd) = linux::files().ok_or("Linux is missing")?;
    let mut initrd = fs::read(initrd).map_err(|error| error.to_string())?;
    let start = START.replace("NUMBER", &number.to_string());
    let desk = DESK.replace("NUMBER", &number.to_string());
    let mut files = vec![("start", start.as_str()), ("desk", desk.as_str())];
    if broken {
        files.pop();
    }
    archive::fill_up(&mut initrd);
    initrd.extend(archive::pack(&files));
    let new = signed.join(&folder);
    fs::create_dir_all(&new)
        .and_then(|()| fs::copy(kernel, new.join("vmlinuz")))
        .and_then(|_| fs::write(new.join("initrd"), initrd))
        .map_err(|error| format!("cannot write the new system: {error}"))?;

    // Then the settings, and a flint that accepts them.
    let entry = format!(
        "name Linux, system {number}\n\
         linux {folder}/vmlinuz\n\
         initrd {folder}/initrd\n\
         options console=ttyS0 quiet panic=3 rdinit=/start\n\
         tries {folder} 3\n\n"
    );
    fs::write(&place, new_settings(&text, &entry, stays.name))
        .map_err(|error| format!("cannot write flint.txt: {error}"))?;
    seal::seal(signed)?;

    // Last, the files of the system that had to make room.
    for system in systems.iter().filter(|system| system.name != stays.name) {
        if let Some(number) = number_of(system) {
            let _ = fs::remove_dir_all(signed.join(format!("system-{number}")));
        }
    }
    Ok(number)
}

/// The system that is known to work. The newest is the first in the list.
fn which_stays<'a>(
    systems: &[&'a Entry<'a>],
    note: &str,
) -> Result<&'a Entry<'a>, Problem> {
    let newest = *systems.first().ok_or("there is no Linux in flint.txt")?;
    if newest.tries == 0
        || note == format!("notebook: {} is good", newest.system)
    {
        return Ok(newest);
    }
    match systems.get(1) {
        Some(older) if tries::left(newest, note) == 0 => Ok(older),
        _ => Err(format!(
            "{} has not shown yet that it works.\n\
             Start it first: cargo run -- secure",
            newest.system
        )),
    }
}

/// The number in a name such as `system-2/vmlinuz`.
fn number_of(entry: &Entry) -> Option<u32> {
    entry
        .linux
        .strip_prefix("system-")?
        .split('/')
        .next()?
        .parse()
        .ok()
}

/// The new entry first, then the system that stays, then what is no Linux.
/// Nobody counts the tries of the system that stays any longer.
fn new_settings(text: &str, new: &str, stays: &str) -> String {
    let mut parts = text.split("\nname ");
    let mut result = format!("{}\n{new}", parts.next().unwrap_or(""));
    for part in parts {
        let is_linux = part.lines().any(|line| line.starts_with("linux "));
        if is_linux && part.lines().next() != Some(stays) {
            continue;
        }
        let mut lines: Vec<&str> = part.trim_end().lines().collect();
        lines.retain(|line| !line.starts_with("tries "));
        result += &format!("name {}\n\n", lines.join("\n"));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# Ours\nwait 5\n\n\
        name Two\nlinux system-2/vmlinuz\ntries system-2 3\n\n\
        name One\nlinux system-1/vmlinuz\nsha256 1\n\n\
        name Spark\nkernel spark\n";

    fn stays(note: &str) -> Result<String, Problem> {
        let settings = settings::read(TEXT).unwrap();
        let systems: Vec<&Entry> = settings.entries()[..2].iter().collect();
        which_stays(&systems, note).map(|entry| entry.name.to_string())
    }

    #[test]
    fn the_system_that_works_stays() {
        assert_eq!(stays("notebook: system-2 is good").as_deref(), Ok("Two"));
        let used_up = "notebook: system-2 tries left: 0";
        assert_eq!(stays(used_up).as_deref(), Ok("One"));
        assert!(stays("notebook: system-2 tries left: 1").is_err());
        assert!(stays("notebook: empty").is_err());
    }

    #[test]
    fn there_are_never_more_than_two() {
        let new = "name Three\nlinux system-3/vmlinuz\ntries system-3 3\n\n";
        let expected = "# Ours\nwait 5\n\n\
            name Three\nlinux system-3/vmlinuz\ntries system-3 3\n\n\
            name Two\nlinux system-2/vmlinuz\n\n\
            name Spark\nkernel spark\n\n";
        assert_eq!(new_settings(TEXT, new, "Two"), expected);
        let after_failure = new_settings(TEXT, new, "One");
        assert!(after_failure.contains("system-1/vmlinuz\nsha256 1"));
        assert!(!after_failure.contains("system-2"));
        assert!(settings::read(&after_failure).is_ok());
    }
}

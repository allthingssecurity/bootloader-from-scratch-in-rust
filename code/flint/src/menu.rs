//! The menu: a list of names, one of them marked.

use crate::keyboard::{Happened, Key};
use crate::screen::Colour;
use crate::uefi::SystemTable;

/// Let the person choose, and return the number of the choice, counted
/// from 0. If nobody touches a key in time, the marked line is chosen. At
/// the beginning that is the line `first`.
pub fn choose(
    firmware: &SystemTable,
    names: &[&str],
    first: usize,
    seconds: u32,
) -> usize {
    let clock = firmware.start_clock();
    let mut marked = first;
    let mut seconds_left = Some(seconds);
    loop {
        draw(firmware, names, marked, seconds_left);
        match firmware.wait_for_key_or(clock) {
            Happened::Tick => match seconds_left {
                Some(0 | 1) => break,
                Some(seconds) => seconds_left = Some(seconds - 1),
                None => {}
            },
            Happened::Key(key) => {
                // Somebody is here, so the menu stops counting.
                seconds_left = None;
                match key {
                    Key::Up => marked = marked.saturating_sub(1),
                    Key::Down => marked = (marked + 1).min(names.len() - 1),
                    Key::Enter => break,
                    Key::Other => {}
                }
            }
        }
    }
    firmware.stop_clock(clock);
    marked
}

fn draw(
    firmware: &SystemTable,
    names: &[&str],
    marked: usize,
    seconds_left: Option<u32>,
) {
    // Writing over the old text, from the top, avoids flicker.
    firmware.go_to_top();
    firmware.print("\n  What shall we start?\n\n");
    for (number, name) in names.iter().enumerate() {
        if number == marked {
            firmware.set_colour(Colour::Yellow);
            firmware.say(format_args!("   > {name}\n"));
            firmware.set_colour(Colour::Grey);
        } else {
            firmware.say(format_args!("     {name}\n"));
        }
    }
    // The spaces at the end cover what is left of a longer text.
    match seconds_left {
        Some(seconds) => firmware.say(format_args!(
            "\n  Starting the marked line in {seconds} s. \n"
        )),
        None => firmware.print("\n  Arrow keys move, Enter starts.       \n"),
    }
}

/// Leave time to read the screen: go on at a key, or by itself after a while.
pub fn pause(firmware: &SystemTable) {
    firmware.print("\nPress a key to start over.\n");
    let clock = firmware.start_clock();
    for _ in 0..30 {
        if let Happened::Key(_) = firmware.wait_for_key_or(clock) {
            break;
        }
    }
    firmware.stop_clock(clock);
}

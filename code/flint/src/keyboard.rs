//! Waiting for a key, but not for ever.

use crate::uefi::{Event, KeyPress, SystemTable};

pub enum Key {
    Up,
    Down,
    Enter,
    Other,
}

pub enum Happened {
    Key(Key),
    /// One second has passed.
    Tick,
}

impl SystemTable {
    /// Ask for a tick every second.
    pub fn start_clock(&self) -> Event {
        const TIMER: u32 = 0x8000_0000;
        const AGAIN_AND_AGAIN: u32 = 1;
        // The firmware counts in steps of 100 nanoseconds.
        const ONE_SECOND: u64 = 10_000_000;
        let mut clock = 0;
        (self.boot.create_event)(TIMER, 0, 0, 0, &mut clock);
        (self.boot.set_timer)(clock, AGAIN_AND_AGAIN, ONE_SECOND);
        clock
    }

    pub fn stop_clock(&self, clock: Event) {
        (self.boot.close_event)(clock);
    }

    /// Wait until somebody presses a key or a second has passed.
    pub fn wait_for_key_or(&self, clock: Event) -> Happened {
        let events = [self.input.wait_for_key, clock];
        let mut which = 0;
        let mut pressed = KeyPress::default();
        // SAFETY: the list holds as many events as we say, two.
        unsafe { (self.boot.wait_for_event)(2, events.as_ptr(), &mut which) };
        if which == 1 {
            return Happened::Tick;
        }
        (self.input.read_key)(self.input, &mut pressed);
        Happened::Key(match (pressed.special, pressed.letter) {
            (1, _) => Key::Up,
            (2, _) => Key::Down,
            (_, 13) => Key::Enter,
            _ => Key::Other,
        })
    }

    /// The firmware starts the computer again if a loader takes longer than
    /// five minutes. Our menu may wait for longer than that.
    pub fn stop_watchdog(&self) {
        (self.boot.set_watchdog)(0, 0, 0, 0);
    }
}

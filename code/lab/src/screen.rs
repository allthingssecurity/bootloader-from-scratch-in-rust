//! Turns what the PC sends to the terminal into the text that a person
//! would see there. The firmware moves about on the screen by sending the
//! letter ESC, a `[`, some numbers and a letter that says what to do.

const WIDTH: usize = 80;
const HEIGHT: usize = 25;

pub struct Screen {
    lines: Vec<[char; WIDTH]>,
    row: usize,
    column: usize,
    /// The part of an unfinished command, without its ESC.
    command: Option<String>,
}

impl Screen {
    pub fn new() -> Screen {
        let lines = vec![[' '; WIDTH]; HEIGHT];
        Screen {
            lines,
            row: 0,
            column: 0,
            command: None,
        }
    }

    /// The text on the screen, without spaces at the ends of lines and
    /// without empty lines at the top and the bottom.
    pub fn text(&self) -> String {
        let lines: Vec<String> = self
            .lines
            .iter()
            .map(|line| line.iter().collect::<String>().trim_end().to_string())
            .collect();
        lines.join("\n").trim_matches('\n').to_string()
    }

    pub fn receive(&mut self, letter: char) {
        if let Some(mut command) = self.command.take() {
            command.push(letter);
            // `[` and `]` begin a command; another letter ends it.
            if command.len() > 1 && letter.is_ascii_alphabetic() {
                self.obey(&command);
            } else if command.len() > 1 || "[(".contains(letter) {
                self.command = Some(command);
            }
            return;
        }
        match letter {
            '\x1b' => self.command = Some(String::new()),
            '\r' => self.column = 0,
            '\n' => self.next_line(),
            '\x08' => self.column = self.column.saturating_sub(1),
            letter if !letter.is_control() => {
                if self.column == WIDTH {
                    self.column = 0;
                    self.next_line();
                }
                self.lines[self.row][self.column] = letter;
                self.column += 1;
            }
            _ => {}
        }
    }

    fn next_line(&mut self) {
        self.row += 1;
        if self.row == HEIGHT {
            self.lines.remove(0);
            self.lines.push([' '; WIDTH]);
            self.row -= 1;
        }
    }

    /// Commands that change more than the colour of the letters.
    fn obey(&mut self, command: &str) {
        let numbers: Vec<usize> = command
            .trim_matches(|c: char| !c.is_ascii_digit())
            .split(';')
            .map(|number| number.parse().unwrap_or(0))
            .collect();
        match command.chars().last() {
            Some('H') => {
                let place = |n: usize| {
                    numbers.get(n).map_or(0, |&at| at.saturating_sub(1))
                };
                self.row = place(0).min(HEIGHT - 1);
                self.column = place(1).min(WIDTH - 1);
            }
            Some('J') if numbers[0] == 2 => {
                self.lines.fill([' '; WIDTH]);
            }
            Some('J') => {
                self.lines[self.row][self.column.min(WIDTH - 1)..].fill(' ');
                self.lines[self.row + 1..].fill([' '; WIDTH]);
            }
            Some('K') => {
                self.lines[self.row][self.column.min(WIDTH - 1)..].fill(' ');
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Screen;

    fn show(sent: &str) -> String {
        let mut screen = Screen::new();
        sent.chars().for_each(|letter| screen.receive(letter));
        screen.text()
    }

    #[test]
    fn plain_lines() {
        assert_eq!(show("one\r\ntwo\r\n"), "one\ntwo");
    }

    #[test]
    fn going_back_writes_over_the_old_text() {
        assert_eq!(show("menu\r\nold\x1b[2;1Hnew"), "menu\nnew");
    }

    #[test]
    fn colours_leave_no_trace_and_clearing_does() {
        assert_eq!(show("\x1b[1m\x1b[33;40myellow"), "yellow");
        assert_eq!(show("gone\x1b[2J\x1b[01;01Hhere"), "here");
    }

    #[test]
    fn long_lines_wrap_and_the_top_scrolls_away() {
        assert_eq!(show(&"x".repeat(81)), format!("{}\nx", "x".repeat(80)));
        let many: String = (1..=30).map(|n| format!("{n}\r\n")).collect();
        assert!(show(&many).starts_with("7\n"));
    }
}

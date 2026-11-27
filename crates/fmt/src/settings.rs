use serde::Deserialize;

use crate::room::Room;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub indent: usize,
    pub tabs: bool,
    pub width: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            indent: 4,
            tabs: false,
            width: 79,
        }
    }
}

impl Settings {
    pub fn pad(self, depth: usize) -> String {
        match self.tabs {
            true => "\t".repeat(depth),
            false => " ".repeat(depth * self.indent),
        }
    }

    pub fn fits(self, room: Room, text: &str) -> bool {
        self.pad(room.depth).len() + room.used + text.len() + room.reserved <= self.width
    }
}

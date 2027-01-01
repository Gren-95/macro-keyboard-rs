//! USB HID keyboard usage codes and modifier bits.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Modifiers(pub u8);

impl Modifiers {
    pub const NONE: Self = Self(0);
    #[cfg(test)]
    pub const LEFT_CTRL: Self = Self(1);

    /// Bit and name of every modifier, in the order they are shown.
    pub const ALL: [(u8, &str); 8] = [
        (0x01, "Ctrl"),
        (0x02, "Shift"),
        (0x04, "Alt"),
        (0x08, "Win"),
        (0x10, "Right Ctrl"),
        (0x20, "Right Shift"),
        (0x40, "Right Alt"),
        (0x80, "Right Win"),
    ];

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn contains(self, bit: u8) -> bool {
        self.0 & bit != 0
    }

    pub fn toggle(&mut self, bit: u8) {
        self.0 ^= bit;
    }

    pub fn names(self) -> Vec<&'static str> {
        Self::ALL
            .iter()
            .filter(|(bit, _)| self.contains(*bit))
            .map(|(_, name)| *name)
            .collect()
    }
}

/// A key on the on-screen keyboard: label, usage code, width in key units.
pub type KeyCap = (&'static str, u8, f32);

pub const MAIN_ROWS: [&[KeyCap]; 6] = [
    &[
        ("Esc", 0x29, 1.0),
        ("F1", 0x3A, 1.0),
        ("F2", 0x3B, 1.0),
        ("F3", 0x3C, 1.0),
        ("F4", 0x3D, 1.0),
        ("F5", 0x3E, 1.0),
        ("F6", 0x3F, 1.0),
        ("F7", 0x40, 1.0),
        ("F8", 0x41, 1.0),
        ("F9", 0x42, 1.0),
        ("F10", 0x43, 1.0),
        ("F11", 0x44, 1.0),
        ("F12", 0x45, 1.0),
    ],
    &[
        ("`", 0x35, 1.0),
        ("1", 0x1E, 1.0),
        ("2", 0x1F, 1.0),
        ("3", 0x20, 1.0),
        ("4", 0x21, 1.0),
        ("5", 0x22, 1.0),
        ("6", 0x23, 1.0),
        ("7", 0x24, 1.0),
        ("8", 0x25, 1.0),
        ("9", 0x26, 1.0),
        ("0", 0x27, 1.0),
        ("-", 0x2D, 1.0),
        ("=", 0x2E, 1.0),
        ("Backspace", 0x2A, 2.0),
    ],
    &[
        ("Tab", 0x2B, 1.5),
        ("Q", 0x14, 1.0),
        ("W", 0x1A, 1.0),
        ("E", 0x08, 1.0),
        ("R", 0x15, 1.0),
        ("T", 0x17, 1.0),
        ("Y", 0x1C, 1.0),
        ("U", 0x18, 1.0),
        ("I", 0x0C, 1.0),
        ("O", 0x12, 1.0),
        ("P", 0x13, 1.0),
        ("[", 0x2F, 1.0),
        ("]", 0x30, 1.0),
        ("\\", 0x31, 1.5),
    ],
    &[
        ("Caps", 0x39, 1.75),
        ("A", 0x04, 1.0),
        ("S", 0x16, 1.0),
        ("D", 0x07, 1.0),
        ("F", 0x09, 1.0),
        ("G", 0x0A, 1.0),
        ("H", 0x0B, 1.0),
        ("J", 0x0D, 1.0),
        ("K", 0x0E, 1.0),
        ("L", 0x0F, 1.0),
        (";", 0x33, 1.0),
        ("'", 0x34, 1.0),
        ("Enter", 0x28, 2.25),
    ],
    &[
        ("Z", 0x1D, 1.0),
        ("X", 0x1B, 1.0),
        ("C", 0x06, 1.0),
        ("V", 0x19, 1.0),
        ("B", 0x05, 1.0),
        ("N", 0x11, 1.0),
        ("M", 0x10, 1.0),
        (",", 0x36, 1.0),
        (".", 0x37, 1.0),
        ("/", 0x38, 1.0),
        ("Space", 0x2C, 3.0),
        ("Menu", 0x65, 1.5),
    ],
    &[
        ("PrtSc", 0x46, 1.25),
        ("ScrLk", 0x47, 1.25),
        ("Pause", 0x48, 1.25),
        ("Ins", 0x49, 1.0),
        ("Del", 0x4C, 1.0),
        ("Home", 0x4A, 1.25),
        ("End", 0x4D, 1.0),
        ("PgUp", 0x4B, 1.25),
        ("PgDn", 0x4E, 1.25),
        ("Left", 0x50, 1.0),
        ("Down", 0x51, 1.25),
        ("Up", 0x52, 1.0),
        ("Right", 0x4F, 1.25),
    ],
];

pub const NUMPAD_ROWS: [&[KeyCap]; 2] = [
    &[
        ("NumLk", 0x53, 1.5),
        ("Num 1", 0x59, 1.5),
        ("Num 2", 0x5A, 1.5),
        ("Num 3", 0x5B, 1.5),
        ("Num 4", 0x5C, 1.5),
        ("Num 5", 0x5D, 1.5),
        ("Num 6", 0x5E, 1.5),
        ("Num 7", 0x5F, 1.5),
    ],
    &[
        ("Num 8", 0x60, 1.5),
        ("Num 9", 0x61, 1.5),
        ("Num 0", 0x62, 1.5),
        ("Num .", 0x63, 1.5),
        ("Num /", 0x54, 1.5),
        ("Num *", 0x55, 1.5),
        ("Num -", 0x56, 1.5),
        ("Num +", 0x57, 1.5),
    ],
];

pub fn key_name(code: u8) -> &'static str {
    MAIN_ROWS
        .iter()
        .chain(NUMPAD_ROWS.iter())
        .flat_map(|row| row.iter())
        .find(|(_, candidate, _)| *candidate == code)
        .map_or("Unknown key", |(label, _, _)| label)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Every code the vendor app's keyboard page can send.
    fn vendor_codes() -> BTreeSet<u8> {
        (4..=49)
            .chain(51..=87)
            .chain(89..=99)
            .chain([101])
            .collect()
    }

    #[test]
    fn should_offer_exactly_the_vendor_keys_once_each() {
        let codes: Vec<u8> = MAIN_ROWS
            .iter()
            .chain(NUMPAD_ROWS.iter())
            .flat_map(|row| row.iter().map(|cap| cap.1))
            .collect();
        let unique: BTreeSet<u8> = codes.iter().copied().collect();
        assert_eq!(codes.len(), unique.len());
        assert_eq!(unique, vendor_codes());
    }

    #[test]
    fn should_name_modifiers_in_display_order() {
        assert_eq!(Modifiers(0x86).names(), ["Shift", "Alt", "Right Win"]);
    }
}

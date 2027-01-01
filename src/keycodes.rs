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

    /// Name of a single modifier bit.
    pub fn name(bit: u8) -> &'static str {
        Self::ALL
            .iter()
            .find(|(candidate, _)| *candidate == bit)
            .map_or("Unknown modifier", |(_, name)| name)
    }

    pub fn names(self) -> Vec<&'static str> {
        Self::ALL
            .iter()
            .filter(|(bit, _)| self.contains(*bit))
            .map(|(_, name)| *name)
            .collect()
    }
}

const KEY_NAMES: [(u8, &str); 95] = [
    (0x29, "Esc"),
    (0x3A, "F1"),
    (0x3B, "F2"),
    (0x3C, "F3"),
    (0x3D, "F4"),
    (0x3E, "F5"),
    (0x3F, "F6"),
    (0x40, "F7"),
    (0x41, "F8"),
    (0x42, "F9"),
    (0x43, "F10"),
    (0x44, "F11"),
    (0x45, "F12"),
    (0x35, "`"),
    (0x1E, "1"),
    (0x1F, "2"),
    (0x20, "3"),
    (0x21, "4"),
    (0x22, "5"),
    (0x23, "6"),
    (0x24, "7"),
    (0x25, "8"),
    (0x26, "9"),
    (0x27, "0"),
    (0x2D, "-"),
    (0x2E, "="),
    (0x2A, "Backspace"),
    (0x2B, "Tab"),
    (0x14, "Q"),
    (0x1A, "W"),
    (0x08, "E"),
    (0x15, "R"),
    (0x17, "T"),
    (0x1C, "Y"),
    (0x18, "U"),
    (0x0C, "I"),
    (0x12, "O"),
    (0x13, "P"),
    (0x2F, "["),
    (0x30, "]"),
    (0x31, "\\"),
    (0x39, "Caps"),
    (0x04, "A"),
    (0x16, "S"),
    (0x07, "D"),
    (0x09, "F"),
    (0x0A, "G"),
    (0x0B, "H"),
    (0x0D, "J"),
    (0x0E, "K"),
    (0x0F, "L"),
    (0x33, ";"),
    (0x34, "'"),
    (0x28, "Enter"),
    (0x1D, "Z"),
    (0x1B, "X"),
    (0x06, "C"),
    (0x19, "V"),
    (0x05, "B"),
    (0x11, "N"),
    (0x10, "M"),
    (0x36, ","),
    (0x37, "."),
    (0x38, "/"),
    (0x2C, "Space"),
    (0x65, "Menu"),
    (0x46, "PrtSc"),
    (0x47, "ScrLk"),
    (0x48, "Pause"),
    (0x49, "Ins"),
    (0x4C, "Del"),
    (0x4A, "Home"),
    (0x4D, "End"),
    (0x4B, "PgUp"),
    (0x4E, "PgDn"),
    (0x50, "Left"),
    (0x51, "Down"),
    (0x52, "Up"),
    (0x4F, "Right"),
    (0x53, "NumLk"),
    (0x59, "Num 1"),
    (0x5A, "Num 2"),
    (0x5B, "Num 3"),
    (0x5C, "Num 4"),
    (0x5D, "Num 5"),
    (0x5E, "Num 6"),
    (0x5F, "Num 7"),
    (0x60, "Num 8"),
    (0x61, "Num 9"),
    (0x62, "Num 0"),
    (0x63, "Num ."),
    (0x54, "Num /"),
    (0x55, "Num *"),
    (0x56, "Num -"),
    (0x57, "Num +"),
];

pub fn key_name(code: u8) -> &'static str {
    KEY_NAMES
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map_or("Unknown key", |(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_name_modifiers_in_display_order() {
        assert_eq!(Modifiers(0x86).names(), ["Shift", "Alt", "Right Win"]);
    }

    #[test]
    fn should_name_keys_by_usage_code() {
        assert_eq!(key_name(0x04), "A");
        assert_eq!(key_name(0x62), "Num 0");
        assert_eq!(key_name(0xFF), "Unknown key");
    }
}

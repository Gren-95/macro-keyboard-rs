//! The on-screen keyboard: where each key sits and how it is drawn.

use eframe::egui::{Rect, Sense, Ui, pos2, vec2};

use super::keycap::{Keycap, Tone};
use crate::keycodes::{self, Modifiers};

const BOARD_UNITS: f32 = 15.0;
const MIN_UNIT: f32 = 29.0;
const MAX_UNIT: f32 = 50.0;
pub const MAX_WIDTH: f32 = BOARD_UNITS * MAX_UNIT;
const KEY_GAP: f32 = 3.0;
const FUNCTION_ROW_GAP: f32 = 0.25;
const LOWER_BLOCK_GAP: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Key(u8),
    Modifier(u8),
    Gap,
}

use Cap::{Gap, Key, Modifier};

/// Caps of a row with their widths in key units.
type Row = &'static [(Cap, f32)];

const FUNCTION_ROW: Row = &[
    (Key(0x29), 1.0),
    (Gap, 1.0),
    (Key(0x3A), 1.0),
    (Key(0x3B), 1.0),
    (Key(0x3C), 1.0),
    (Key(0x3D), 1.0),
    (Gap, 0.5),
    (Key(0x3E), 1.0),
    (Key(0x3F), 1.0),
    (Key(0x40), 1.0),
    (Key(0x41), 1.0),
    (Gap, 0.5),
    (Key(0x42), 1.0),
    (Key(0x43), 1.0),
    (Key(0x44), 1.0),
    (Key(0x45), 1.0),
];

const MAIN_BLOCK: [Row; 5] = [
    &[
        (Key(0x35), 1.0),
        (Key(0x1E), 1.0),
        (Key(0x1F), 1.0),
        (Key(0x20), 1.0),
        (Key(0x21), 1.0),
        (Key(0x22), 1.0),
        (Key(0x23), 1.0),
        (Key(0x24), 1.0),
        (Key(0x25), 1.0),
        (Key(0x26), 1.0),
        (Key(0x27), 1.0),
        (Key(0x2D), 1.0),
        (Key(0x2E), 1.0),
        (Key(0x2A), 2.0),
    ],
    &[
        (Key(0x2B), 1.5),
        (Key(0x14), 1.0),
        (Key(0x1A), 1.0),
        (Key(0x08), 1.0),
        (Key(0x15), 1.0),
        (Key(0x17), 1.0),
        (Key(0x1C), 1.0),
        (Key(0x18), 1.0),
        (Key(0x0C), 1.0),
        (Key(0x12), 1.0),
        (Key(0x13), 1.0),
        (Key(0x2F), 1.0),
        (Key(0x30), 1.0),
        (Key(0x31), 1.5),
    ],
    &[
        (Key(0x39), 1.75),
        (Key(0x04), 1.0),
        (Key(0x16), 1.0),
        (Key(0x07), 1.0),
        (Key(0x09), 1.0),
        (Key(0x0A), 1.0),
        (Key(0x0B), 1.0),
        (Key(0x0D), 1.0),
        (Key(0x0E), 1.0),
        (Key(0x0F), 1.0),
        (Key(0x33), 1.0),
        (Key(0x34), 1.0),
        (Key(0x28), 2.25),
    ],
    &[
        (Modifier(0x02), 2.25),
        (Key(0x1D), 1.0),
        (Key(0x1B), 1.0),
        (Key(0x06), 1.0),
        (Key(0x19), 1.0),
        (Key(0x05), 1.0),
        (Key(0x11), 1.0),
        (Key(0x10), 1.0),
        (Key(0x36), 1.0),
        (Key(0x37), 1.0),
        (Key(0x38), 1.0),
        (Modifier(0x20), 2.75),
    ],
    &[
        (Modifier(0x01), 1.25),
        (Modifier(0x08), 1.25),
        (Modifier(0x04), 1.25),
        (Key(0x2C), 6.25),
        (Modifier(0x40), 1.25),
        (Modifier(0x80), 1.25),
        (Key(0x65), 1.25),
        (Modifier(0x10), 1.25),
    ],
];

/// Navigation keys, arrows and the number pad, side by side.
const LOWER_BLOCK: [Row; 4] = [
    &[
        (Key(0x46), 1.25),
        (Key(0x47), 1.25),
        (Key(0x48), 1.25),
        (Gap, 7.25),
        (Key(0x53), 1.0),
        (Key(0x54), 1.0),
        (Key(0x55), 1.0),
        (Key(0x56), 1.0),
    ],
    &[
        (Key(0x49), 1.25),
        (Key(0x4A), 1.25),
        (Key(0x4B), 1.25),
        (Gap, 7.25),
        (Key(0x5F), 1.0),
        (Key(0x60), 1.0),
        (Key(0x61), 1.0),
        (Key(0x57), 1.0),
    ],
    &[
        (Key(0x4C), 1.25),
        (Key(0x4D), 1.25),
        (Key(0x4E), 1.25),
        (Gap, 3.125),
        (Key(0x52), 1.0),
        (Gap, 3.125),
        (Key(0x5C), 1.0),
        (Key(0x5D), 1.0),
        (Key(0x5E), 1.0),
        (Key(0x63), 1.0),
    ],
    &[
        (Gap, 5.875),
        (Key(0x50), 1.0),
        (Key(0x51), 1.0),
        (Key(0x4F), 1.0),
        (Gap, 2.125),
        (Key(0x59), 1.0),
        (Key(0x5A), 1.0),
        (Key(0x5B), 1.0),
        (Key(0x62), 1.0),
    ],
];

/// Every row with its distance from the top in key units.
fn rows() -> impl Iterator<Item = (f32, Row)> {
    let main_top = 1.0 + FUNCTION_ROW_GAP;
    let lower_top = main_top + MAIN_BLOCK.len() as f32 + LOWER_BLOCK_GAP;
    let main = (0u8..)
        .zip(MAIN_BLOCK)
        .map(move |(index, row)| (main_top + f32::from(index), row));
    let lower = (0u8..)
        .zip(LOWER_BLOCK)
        .map(move |(index, row)| (lower_top + f32::from(index), row));
    std::iter::once((0.0, FUNCTION_ROW))
        .chain(main)
        .chain(lower)
}

/// Draws the keyboard with `held` modifiers lit and returns the clicked cap.
pub fn show(ui: &mut Ui, held: Modifiers) -> Option<Cap> {
    let height_units = rows().map(|(top, _)| top + 1.0).fold(0.0, f32::max);
    let visible_height = ui.clip_rect().bottom() - ui.cursor().top();
    let unit = vec2(
        (ui.available_width() / BOARD_UNITS).clamp(MIN_UNIT, MAX_UNIT),
        (visible_height / height_units).clamp(MIN_UNIT, MAX_UNIT),
    );
    let size = vec2(BOARD_UNITS, height_units) * unit;
    let (board, _) = ui.allocate_exact_size(size, Sense::hover());

    let mut clicked = None;
    for (top, row) in rows() {
        let mut left = 0.0;
        for (cap, width) in row {
            let corner = board.min + vec2(left, top) * unit;
            let size = vec2(*width, 1.0) * unit - vec2(KEY_GAP, KEY_GAP);
            left += width;
            let rect = Rect::from_min_size(pos2(corner.x, corner.y), size);
            if show_cap(ui, rect, *cap, held, unit.min_elem()) {
                clicked = Some(*cap);
            }
        }
    }
    clicked
}

fn show_cap(ui: &mut Ui, rect: Rect, cap: Cap, held: Modifiers, unit: f32) -> bool {
    let (name, is_held) = match cap {
        Gap => return false,
        Key(code) => (keycodes::key_name(code), false),
        Modifier(bit) => (Modifiers::name(bit), held.contains(bit)),
    };
    let legend = legend(name);
    let font_size = unit * legend_scale(legend);
    Keycap::new(name, tone(cap))
        .legend(legend)
        .font_size(font_size)
        .selected(is_held)
        .put(ui, rect)
        .clicked()
}

/// Legend size in key units: single characters large, words small.
fn legend_scale(legend: &str) -> f32 {
    let is_function_key = legend.len() > 1 && legend.starts_with('F');
    match legend.chars().count() {
        _ if is_function_key => 0.36,
        1 => 0.42,
        _ => 0.31,
    }
}

fn legend(name: &str) -> &str {
    match name {
        "NumLk" => "Num",
        "Left" => "←",
        "Right" => "→",
        "Up" => "↑",
        "Down" => "↓",
        other => {
            let short = other.strip_prefix("Num ").unwrap_or(other);
            short.strip_prefix("Right ").unwrap_or(short)
        }
    }
}

/// Typing keys are light and the rest slate, with F5 to F8 set apart.
fn tone(cap: Cap) -> Tone {
    match cap {
        Key(0x04..=0x27 | 0x2C..=0x38 | 0x3A..=0x3D | 0x42..=0x45 | 0x59..=0x63) => Tone::Light,
        _ => Tone::Slate,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn caps() -> Vec<Cap> {
        rows()
            .flat_map(|(_, row)| row.iter().map(|(cap, _)| *cap))
            .collect()
    }

    #[test]
    fn should_offer_exactly_the_vendor_keys_once_each() {
        let codes: Vec<u8> = caps()
            .into_iter()
            .filter_map(|cap| {
                if let Key(code) = cap {
                    Some(code)
                } else {
                    None
                }
            })
            .collect();
        let unique: BTreeSet<u8> = codes.iter().copied().collect();
        let vendor: BTreeSet<u8> = (4..=49)
            .chain(51..=87)
            .chain(89..=99)
            .chain([101])
            .collect();
        assert_eq!(codes.len(), unique.len());
        assert_eq!(unique, vendor);
    }

    #[test]
    fn should_offer_every_modifier_once() {
        let modifiers: Vec<Cap> = caps()
            .into_iter()
            .filter(|cap| matches!(cap, Modifier(_)))
            .collect();
        assert_eq!(modifiers.len(), Modifiers::ALL.len());
        for (bit, _) in Modifiers::ALL {
            assert!(modifiers.contains(&Modifier(bit)));
        }
    }

    #[test]
    fn should_fill_the_board_width_on_every_row() {
        for (_, row) in rows() {
            let width: f32 = row.iter().map(|(_, units)| units).sum();
            assert_eq!(width, BOARD_UNITS);
        }
    }
}

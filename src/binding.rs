//! What a control on the keypad can be bound to.

use serde::{Deserialize, Serialize};

use crate::keycodes::{self, Modifiers};

pub const MAX_STEPS: usize = 5;
pub const LAYER_COUNT: usize = 3;
pub const MAX_KEYS: u8 = 12;
pub const MAX_KNOBS: u8 = 3;

const FIRST_KNOB_ID: u8 = MAX_KEYS + 1;
const ACTIONS_PER_KNOB: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnobAction {
    Left,
    Press,
    Right,
}

impl KnobAction {
    pub const ALL: [Self; 3] = [Self::Left, Self::Press, Self::Right];
}

/// A physical key or knob action. Indexes count from zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Key(u8),
    Knob(u8, KnobAction),
}

impl Control {
    /// The number the firmware knows this control by.
    pub fn id(self) -> u8 {
        match self {
            Self::Key(index) => index + 1,
            Self::Knob(index, action) => FIRST_KNOB_ID + index * ACTIONS_PER_KNOB + action as u8,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Key(index) => format!("Key {}", index + 1),
            Self::Knob(index, KnobAction::Left) => format!("Knob {} left", index + 1),
            Self::Knob(index, KnobAction::Press) => format!("Knob {} press", index + 1),
            Self::Knob(index, KnobAction::Right) => format!("Knob {} right", index + 1),
        }
    }
}

/// One key press with its modifiers. `key` is zero for modifiers alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub modifiers: Modifiers,
    pub key: u8,
}

impl Step {
    pub fn label(self) -> String {
        let mut parts = self.modifiers.names();
        if self.key != 0 {
            parts.push(keycodes::key_name(self.key));
        }
        parts.join("+")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaKey {
    PlayPause,
    Previous,
    Next,
    Mute,
    VolumeUp,
    VolumeDown,
}

impl MediaKey {
    pub const ALL: [Self; 6] = [
        Self::PlayPause,
        Self::Previous,
        Self::Next,
        Self::Mute,
        Self::VolumeUp,
        Self::VolumeDown,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play / pause",
            Self::Previous => "Previous",
            Self::Next => "Next",
            Self::Mute => "Mute",
            Self::VolumeUp => "Volume up",
            Self::VolumeDown => "Volume down",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollModifier {
    None,
    Ctrl,
    Shift,
    Alt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseAction {
    LeftClick,
    MiddleClick,
    RightClick,
    ScrollUp(ScrollModifier),
    ScrollDown(ScrollModifier),
}

impl MouseAction {
    pub const CLICKS: [Self; 3] = [Self::LeftClick, Self::MiddleClick, Self::RightClick];
    pub const SCROLLS: [Self; 8] = [
        Self::ScrollUp(ScrollModifier::None),
        Self::ScrollDown(ScrollModifier::None),
        Self::ScrollUp(ScrollModifier::Ctrl),
        Self::ScrollDown(ScrollModifier::Ctrl),
        Self::ScrollUp(ScrollModifier::Shift),
        Self::ScrollDown(ScrollModifier::Shift),
        Self::ScrollUp(ScrollModifier::Alt),
        Self::ScrollDown(ScrollModifier::Alt),
    ];

    pub fn label(self) -> String {
        let (direction, modifier) = match self {
            Self::LeftClick => return "Left click".into(),
            Self::MiddleClick => return "Middle click".into(),
            Self::RightClick => return "Right click".into(),
            Self::ScrollUp(modifier) => ("up", modifier),
            Self::ScrollDown(modifier) => ("down", modifier),
        };
        match modifier {
            ScrollModifier::None => format!("Scroll {direction}"),
            other => format!("{other:?}+scroll {direction}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    Keys(Vec<Step>),
    Media(MediaKey),
    Mouse(MouseAction),
}

impl Binding {
    pub fn label(&self) -> String {
        match self {
            Self::Keys(steps) => {
                let labels: Vec<String> = steps.iter().map(|step| step.label()).collect();
                labels.join(", ")
            }
            Self::Media(media) => media.label().into(),
            Self::Mouse(action) => action.label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_number_controls_like_the_vendor_app() {
        assert_eq!(Control::Key(0).id(), 1);
        assert_eq!(Control::Key(11).id(), 12);
        assert_eq!(Control::Knob(0, KnobAction::Left).id(), 13);
        assert_eq!(Control::Knob(0, KnobAction::Press).id(), 14);
        assert_eq!(Control::Knob(1, KnobAction::Right).id(), 18);
    }

    #[test]
    fn should_describe_a_macro_in_order() {
        let ctrl = Modifiers::LEFT_CTRL;
        let binding = Binding::Keys(vec![
            Step {
                modifiers: ctrl,
                key: 0x06,
            },
            Step {
                modifiers: Modifiers::NONE,
                key: 0x28,
            },
        ]);
        assert_eq!(binding.label(), "Ctrl+C, Enter");
    }
}

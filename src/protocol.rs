//! Turns bindings into the messages the keypad firmware expects.
//!
//! Written from the behaviour of the vendor's Windows app. Every message is the
//! payload of one HID output report. The report ID differs between firmware
//! generations and also decides how some fields are encoded.

use std::fmt;

use crate::binding::{
    Binding, LAYER_COUNT, MAX_STEPS, MediaKey, MouseAction, ScrollModifier, Step,
};

pub const MESSAGE_LEN: usize = 8;
pub type Message = [u8; MESSAGE_LEN];

const KIND_KEYS: u8 = 1;
const KIND_MEDIA: u8 = 2;
const KIND_MOUSE: u8 = 3;
const KIND_LED: u8 = 8;

const LED_CONTROL_ID: u8 = 0xB0;
const SELECT_LAYER: u8 = 0xA1;
const SAVE_BINDING: Message = [0xAA, 0xAA, 0, 0, 0, 0, 0, 0];
const SAVE_LED: Message = [0xAA, 0xA1, 0, 0, 0, 0, 0, 0];

pub const LED_MODE_COUNT: u8 = 3;

/// Firmware generation, told apart by the output report ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// Report ID 0: a single layer.
    Unnumbered,
    /// Report ID 2.
    Report2,
    /// Report ID 3.
    Report3,
}

impl Dialect {
    /// In the order the vendor app looks for them.
    pub const ALL: [Self; 3] = [Self::Report3, Self::Unnumbered, Self::Report2];

    pub fn report_id(self) -> u8 {
        match self {
            Self::Unnumbered => 0,
            Self::Report2 => 2,
            Self::Report3 => 3,
        }
    }

    pub fn layer_count(self) -> usize {
        match self {
            Self::Unnumbered => 1,
            Self::Report2 | Self::Report3 => LAYER_COUNT,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum EncodeError {
    NoSuchLayer,
    EmptyMacro,
    TooManySteps,
    ModifierOnlyStep,
    NoSuchLedMode,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchLayer => write!(f, "This keypad does not have that layer."),
            Self::EmptyMacro => write!(f, "The macro has no keys."),
            Self::TooManySteps => write!(f, "A macro can have at most {MAX_STEPS} steps."),
            Self::ModifierOnlyStep => write!(f, "Modifiers alone only work as a single step."),
            Self::NoSuchLedMode => write!(f, "This keypad does not have that LED mode."),
        }
    }
}

/// Messages that store `binding` on `control`. Layers count from zero.
pub fn encode_binding(
    dialect: Dialect,
    layer: usize,
    control: u8,
    binding: &Binding,
) -> Result<Vec<Message>, EncodeError> {
    let mut messages = layer_prefix(dialect, layer)?;
    match binding {
        Binding::Keys(steps) => {
            messages.extend(key_messages(
                control,
                kind_byte(dialect, layer, KIND_KEYS),
                steps,
            )?);
        }
        Binding::Media(media) => {
            let [low, high] = media_code(dialect, *media);
            let kind = kind_byte(dialect, layer, KIND_MEDIA);
            messages.push([control, kind, low, high, 0, 0, 0, 0]);
        }
        Binding::Mouse(action) => {
            let (buttons, wheel, modifier) = mouse_fields(*action);
            let kind = kind_byte(dialect, layer, KIND_MOUSE);
            messages.push([control, kind, buttons, 0, 0, wheel, modifier, 0]);
        }
    }
    messages.push(SAVE_BINDING);
    Ok(messages)
}

pub fn encode_led(dialect: Dialect, layer: usize, mode: u8) -> Result<Vec<Message>, EncodeError> {
    if mode >= LED_MODE_COUNT {
        return Err(EncodeError::NoSuchLedMode);
    }
    let mut messages = layer_prefix(dialect, layer)?;
    let kind = kind_byte(dialect, layer, KIND_LED);
    messages.push([LED_CONTROL_ID, kind, mode, 0, 0, 0, 0, 0]);
    messages.push(SAVE_LED);
    Ok(messages)
}

fn layer_prefix(dialect: Dialect, layer: usize) -> Result<Vec<Message>, EncodeError> {
    if layer >= dialect.layer_count() {
        return Err(EncodeError::NoSuchLayer);
    }
    Ok(match dialect {
        Dialect::Unnumbered => Vec::new(),
        Dialect::Report2 | Dialect::Report3 => {
            vec![[SELECT_LAYER, layer as u8 + 1, 0, 0, 0, 0, 0, 0]]
        }
    })
}

fn kind_byte(dialect: Dialect, layer: usize, kind: u8) -> u8 {
    match dialect {
        Dialect::Unnumbered => kind,
        Dialect::Report2 | Dialect::Report3 => ((layer as u8 + 1) << 4) | kind,
    }
}

/// The first message announces the macro and carries the first step's modifiers;
/// one message per key follows.
fn key_messages(control: u8, kind: u8, steps: &[Step]) -> Result<Vec<Message>, EncodeError> {
    let first = steps.first().ok_or(EncodeError::EmptyMacro)?;
    if steps.len() > MAX_STEPS {
        return Err(EncodeError::TooManySteps);
    }

    let is_modifier_only = steps.len() == 1 && first.key == 0 && !first.modifiers.is_empty();
    if !is_modifier_only && steps.iter().any(|step| step.key == 0) {
        return Err(EncodeError::ModifierOnlyStep);
    }

    let count = if is_modifier_only {
        0
    } else {
        steps.len() as u8
    };
    let mut messages = vec![[control, kind, count, 0, first.modifiers.0, 0, 0, 0]];
    for (position, step) in (1..=count).zip(steps) {
        messages.push([
            control,
            kind,
            count,
            position,
            step.modifiers.0,
            step.key,
            0,
            0,
        ]);
    }
    Ok(messages)
}

fn media_code(dialect: Dialect, media: MediaKey) -> [u8; 2] {
    use MediaKey::*;
    match dialect {
        Dialect::Unnumbered => match media {
            PlayPause => [0x40, 0],
            Previous => [0x80, 0],
            Next => [0, 0x01],
            Mute => [0x04, 0],
            VolumeUp => [0x02, 0],
            VolumeDown => [0x01, 0],
        },
        Dialect::Report2 => match media {
            PlayPause => [0, 0x04],
            Previous => [0, 0x0B],
            Next => [0, 0x0A],
            Mute => [0, 0x01],
            VolumeUp => [0x40, 0],
            VolumeDown => [0x80, 0],
        },
        Dialect::Report3 => match media {
            PlayPause => [0xCD, 0],
            Previous => [0xB6, 0],
            Next => [0xB5, 0],
            Mute => [0xE2, 0],
            VolumeUp => [0xE9, 0],
            VolumeDown => [0xEA, 0],
        },
    }
}

/// Buttons, wheel movement and modifier of a mouse message.
fn mouse_fields(action: MouseAction) -> (u8, u8, u8) {
    const WHEEL_UP: u8 = 1;
    const WHEEL_DOWN: u8 = 0xFF;
    match action {
        MouseAction::LeftClick => (1, 0, 0),
        MouseAction::RightClick => (2, 0, 0),
        MouseAction::MiddleClick => (4, 0, 0),
        MouseAction::ScrollUp(modifier) => (0, WHEEL_UP, scroll_modifier(modifier)),
        MouseAction::ScrollDown(modifier) => (0, WHEEL_DOWN, scroll_modifier(modifier)),
    }
}

fn scroll_modifier(modifier: ScrollModifier) -> u8 {
    match modifier {
        ScrollModifier::None => 0,
        ScrollModifier::Ctrl => 1,
        ScrollModifier::Shift => 2,
        ScrollModifier::Alt => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keycodes::Modifiers;

    fn step(modifiers: u8, key: u8) -> Step {
        Step {
            modifiers: Modifiers(modifiers),
            key,
        }
    }

    #[test]
    fn should_encode_a_key_combo() {
        let messages =
            encode_binding(Dialect::Report3, 0, 1, &Binding::Keys(vec![step(1, 0x06)])).unwrap();
        assert_eq!(
            messages,
            [
                [0xA1, 1, 0, 0, 0, 0, 0, 0],
                [1, 0x11, 1, 0, 1, 0, 0, 0],
                [1, 0x11, 1, 1, 1, 0x06, 0, 0],
                SAVE_BINDING,
            ]
        );
    }

    #[test]
    fn should_encode_steps_in_order_on_the_chosen_layer() {
        let steps = vec![step(2, 4), step(0, 5), step(4, 6), step(0, 7), step(0, 8)];
        let messages = encode_binding(Dialect::Report2, 2, 18, &Binding::Keys(steps)).unwrap();
        assert_eq!(messages[0], [0xA1, 3, 0, 0, 0, 0, 0, 0]);
        assert_eq!(messages[1], [18, 0x31, 5, 0, 2, 0, 0, 0]);
        assert_eq!(messages[4], [18, 0x31, 5, 3, 4, 6, 0, 0]);
        assert_eq!(messages[6], [18, 0x31, 5, 5, 0, 8, 0, 0]);
        assert_eq!(messages.len(), 8);
    }

    #[test]
    fn should_omit_the_layer_on_unnumbered_firmware() {
        let messages =
            encode_binding(Dialect::Unnumbered, 0, 3, &Binding::Keys(vec![step(0, 4)])).unwrap();
        assert_eq!(
            messages,
            [
                [3, 1, 1, 0, 0, 0, 0, 0],
                [3, 1, 1, 1, 0, 4, 0, 0],
                SAVE_BINDING
            ]
        );
    }

    #[test]
    fn should_encode_modifiers_alone_with_a_zero_count() {
        let messages =
            encode_binding(Dialect::Report3, 0, 1, &Binding::Keys(vec![step(8, 0)])).unwrap();
        assert_eq!(messages[1..], [[1, 0x11, 0, 0, 8, 0, 0, 0], SAVE_BINDING]);
    }

    #[test]
    fn should_encode_media_keys_per_dialect() {
        let media_bytes = |dialect, media| {
            let messages = encode_binding(dialect, 0, 2, &Binding::Media(media)).unwrap();
            let message = messages[messages.len() - 2];
            (message[1], message[2], message[3])
        };
        assert_eq!(
            media_bytes(Dialect::Report3, MediaKey::VolumeUp),
            (0x12, 0xE9, 0)
        );
        assert_eq!(
            media_bytes(Dialect::Report2, MediaKey::Next),
            (0x12, 0, 0x0A)
        );
        assert_eq!(
            media_bytes(Dialect::Unnumbered, MediaKey::Next),
            (0x02, 0, 0x01)
        );
    }

    #[test]
    fn should_encode_mouse_actions() {
        let mouse_message =
            |action| encode_binding(Dialect::Report3, 1, 5, &Binding::Mouse(action)).unwrap()[1];
        assert_eq!(
            mouse_message(MouseAction::RightClick),
            [5, 0x23, 2, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            mouse_message(MouseAction::ScrollDown(ScrollModifier::Alt)),
            [5, 0x23, 0, 0, 0, 0xFF, 4, 0]
        );
    }

    #[test]
    fn should_encode_led_mode() {
        assert_eq!(
            encode_led(Dialect::Report3, 0, 2).unwrap(),
            [
                [0xA1, 1, 0, 0, 0, 0, 0, 0],
                [0xB0, 0x18, 2, 0, 0, 0, 0, 0],
                SAVE_LED
            ]
        );
        assert_eq!(
            encode_led(Dialect::Report3, 0, 3),
            Err(EncodeError::NoSuchLedMode)
        );
    }

    #[test]
    fn should_reject_what_the_firmware_cannot_store() {
        let encode =
            |layer, steps| encode_binding(Dialect::Report3, layer, 1, &Binding::Keys(steps));
        assert_eq!(encode(0, vec![]), Err(EncodeError::EmptyMacro));
        assert_eq!(
            encode(0, vec![step(0, 4); 6]),
            Err(EncodeError::TooManySteps)
        );
        assert_eq!(
            encode(0, vec![step(0, 0)]),
            Err(EncodeError::ModifierOnlyStep)
        );
        assert_eq!(
            encode(0, vec![step(0, 4), step(1, 0)]),
            Err(EncodeError::ModifierOnlyStep)
        );
        assert_eq!(encode(3, vec![step(0, 4)]), Err(EncodeError::NoSuchLayer));
        assert_eq!(
            encode_binding(Dialect::Unnumbered, 1, 1, &Binding::Media(MediaKey::Mute)),
            Err(EncodeError::NoSuchLayer)
        );
    }
}

//! Editor for what the selected control does.

use eframe::egui::{Button, Ui, Vec2};

use crate::{
    binding::{Binding, MAX_STEPS, MediaKey, MouseAction, Step},
    keycodes::{KeyCap, MAIN_ROWS, Modifiers, NUMPAD_ROWS},
};

/// Width of the widest keyboard row, in key units.
const ROW_UNITS: f32 = 15.0;
const MIN_KEY_UNIT: f32 = 24.0;
const MAX_KEY_UNIT: f32 = 44.0;
const KEY_HEIGHT: f32 = 32.0;
const KEY_GAP: f32 = 4.0;
const CHOICE_SIZE: Vec2 = Vec2::new(150.0, 36.0);
const CHOICES_PER_ROW: usize = 2;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Keyboard,
    Media,
    Mouse,
}

#[derive(Default)]
pub struct Editor {
    page: Page,
    modifiers: Modifiers,
}

impl Editor {
    pub fn show(&mut self, ui: &mut Ui, binding: &mut Option<Binding>) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.page, Page::Keyboard, "Keyboard");
            ui.selectable_value(&mut self.page, Page::Media, "Media");
            ui.selectable_value(&mut self.page, Page::Mouse, "Mouse");
        });
        ui.separator();
        match self.page {
            Page::Keyboard => self.keyboard_page(ui, binding),
            Page::Media => {
                let options = MediaKey::ALL.map(|key| (key.label().into(), Binding::Media(key)));
                choices(ui, binding, &options);
            }
            Page::Mouse => {
                let to_choice = |action: MouseAction| (action.label(), Binding::Mouse(action));
                choices(ui, binding, &MouseAction::CLICKS.map(to_choice));
                ui.add_space(8.0);
                choices(ui, binding, &MouseAction::SCROLLS.map(to_choice));
            }
        }
    }

    fn keyboard_page(&mut self, ui: &mut Ui, binding: &mut Option<Binding>) {
        let mut steps = match binding {
            Some(Binding::Keys(steps)) => steps.clone(),
            _ => Vec::new(),
        };
        let before = steps.clone();

        step_list(ui, &mut steps);
        ui.add_space(8.0);
        self.modifier_row(ui, &mut steps);
        ui.add_space(8.0);
        for row in MAIN_ROWS {
            self.key_row(ui, row, &mut steps);
        }
        ui.add_space(8.0);
        for row in NUMPAD_ROWS {
            self.key_row(ui, row, &mut steps);
        }

        if steps != before {
            *binding = (!steps.is_empty()).then_some(Binding::Keys(steps));
        }
    }

    fn modifier_row(&mut self, ui: &mut Ui, steps: &mut Vec<Step>) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = KEY_GAP;
            for (bit, name) in Modifiers::ALL {
                if ui
                    .selectable_label(self.modifiers.contains(bit), name)
                    .clicked()
                {
                    self.modifiers.toggle(bit);
                }
            }
            let button = Button::new("Use alone");
            let hint = "Bind the chosen modifiers without a key.";
            let is_enabled = !self.modifiers.is_empty();
            if ui
                .add_enabled(is_enabled, button)
                .on_hover_text(hint)
                .clicked()
            {
                *steps = vec![Step {
                    modifiers: self.take_modifiers(),
                    key: 0,
                }];
            }
        });
    }

    fn key_row(&mut self, ui: &mut Ui, row: &[KeyCap], steps: &mut Vec<Step>) {
        let free_width = ui.available_width() - (ROW_UNITS - 1.0) * KEY_GAP;
        let unit = (free_width / ROW_UNITS).clamp(MIN_KEY_UNIT, MAX_KEY_UNIT);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = KEY_GAP;
            ui.spacing_mut().button_padding.x = 2.0;
            for (label, code, units) in row {
                let width = units * unit + (units - 1.0) * KEY_GAP;
                let button = Button::new(*label).min_size(Vec2::new(width, KEY_HEIGHT));
                let can_add = steps.len() < MAX_STEPS;
                if ui.add_enabled(can_add, button).clicked() {
                    steps.retain(|step| step.key != 0);
                    steps.push(Step {
                        modifiers: self.take_modifiers(),
                        key: *code,
                    });
                }
            }
        });
    }

    fn take_modifiers(&mut self) -> Modifiers {
        std::mem::replace(&mut self.modifiers, Modifiers::NONE)
    }
}

/// The macro so far. Clicking a step removes it.
fn step_list(ui: &mut Ui, steps: &mut Vec<Step>) {
    let mut removed = None;
    ui.horizontal(|ui| {
        ui.label(format!("Steps {}/{MAX_STEPS}", steps.len()));
        for (index, step) in steps.iter().enumerate() {
            let button = ui.button(format!("{}  ×", step.label()));
            if button.on_hover_text("Remove").clicked() {
                removed = Some(index);
            }
        }
    });
    if let Some(index) = removed {
        steps.remove(index);
    }
}

fn choices(ui: &mut Ui, binding: &mut Option<Binding>, options: &[(String, Binding)]) {
    for row in options.chunks(CHOICES_PER_ROW) {
        ui.horizontal(|ui| {
            for (label, option) in row {
                let is_current = binding.as_ref() == Some(option);
                let button = Button::new(label).selected(is_current);
                if ui.add_sized(CHOICE_SIZE, button).clicked() {
                    *binding = Some(option.clone());
                }
            }
        });
    }
}

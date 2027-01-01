//! Editor for what the selected control does.

use eframe::egui::{Align2, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2};

use super::{
    board::{self, Cap},
    keycap::{Keycap, Tone},
    theme,
};
use crate::{
    binding::{Binding, MAX_STEPS, MediaKey, MouseAction, Step},
    keycodes::Modifiers,
};

const GAP: f32 = 6.0;
const STEP_HEIGHT: f32 = 46.0;
const CHOICE_HEIGHT: f32 = 60.0;
const MAX_CHOICE_WIDTH: f32 = 180.0;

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
    /// Turns to the page that holds `binding`; stays put when there is none.
    pub fn open(&mut self, binding: Option<&Binding>) {
        self.modifiers = Modifiers::NONE;
        self.page = match binding {
            Some(Binding::Keys(_)) => Page::Keyboard,
            Some(Binding::Media(_)) => Page::Media,
            Some(Binding::Mouse(_)) => Page::Mouse,
            None => self.page,
        };
    }

    pub fn show(&mut self, ui: &mut Ui, binding: &mut Option<Binding>) {
        ui.set_max_width(ui.available_width().min(board::MAX_WIDTH));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            self.tab(ui, Page::Keyboard, "Keyboard");
            self.tab(ui, Page::Media, "Media");
            self.tab(ui, Page::Mouse, "Mouse");
        });
        ui.add_space(8.0);
        match self.page {
            Page::Keyboard => self.keyboard_page(ui, binding),
            Page::Media => {
                let options = MediaKey::ALL.map(|key| (key.label().into(), Binding::Media(key)));
                choices(ui, binding, &options, 3);
            }
            Page::Mouse => {
                let to_choice = |action: MouseAction| (action.label(), Binding::Mouse(action));
                choices(ui, binding, &MouseAction::CLICKS.map(to_choice), 3);
                ui.add_space(12.0);
                choices(ui, binding, &MouseAction::SCROLLS.map(to_choice), 2);
            }
        }
    }

    fn tab(&mut self, ui: &mut Ui, page: Page, name: &str) {
        const UNDERLINE: f32 = 3.0;
        let is_open = self.page == page;
        let font = if is_open {
            theme::bold(16.0)
        } else {
            theme::regular(16.0)
        };
        let galley = ui.painter().layout_no_wrap(name.into(), font, theme::TEXT);
        let size = galley.size() + vec2(0.0, 10.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_open, name));

        let is_bright = is_open || response.hovered() || response.has_focus();
        let color = if is_bright {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        };
        ui.painter()
            .galley_with_override_text_color(rect.min, galley, color);
        if is_open || response.has_focus() {
            let line = if is_open { theme::YOLK } else { theme::TEXT };
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(UNDERLINE, line));
        }
        if response.clicked() {
            self.page = page;
        }
    }

    fn keyboard_page(&mut self, ui: &mut Ui, binding: &mut Option<Binding>) {
        let mut steps = match binding {
            Some(Binding::Keys(steps)) => steps.clone(),
            _ => Vec::new(),
        };
        let before = steps.clone();

        self.step_slots(ui, &mut steps);
        ui.add_space(8.0);
        let is_full = steps.len() == MAX_STEPS;
        let clicked = ui
            .add_enabled_ui(!is_full, |ui| board::show(ui, self.modifiers))
            .inner;
        match clicked {
            Some(Cap::Modifier(bit)) => self.modifiers.toggle(bit),
            Some(Cap::Key(key)) => {
                steps.retain(|step| step.key != 0);
                steps.push(Step {
                    modifiers: self.take_modifiers(),
                    key,
                });
            }
            Some(Cap::Gap) | None => {}
        }

        if steps != before {
            *binding = (!steps.is_empty()).then_some(Binding::Keys(steps));
        }
    }

    /// The macro in playing order, with the free slots left open. Clicking a
    /// step removes it.
    fn step_slots(&mut self, ui: &mut Ui, steps: &mut Vec<Step>) {
        let size = vec2(cell_width(ui, MAX_STEPS), STEP_HEIGHT);
        let count = steps.len();
        let mut removed = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for index in 0..MAX_STEPS {
                if let Some(step) = steps.get(index).filter(|_| index < count) {
                    let label = step.label();
                    let name = format!("Remove step {}: {label}", index + 1);
                    let cap = Keycap::new(&name, Tone::Light).legend(&label);
                    if cap.add(ui, size).on_hover_text("Remove").clicked() {
                        removed = Some(index);
                    }
                } else if index == 0 && !self.modifiers.is_empty() {
                    self.modifiers_alone(ui, size, steps);
                } else {
                    empty_slot(ui, size, index == count);
                }
            }
        });
        if let Some(index) = removed {
            steps.remove(index);
        }
    }

    /// Offers the held modifiers as the whole action.
    fn modifiers_alone(&mut self, ui: &mut Ui, size: Vec2, steps: &mut Vec<Step>) {
        let label = format!("Use {} alone", self.modifiers.names().join("+"));
        let cap = Keycap::new(&label, Tone::Slate).font_size(12.0);
        if cap
            .add(ui, size)
            .on_hover_text("Or pick a key to combine with")
            .clicked()
        {
            steps.push(Step {
                modifiers: self.take_modifiers(),
                key: 0,
            });
        }
    }

    fn take_modifiers(&mut self) -> Modifiers {
        std::mem::replace(&mut self.modifiers, Modifiers::NONE)
    }
}

fn empty_slot(ui: &mut Ui, size: Vec2, is_next: bool) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        6,
        theme::MAT_SHADE,
        Stroke::new(1.0, theme::MAT_LINE),
        StrokeKind::Inside,
    );
    if is_next {
        let font = theme::regular(13.0);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Pick a key",
            font,
            theme::TEXT_MUTED,
        );
    }
}

fn choices(
    ui: &mut Ui,
    binding: &mut Option<Binding>,
    options: &[(String, Binding)],
    columns: usize,
) {
    let size = vec2(cell_width(ui, columns).min(MAX_CHOICE_WIDTH), CHOICE_HEIGHT);
    for row in options.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (label, option) in row {
                let is_current = binding.as_ref() == Some(option);
                let cap = Keycap::new(label, Tone::Light).selected(is_current);
                if cap.add(ui, size).clicked() {
                    *binding = Some(option.clone());
                }
            }
        });
    }
}

fn cell_width(ui: &Ui, columns: usize) -> f32 {
    let columns = columns as f32;
    (ui.available_width() - GAP * (columns - 1.0)) / columns
}

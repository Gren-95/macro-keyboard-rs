//! The drawing of the keypad that controls are picked from.

use std::collections::BTreeMap;

use eframe::egui::{self, Button, Ui, Vec2};

use crate::{
    binding::{Binding, Control, KnobAction, MAX_KEYS, MAX_KNOBS},
    profile::Layout,
};

const MAX_COLUMNS: u8 = 6;
const KEY_HEIGHT: f32 = 64.0;
const KNOB_HEIGHT: f32 = 48.0;
const GAP: f32 = 8.0;

pub fn controls(layout: Layout) -> impl Iterator<Item = Control> {
    let knobs = (0..layout.knobs)
        .flat_map(|index| KnobAction::ALL.map(|action| Control::Knob(index, action)));
    (0..layout.keys).map(Control::Key).chain(knobs)
}

pub fn is_visible(layout: Layout, control: Control) -> bool {
    controls(layout).any(|candidate| candidate == control)
}

pub fn layout_controls(ui: &mut Ui, layout: &mut Layout) {
    ui.add(egui::Slider::new(&mut layout.keys, 1..=MAX_KEYS).text("Keys"));
    ui.add(egui::Slider::new(&mut layout.columns, 1..=MAX_COLUMNS).text("Columns"));
    ui.add(egui::Slider::new(&mut layout.knobs, 0..=MAX_KNOBS).text("Knobs"));
}

pub fn show(ui: &mut Ui, layout: Layout, bindings: &BTreeMap<u8, Binding>, selected: &mut Control) {
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);

    let columns = layout.columns.max(1);
    let key_size = Vec2::new(cell_width(ui, columns), KEY_HEIGHT);
    for first in (0..layout.keys).step_by(columns.into()) {
        ui.horizontal(|ui| {
            for index in first..layout.keys.min(first + columns) {
                control_button(ui, Control::Key(index), key_size, bindings, selected);
            }
        });
    }

    let knob_size = Vec2::new(cell_width(ui, KnobAction::ALL.len() as u8), KNOB_HEIGHT);
    for index in 0..layout.knobs {
        ui.separator();
        ui.horizontal(|ui| {
            for action in KnobAction::ALL {
                control_button(
                    ui,
                    Control::Knob(index, action),
                    knob_size,
                    bindings,
                    selected,
                );
            }
        });
    }
}

fn cell_width(ui: &Ui, columns: u8) -> f32 {
    let columns = f32::from(columns);
    ((ui.available_width() - GAP * (columns - 1.0)) / columns).floor()
}

fn control_button(
    ui: &mut Ui,
    control: Control,
    size: Vec2,
    bindings: &BTreeMap<u8, Binding>,
    selected: &mut Control,
) {
    let name = control.label();
    let binding = bindings.get(&control.id()).map(Binding::label);
    let text = match &binding {
        Some(binding) => format!("{name}\n{binding}"),
        None => name,
    };
    let button = Button::new(text).truncate().selected(*selected == control);
    let mut response = ui.add_sized(size, button);
    if let Some(binding) = binding {
        response = response.on_hover_text(binding);
    }
    if response.clicked() {
        *selected = control;
    }
}

//! The list of keys and knobs with what each one does.

use std::collections::BTreeMap;

use eframe::egui::{
    Align2, Rect, Sense, Slider, Stroke, StrokeKind, Ui, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use super::{keycap, theme};
use crate::{
    binding::{Binding, Control, KnobAction, MAX_KEYS, MAX_KNOBS},
    profile::Layout,
};

const MIN_ROW_HEIGHT: f32 = 19.0;
const MAX_ROW_HEIGHT: f32 = 28.0;
const KNOB_GAP: f32 = 8.0;
/// Kept free under the list for the LED row.
const SPACE_BELOW: f32 = 52.0;
const INDENT: f32 = 10.0;
const ACTION_COLUMN: f32 = 126.0;
const FONT_SIZE: f32 = 14.0;
const CORNER_RADIUS: f32 = 5.0;

pub fn controls(layout: Layout) -> impl Iterator<Item = Control> {
    let knobs = (0..layout.knobs)
        .flat_map(|index| KnobAction::ALL.map(|action| Control::Knob(index, action)));
    (0..layout.keys).map(Control::Key).chain(knobs)
}

pub fn is_visible(layout: Layout, control: Control) -> bool {
    controls(layout).any(|candidate| candidate == control)
}

pub fn layout_controls(ui: &mut Ui, layout: &mut Layout) {
    ui.add(Slider::new(&mut layout.keys, 1..=MAX_KEYS).text("Keys"));
    ui.add(Slider::new(&mut layout.knobs, 0..=MAX_KNOBS).text("Knobs"));
}

pub fn show(ui: &mut Ui, layout: Layout, bindings: &BTreeMap<u8, Binding>, selected: &mut Control) {
    let gaps = KNOB_GAP * f32::from(layout.knobs);
    let visible_height = ui.clip_rect().bottom() - ui.cursor().top() - SPACE_BELOW - gaps;
    let row_height =
        (visible_height / controls(layout).count() as f32).clamp(MIN_ROW_HEIGHT, MAX_ROW_HEIGHT);

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for control in controls(layout) {
            if matches!(control, Control::Knob(_, KnobAction::Left)) {
                ui.add_space(KNOB_GAP);
            }
            let action = bindings.get(&control.id()).map(Binding::label);
            row(ui, row_height, control, action.as_deref(), selected);
        }
    });
}

fn row(ui: &mut Ui, height: f32, control: Control, action: Option<&str>, selected: &mut Control) {
    let size = vec2(ui.available_width(), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let name = control.label();
    let is_selected = *selected == control;
    let response = keycap::interact(ui, rect, &name, is_selected);

    let painter = ui.painter();
    if is_selected {
        painter.rect_filled(rect, CORNER_RADIUS, theme::YOLK);
    } else if response.hovered() {
        painter.rect_filled(rect, CORNER_RADIUS, theme::MAT_SHADE);
    }
    if response.has_focus() {
        let ring = Stroke::new(2.0, theme::TEXT);
        painter.rect_stroke(rect, CORNER_RADIUS, ring, StrokeKind::Inside);
    }

    let name_color = if is_selected {
        theme::INK
    } else {
        theme::TEXT_MUTED
    };
    let name_at = pos2(rect.left() + INDENT, rect.center().y);
    let font = theme::regular(FONT_SIZE);
    painter.text(name_at, Align2::LEFT_CENTER, name, font, name_color);

    let mut is_cut_off = false;
    if let Some(action) = action {
        is_cut_off = action_text(ui, rect, action, is_selected);
    }
    if response.clicked() {
        *selected = control;
    }
    if is_cut_off {
        response.on_hover_text(action.unwrap_or_default());
    }
}

/// Paints the action on one line and tells whether it had to be cut off.
fn action_text(ui: &Ui, row: Rect, action: &str, is_selected: bool) -> bool {
    let color = if is_selected { theme::INK } else { theme::TEXT };
    let left = row.left() + ACTION_COLUMN;
    let mut job = LayoutJob::simple_singleline(action.into(), theme::bold(FONT_SIZE), color);
    job.wrap = TextWrapping::truncate_at_width(row.right() - INDENT - left);
    let galley = ui.painter().layout_job(job);
    let is_cut_off = galley.elided;
    let top = row.center().y - galley.size().y / 2.0;
    ui.painter().galley(pos2(left, top), galley, color);
    is_cut_off
}

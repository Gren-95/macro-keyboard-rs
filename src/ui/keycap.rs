//! The sculpted keycap most buttons in the app are made of.

use eframe::egui::{
    Align, Color32, Painter, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    pos2, text::LayoutJob, vec2,
};

use super::theme;

const SKIRT: f32 = 4.0;
const SIDE: f32 = 2.5;
const TRAVEL: f32 = 2.0;
const LEGEND_MARGIN: f32 = 2.0;
const FOCUS_WIDTH: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Light,
    Slate,
    Yolk,
}

impl Tone {
    pub fn face(self) -> Color32 {
        match self {
            Self::Light => Color32::from_rgb(0xED, 0xF0, 0xE9),
            Self::Slate => Color32::from_rgb(0x56, 0x74, 0x7D),
            Self::Yolk => theme::YOLK,
        }
    }

    pub fn skirt(self) -> Color32 {
        match self {
            Self::Light => Color32::from_rgb(0xBF, 0xC7, 0xBF),
            Self::Slate => Color32::from_rgb(0x3B, 0x54, 0x5C),
            Self::Yolk => Color32::from_rgb(0xC4, 0x8B, 0x1B),
        }
    }

    pub fn ink(self) -> Color32 {
        match self {
            Self::Light | Self::Yolk => theme::INK,
            Self::Slate => Color32::WHITE,
        }
    }
}

pub struct Keycap<'a> {
    /// What the cap is called by screen readers.
    pub name: &'a str,
    /// What is printed on it.
    pub legend: &'a str,
    pub tone: Tone,
    pub font_size: f32,
    pub is_selected: bool,
}

impl<'a> Keycap<'a> {
    pub fn new(name: &'a str, tone: Tone) -> Self {
        Self {
            name,
            legend: name,
            tone,
            font_size: 14.0,
            is_selected: false,
        }
    }

    pub fn legend(mut self, legend: &'a str) -> Self {
        self.legend = legend;
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size;
        self
    }

    pub fn selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    /// Takes its place in the layout of `ui`.
    pub fn add(self, ui: &mut Ui, size: Vec2) -> Response {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        self.put(ui, rect)
    }

    /// As wide as its legend needs.
    pub fn add_fitted(self, ui: &mut Ui, height: f32) -> Response {
        const PADDING: f32 = 30.0;
        let font = theme::bold(self.font_size);
        let text = ui
            .painter()
            .layout_no_wrap(self.legend.to_owned(), font, Color32::WHITE);
        self.add(ui, vec2(text.size().x + PADDING, height))
    }

    pub fn put(self, ui: &mut Ui, rect: Rect) -> Response {
        let response = interact(ui, rect, self.name, self.is_selected);
        let tone = if self.is_selected {
            Tone::Yolk
        } else {
            self.tone
        };
        let face = paint_body(ui.painter(), rect, tone, &response);

        legend(ui, face, self.legend, self.font_size, tone.ink());
        response
    }
}

pub fn interact(ui: &Ui, rect: Rect, name: &str, is_selected: bool) -> Response {
    let response = ui.interact(rect, ui.scope_id().with(name), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), is_selected, name));
    response
}

/// Lightens under the pointer.
fn face_color(tone: Tone, response: &Response) -> Color32 {
    const HOVER_MIX: f32 = 0.18;
    if response.hovered() {
        tone.face().lerp_to_gamma(Color32::WHITE, HOVER_MIX)
    } else {
        tone.face()
    }
}

/// Paints skirt and face and returns the face, which sinks while held.
fn paint_body(painter: &Painter, rect: Rect, tone: Tone, response: &Response) -> Rect {
    let sink = if response.is_pointer_button_down_on() {
        TRAVEL
    } else {
        0.0
    };
    let body = Rect::from_min_max(rect.min + vec2(0.0, sink), rect.max);
    let face = Rect::from_min_max(
        body.min + vec2(SIDE, 1.0),
        pos2(body.max.x - SIDE, rect.max.y - SKIRT + sink),
    );
    painter.rect_filled(body, 6, tone.skirt());
    painter.rect_filled(face, 5, face_color(tone, response));
    if response.has_focus() {
        let ring = Stroke::new(FOCUS_WIDTH, theme::TEXT);
        painter.rect_stroke(rect, 6, ring, StrokeKind::Outside);
    }
    face
}

/// Centred text that wraps and is cut off when the face is full.
fn legend(ui: &Ui, face: Rect, text: &str, font_size: f32, color: Color32) {
    if text.is_empty() {
        return;
    }
    let width = face.width() - 2.0 * LEGEND_MARGIN;
    let font_size = fitting_size(ui, text, font_size, width);
    let font = theme::bold(font_size);
    let line_height = font_size * 1.25;
    let mut job = LayoutJob::simple(text.into(), font, color, width);
    job.halign = Align::Center;
    job.wrap.max_rows = ((face.height() / line_height) as usize).max(1);
    let galley = ui.painter().layout_job(job);
    let top = face.center().y - galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(face.center().x, top), galley, color);
}

/// Shrinks the type until its longest unbreakable part fits on one line.
fn fitting_size(ui: &Ui, text: &str, size: f32, width: f32) -> f32 {
    const SMALLEST: f32 = 8.0;
    let longest = text
        .split_inclusive([' ', '+'])
        .map(|word| {
            let font = theme::bold(size);
            let galley = ui
                .painter()
                .layout_no_wrap(word.trim_end().into(), font, Color32::WHITE);
            galley.size().x
        })
        .fold(0.0, f32::max);
    if longest <= width {
        size
    } else {
        (size * width / longest).floor().max(SMALLEST)
    }
}

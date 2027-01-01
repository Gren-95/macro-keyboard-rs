//! Application state and the window's overall arrangement.

use std::path::PathBuf;

use eframe::egui::{self, Color32, Frame, Margin, RichText, Ui};

use crate::{
    binding::{Binding, Control, LAYER_COUNT},
    device::{Assignment, Command, Connection, DeviceLink, Event},
    profile::{self, Profile},
    protocol::{Dialect, LED_MODE_COUNT},
    ui::{
        editor::Editor,
        keycap::{Keycap, Tone},
        keypad, theme,
    },
};

const KEYPAD_WIDTH: f32 = 372.0;
/// Below this the editor moves under the keypad.
const SIDE_BY_SIDE_WIDTH: f32 = 840.0;
const PANEL_MARGIN: i8 = 16;
const BUTTON_HEIGHT: f32 = 36.0;

struct Notice {
    text: String,
    is_error: bool,
}

pub struct App {
    link: DeviceLink,
    connection: Connection,
    is_busy: bool,
    notice: Option<Notice>,
    path: Option<PathBuf>,
    profile: Profile,
    layer: usize,
    selected: Control,
    editor: Editor,
}

impl App {
    /// Starts with the saved profile. One that cannot be read is kept aside.
    pub fn open(link: DeviceLink, path: Option<PathBuf>) -> Self {
        let mut app = Self {
            link,
            connection: Connection::Missing,
            is_busy: false,
            notice: None,
            path,
            profile: Profile::default(),
            layer: 0,
            selected: Control::Key(0),
            editor: Editor::default(),
        };
        let Some(path) = app.path.clone() else {
            app.fail("No settings folder found. Your layout will not be saved.");
            return app;
        };
        match profile::load(&path) {
            Ok(profile) => {
                app.profile = profile;
                app.open_selected();
            }
            Err(error) => {
                eprintln!("Loading {} failed: {error}", path.display());
                app.recover_from_unreadable(&path);
            }
        }
        app
    }

    fn recover_from_unreadable(&mut self, path: &std::path::Path) {
        match profile::set_aside(path) {
            Ok(kept) => self.fail(format!(
                "Your saved layout could not be read. It was kept as {}.",
                kept.display()
            )),
            Err(error) => {
                eprintln!("Setting the profile aside failed: {error}");
                self.path = None;
                self.fail("Your saved layout could not be read. Changes will not be saved.");
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.receive_events();
        let mat = Frame::new()
            .fill(theme::MAT)
            .inner_margin(Margin::same(PANEL_MARGIN));
        let bar = Frame::new()
            .fill(theme::MAT_SHADE)
            .inner_margin(Margin::symmetric(PANEL_MARGIN, 8));
        egui::Panel::bottom("status")
            .frame(bar)
            .show(ui, |ui| self.status_bar(ui));
        if ui.available_width() < SIDE_BY_SIDE_WIDTH {
            egui::CentralPanel::default().frame(mat).show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.keypad_panel(ui);
                    ui.add_space(16.0);
                    self.editor_panel(ui);
                });
            });
            return;
        }
        egui::Panel::left("keypad")
            .frame(mat)
            .resizable(false)
            .show_separator_line(false)
            .exact_size(KEYPAD_WIDTH)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.keypad_panel(ui));
            });
        egui::CentralPanel::default().frame(mat).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.editor_panel(ui));
        });
    }

    fn receive_events(&mut self) {
        while let Ok(event) = self.link.events.try_recv() {
            match event {
                Event::Connection(connection) => {
                    self.connection = connection;
                    self.layer = self.layer.min(self.layer_count() - 1);
                }
                Event::Finished(result) => {
                    self.is_busy = false;
                    match result {
                        Ok(()) => {
                            self.notice = Some(Notice {
                                text: "Uploaded".into(),
                                is_error: false,
                            })
                        }
                        Err(text) => self.fail(text),
                    }
                }
            }
        }
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            is_error: true,
        });
    }

    fn layer_count(&self) -> usize {
        match self.connection {
            Connection::Connected { dialect, .. } => dialect.layer_count(),
            _ => LAYER_COUNT,
        }
    }

    fn can_send(&self) -> bool {
        matches!(self.connection, Connection::Connected { .. }) && !self.is_busy
    }

    fn send(&mut self, command: Command) {
        self.notice = None;
        if self.link.commands.send(command).is_ok() {
            self.is_busy = true;
        } else {
            self.fail("The USB connection closed. Restart the app.");
        }
    }

    fn save(&mut self) {
        let Some(path) = &self.path else { return };
        if let Err(error) = profile::save(path, &self.profile) {
            eprintln!("Saving {} failed: {error}", path.display());
            self.fail("Could not save your layout. Check free disk space and permissions.");
        }
    }

    fn layer_row(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for layer in 0..self.layer_count() {
                let name = format!("Layer {}", layer + 1);
                let cap = Keycap::new(&name, Tone::Slate).selected(self.layer == layer);
                if cap.add_fitted(ui, BUTTON_HEIGHT).clicked() && self.layer != layer {
                    self.layer = layer;
                    self.open_selected();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.layout_menu(ui);
            });
        });
    }

    fn led_row(&mut self, ui: &mut Ui) {
        let can_send = self.can_send();
        ui.horizontal(|ui| {
            ui.set_height(BUTTON_HEIGHT);
            ui.label("LED");
            ui.add_enabled_ui(can_send, |ui| {
                for mode in 0..LED_MODE_COUNT {
                    let name = format!("Mode {mode}");
                    let cap = Keycap::new(&name, Tone::Slate);
                    if cap.add_fitted(ui, BUTTON_HEIGHT).clicked() {
                        self.send(Command::SetLed {
                            layer: self.layer,
                            mode,
                        });
                    }
                }
            });
        });
    }

    /// Shows the selected control's action in the editor.
    fn open_selected(&mut self) {
        let binding = self.profile.layers[self.layer].get(&self.selected.id());
        self.editor.open(binding);
    }

    fn layout_menu(&mut self, ui: &mut Ui) {
        let before = self.profile.layout;
        ui.menu_button("Layout", |ui| {
            keypad::layout_controls(ui, &mut self.profile.layout)
        });
        if self.profile.layout != before {
            if !keypad::is_visible(self.profile.layout, self.selected) {
                self.selected = Control::Key(0);
            }
            self.save();
        }
    }

    fn keypad_panel(&mut self, ui: &mut Ui) {
        self.layer_row(ui);
        ui.add_space(8.0);
        let before = self.selected;
        let bindings = &self.profile.layers[self.layer];
        keypad::show(ui, self.profile.layout, bindings, &mut self.selected);
        if self.selected != before {
            self.open_selected();
        }
        ui.add_space(8.0);
        self.led_row(ui);
    }

    fn editor_panel(&mut self, ui: &mut Ui) {
        let id = self.selected.id();
        let bindings = &mut self.profile.layers[self.layer];
        let before = bindings.get(&id).cloned();
        let mut binding = before.clone();

        ui.horizontal(|ui| {
            ui.heading(self.selected.label());
            let action = binding.as_ref().map_or("Not set".into(), Binding::label);
            ui.label(RichText::new(action).color(theme::TEXT_MUTED));
            let clear = egui::Button::new("Clear");
            let hint = "The keypad keeps its old action until you upload a new one.";
            if ui
                .add_enabled(binding.is_some(), clear)
                .on_hover_text(hint)
                .clicked()
            {
                binding = None;
            }
        });
        ui.add_space(8.0);
        self.editor.show(ui, &mut binding);

        if binding != before {
            match binding {
                Some(binding) => bindings.insert(id, binding),
                None => bindings.remove(&id),
            };
            self.save();
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.set_height(BUTTON_HEIGHT);
            let (color, text) = connection_text(self.connection);
            ui.colored_label(color, text);
            if let Some(notice) = &self.notice {
                ui.separator();
                ui.colored_label(
                    if notice.is_error {
                        theme::BAD
                    } else {
                        theme::GOOD
                    },
                    &notice.text,
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.upload_buttons(ui);
            });
        });
    }

    fn upload_buttons(&mut self, ui: &mut Ui) {
        let everything = self.assignments();
        let id = self.selected.id();
        let current: Vec<Assignment> = everything
            .iter()
            .filter(|item| item.layer == self.layer && item.control == id)
            .cloned()
            .collect();

        let label = format!("Upload {}", self.selected.label());
        self.upload_button(ui, &label, Tone::Yolk, current);
        self.upload_button(ui, "Upload all", Tone::Slate, everything);
    }

    fn upload_button(&mut self, ui: &mut Ui, label: &str, tone: Tone, items: Vec<Assignment>) {
        let is_enabled = self.can_send() && !items.is_empty();
        let cap = Keycap::new(label, tone);
        let button = ui.add_enabled_ui(is_enabled, |ui| cap.add_fitted(ui, BUTTON_HEIGHT));
        if button.inner.clicked() {
            self.send(Command::Upload(items));
        }
    }

    /// Everything that is set and on screen. Uploading selects a layer, so the
    /// first one comes last to leave the keypad on it.
    fn assignments(&self) -> Vec<Assignment> {
        let layout = self.profile.layout;
        (0..self.layer_count())
            .rev()
            .flat_map(|layer| {
                keypad::controls(layout).filter_map(move |control| {
                    let binding = self.profile.layers[layer].get(&control.id())?.clone();
                    Some(Assignment {
                        layer,
                        control: control.id(),
                        binding,
                    })
                })
            })
            .collect()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn connection_text(connection: Connection) -> (Color32, String) {
    match connection {
        Connection::Missing => (theme::BAD, "Not connected".into()),
        Connection::Denied if cfg!(target_os = "linux") => (
            theme::BAD,
            "No permission to open the keypad. Install the udev rule from the README.".into(),
        ),
        Connection::Denied => (
            theme::BAD,
            "Could not open the keypad. Close other apps that use it.".into(),
        ),
        Connection::Unsupported => (theme::BAD, "This keypad model is not supported.".into()),
        Connection::Connected {
            product_id,
            dialect,
        } => {
            let layers = if dialect == Dialect::Unnumbered {
                ", single layer"
            } else {
                ""
            };
            (
                theme::GOOD,
                format!("Connected (1189:{product_id:04x}{layers})"),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, Sender, channel};

    use eframe::egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;
    use crate::{
        binding::{MediaKey, Step},
        keycodes::Modifiers,
    };

    struct Fixture {
        harness: Harness<'static, App>,
        commands: Receiver<Command>,
        events: Sender<Event>,
        dir: PathBuf,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "macro-keyboard-rs-ui-{}-{name}",
                std::process::id()
            ));
            let (command_sender, commands) = channel();
            let (events, event_queue) = channel();
            let link = DeviceLink {
                commands: command_sender,
                events: event_queue,
            };
            let app = App::open(link, Some(dir.join("profile.json")));
            let mut is_styled = false;
            let mut harness = Harness::builder()
                .with_size([1080.0, 700.0])
                .build_ui_state(
                    move |ui, app: &mut App| {
                        // Fonts set during a frame exist from the next one on.
                        if std::mem::replace(&mut is_styled, true) {
                            app.show(ui);
                        } else {
                            theme::apply(ui.ctx());
                        }
                    },
                    app,
                );
            harness.run();
            Self {
                harness,
                commands,
                events,
                dir,
            }
        }

        fn connect(&mut self, dialect: Dialect) {
            let connection = Connection::Connected {
                product_id: 0x8890,
                dialect,
            };
            self.events.send(Event::Connection(connection)).unwrap();
            self.harness.run();
        }

        fn click(&mut self, label: &str) {
            self.harness
                .get_by_role_and_label(Role::Button, label)
                .click();
            self.harness.run();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn should_upload_a_combo_built_by_clicking() {
        let mut fixture = Fixture::new("combo");
        fixture.connect(Dialect::Report3);
        fixture.click("Ctrl");
        fixture.click("C");
        fixture.click("Upload Key 1");

        let step = Step {
            modifiers: Modifiers::LEFT_CTRL,
            key: 0x06,
        };
        let expected = Assignment {
            layer: 0,
            control: 1,
            binding: Binding::Keys(vec![step]),
        };
        assert_eq!(
            fixture.commands.try_recv(),
            Ok(Command::Upload(vec![expected]))
        );
    }

    #[test]
    fn should_remember_bindings_after_a_restart() {
        let mut fixture = Fixture::new("restart");
        fixture.click("Layer 2");
        fixture.click("Media");
        fixture.click("Mute");

        let saved = profile::load(&fixture.dir.join("profile.json")).unwrap();
        assert_eq!(
            saved.layers[1].get(&1),
            Some(&Binding::Media(MediaKey::Mute))
        );
        assert!(saved.layers[0].is_empty());
    }

    #[test]
    fn should_show_the_page_of_the_selected_binding() {
        let mut fixture = Fixture::new("page");
        fixture.click("Media");
        fixture.click("Mute");
        fixture.click("Key 2");
        fixture.click("Keyboard");
        fixture.click("Key 1");
        assert!(
            fixture
                .harness
                .query_by_role_and_label(Role::Button, "Mute")
                .is_some()
        );
    }

    #[test]
    fn should_bind_modifiers_without_a_key() {
        let mut fixture = Fixture::new("modifiers");
        fixture.click("Ctrl");
        fixture.click("Right Shift");
        fixture.click("Use Ctrl+Right Shift alone");

        let step = Step {
            modifiers: Modifiers(0x21),
            key: 0,
        };
        let bindings = &fixture.harness.state().profile.layers[0];
        assert_eq!(bindings.get(&1), Some(&Binding::Keys(vec![step])));
    }

    #[test]
    fn should_not_send_without_a_keypad() {
        let mut fixture = Fixture::new("offline");
        fixture.click("A");
        fixture.click("Upload all");
        fixture.click("Mode 1");
        assert!(fixture.commands.try_recv().is_err());
    }

    #[test]
    fn should_hide_extra_layers_on_single_layer_keypads() {
        let mut fixture = Fixture::new("layers");
        fixture.click("Layer 3");
        fixture.connect(Dialect::Unnumbered);
        assert_eq!(fixture.harness.state().layer, 0);
        assert!(fixture.harness.query_by_label("Layer 2").is_none());
    }

    #[test]
    fn should_stop_adding_keys_at_the_step_limit() {
        let mut fixture = Fixture::new("limit");
        for _ in 0..7 {
            fixture.click("B");
        }
        let app = fixture.harness.state();
        let Some(Binding::Keys(steps)) = app.profile.layers[0].get(&1) else {
            panic!("no macro")
        };
        assert_eq!(steps.len(), crate::binding::MAX_STEPS);
    }
}

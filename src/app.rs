//! Application state and the window's overall arrangement.

use std::path::PathBuf;

use eframe::egui::{self, Color32, RichText, Ui};

use crate::{
    binding::{Binding, Control, LAYER_COUNT},
    device::{Assignment, Command, Connection, DeviceLink, Event},
    profile::{self, Profile},
    protocol::{Dialect, LED_MODE_COUNT},
    ui::{editor::Editor, keypad},
};

const GOOD: Color32 = Color32::from_rgb(80, 180, 100);
const BAD: Color32 = Color32::from_rgb(225, 95, 85);
const KEYPAD_WIDTH: f32 = 360.0;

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
            Ok(profile) => app.profile = profile,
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
        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("keypad")
            .default_size(KEYPAD_WIDTH)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.keypad_panel(ui));
            });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::both().show(ui, |ui| self.editor_panel(ui));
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

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for layer in 0..self.layer_count() {
                ui.selectable_value(&mut self.layer, layer, format!("Layer {}", layer + 1));
            }
            ui.separator();
            ui.label("LED");
            for mode in 0..LED_MODE_COUNT {
                let button = egui::Button::new(format!("Mode {mode}"));
                if ui.add_enabled(self.can_send(), button).clicked() {
                    self.send(Command::SetLed {
                        layer: self.layer,
                        mode,
                    });
                }
            }
            ui.separator();
            self.layout_menu(ui);
        });
        ui.add_space(4.0);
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
        ui.add_space(8.0);
        let bindings = &self.profile.layers[self.layer];
        keypad::show(ui, self.profile.layout, bindings, &mut self.selected);
    }

    fn editor_panel(&mut self, ui: &mut Ui) {
        let id = self.selected.id();
        let bindings = &mut self.profile.layers[self.layer];
        let before = bindings.get(&id).cloned();
        let mut binding = before.clone();

        ui.horizontal(|ui| {
            ui.heading(self.selected.label());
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
        ui.label(RichText::new(binding.as_ref().map_or("Not set".into(), Binding::label)).strong());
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
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (color, text) = connection_text(self.connection);
            ui.colored_label(color, text);
            if let Some(notice) = &self.notice {
                ui.separator();
                ui.colored_label(if notice.is_error { BAD } else { GOOD }, &notice.text);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.upload_buttons(ui);
            });
        });
        ui.add_space(4.0);
    }

    fn upload_buttons(&mut self, ui: &mut Ui) {
        let everything = self.assignments();
        let can_upload_all = self.can_send() && !everything.is_empty();
        if ui
            .add_enabled(can_upload_all, egui::Button::new("Upload all"))
            .clicked()
        {
            self.send(Command::Upload(everything.clone()));
        }

        let id = self.selected.id();
        let current: Vec<Assignment> = everything
            .into_iter()
            .filter(|item| item.layer == self.layer && item.control == id)
            .collect();
        let can_upload_one = self.can_send() && !current.is_empty();
        let label = format!("Upload {}", self.selected.label());
        if ui
            .add_enabled(can_upload_one, egui::Button::new(label))
            .clicked()
        {
            self.send(Command::Upload(current));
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
        Connection::Missing => (BAD, "Not connected".into()),
        Connection::Denied if cfg!(target_os = "linux") => (
            BAD,
            "No permission to open the keypad. Install the udev rule from the README.".into(),
        ),
        Connection::Denied => (
            BAD,
            "Could not open the keypad. Close other apps that use it.".into(),
        ),
        Connection::Unsupported => (BAD, "This keypad model is not supported.".into()),
        Connection::Connected {
            product_id,
            dialect,
        } => {
            let layers = if dialect == Dialect::Unnumbered {
                ", single layer"
            } else {
                ""
            };
            (GOOD, format!("Connected (1189:{product_id:04x}{layers})"))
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
            let harness = Harness::builder()
                .with_size([1080.0, 700.0])
                .build_ui_state(|ui, app: &mut App| app.show(ui), app);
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

//! Finds the keypad and writes to it, on a thread of its own.

use std::{
    ffi::CString,
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    thread,
    time::Duration,
};

use hidapi::{HidApi, HidDevice, HidError, MAX_REPORT_DESCRIPTOR_SIZE};

use crate::{
    binding::Binding,
    descriptor::{self, OutputReport},
    protocol::{self, Dialect, EncodeError, MESSAGE_LEN, Message},
};

const VENDOR_ID: u16 = 0x1189;
/// The keypad types on one USB interface and is configured on this one.
const CONFIG_INTERFACE: i32 = 1;
/// Reported by platforms that do not know the interface.
const UNKNOWN_INTERFACE: i32 = -1;
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    pub layer: usize,
    pub control: u8,
    pub binding: Binding,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Upload(Vec<Assignment>),
    SetLed { layer: usize, mode: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Missing,
    /// Present, but the system refused to open it.
    Denied,
    /// Present, but without a report this app knows how to write.
    Unsupported,
    Connected {
        product_id: u16,
        dialect: Dialect,
    },
}

#[derive(Debug)]
pub enum Event {
    Connection(Connection),
    Finished(Result<(), String>),
}

pub struct DeviceLink {
    pub commands: Sender<Command>,
    pub events: Receiver<Event>,
}

/// Starts the device thread. `wake` runs after every event.
pub fn spawn(wake: impl Fn() + Send + 'static) -> DeviceLink {
    let (commands, command_queue) = channel();
    let (event_sender, events) = channel();
    thread::spawn(move || run(&command_queue, &event_sender, &wake));
    DeviceLink { commands, events }
}

struct Keypad {
    device: HidDevice,
    path: CString,
    product_id: u16,
    dialect: Dialect,
    report_len: usize,
}

impl Keypad {
    fn send(&self, messages: &[Message]) -> Result<(), HidError> {
        for message in messages {
            self.device
                .write(&frame(self.dialect, self.report_len, message))?;
        }
        Ok(())
    }

    fn execute(&self, command: &Command) -> Result<(), String> {
        let messages = encode(self.dialect, command).map_err(|error| error.to_string())?;
        self.send(&messages).map_err(|error| {
            eprintln!("Write failed: {error}");
            "The keypad stopped responding. Reconnect it and try again.".to_owned()
        })
    }
}

fn run(commands: &Receiver<Command>, events: &Sender<Event>, wake: &dyn Fn()) {
    let emit = |event| {
        let is_open = events.send(event).is_ok();
        wake();
        is_open
    };
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(error) => {
            eprintln!("USB access failed: {error}");
            emit(Event::Finished(Err(
                "USB access is not available on this system.".into(),
            )));
            return;
        }
    };

    let mut keypad = None;
    let mut reported = None;
    loop {
        let connection = refresh(&mut api, &mut keypad);
        if reported != Some(connection) {
            reported = Some(connection);
            if !emit(Event::Connection(connection)) {
                return;
            }
        }

        match commands.recv_timeout(POLL_INTERVAL) {
            Ok(command) => {
                let result = match &keypad {
                    Some(keypad) => keypad.execute(&command),
                    None => Err("Connect the keypad and try again.".into()),
                };
                if result.is_err() {
                    keypad = None;
                }
                if !emit(Event::Finished(result)) {
                    return;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Keeps the open keypad while it stays plugged in, otherwise looks for one.
fn refresh(api: &mut HidApi, keypad: &mut Option<Keypad>) -> Connection {
    let listed = api
        .reset_devices()
        .and_then(|()| api.add_devices(VENDOR_ID, 0));
    if let Err(error) = listed {
        eprintln!("Listing USB devices failed: {error}");
    }

    let is_plugged_in = |open: &Keypad| api.device_list().any(|info| *info.path() == *open.path);
    if !keypad.as_ref().is_some_and(is_plugged_in) {
        *keypad = None;
        match find(api) {
            Ok(found) => *keypad = Some(found),
            Err(connection) => return connection,
        }
    }
    keypad
        .as_ref()
        .map_or(Connection::Missing, |open| Connection::Connected {
            product_id: open.product_id,
            dialect: open.dialect,
        })
}

fn find(api: &HidApi) -> Result<Keypad, Connection> {
    let mut failure = Connection::Missing;
    let candidates = api
        .device_list()
        .filter(|info| [CONFIG_INTERFACE, UNKNOWN_INTERFACE].contains(&info.interface_number()));

    for info in candidates {
        let Ok(device) = api.open_path(info.path()) else {
            failure = Connection::Denied;
            continue;
        };
        let mut buffer = [0; MAX_REPORT_DESCRIPTOR_SIZE];
        let reports = device
            .get_report_descriptor(&mut buffer)
            .map(|len| descriptor::output_reports(&buffer[..len]))
            .unwrap_or_default();
        match choose_report(&reports) {
            Some((dialect, report_len)) => {
                return Ok(Keypad {
                    device,
                    path: info.path().to_owned(),
                    product_id: info.product_id(),
                    dialect,
                    report_len,
                });
            }
            None if failure == Connection::Missing => failure = Connection::Unsupported,
            None => {}
        }
    }
    Err(failure)
}

fn choose_report(reports: &[OutputReport]) -> Option<(Dialect, usize)> {
    Dialect::ALL.into_iter().find_map(|dialect| {
        reports
            .iter()
            .find(|report| report.id == dialect.report_id() && report.len >= MESSAGE_LEN)
            .map(|report| (dialect, report.len))
    })
}

fn encode(dialect: Dialect, command: &Command) -> Result<Vec<Message>, EncodeError> {
    match command {
        Command::Upload(assignments) => {
            let mut messages = Vec::new();
            for item in assignments {
                messages.extend(protocol::encode_binding(
                    dialect,
                    item.layer,
                    item.control,
                    &item.binding,
                )?);
            }
            Ok(messages)
        }
        Command::SetLed { layer, mode } => protocol::encode_led(dialect, *layer, *mode),
    }
}

/// Report ID, then the message padded to the size the keypad declares.
fn frame(dialect: Dialect, report_len: usize, message: &Message) -> Vec<u8> {
    let mut bytes = vec![0; report_len + 1];
    bytes[0] = dialect.report_id();
    bytes[1..=MESSAGE_LEN].copy_from_slice(message);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binding::MediaKey;

    #[test]
    fn should_pick_the_configuration_report_and_skip_keyboard_leds() {
        let leds = OutputReport { id: 0, len: 1 };
        let config = OutputReport { id: 3, len: 64 };
        assert_eq!(choose_report(&[leds, config]), Some((Dialect::Report3, 64)));
        assert_eq!(choose_report(&[leds]), None);
        assert_eq!(choose_report(&[OutputReport { id: 7, len: 64 }]), None);
    }

    #[test]
    fn should_pad_messages_to_the_report_size() {
        let bytes = frame(Dialect::Report3, 64, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bytes.len(), 65);
        assert_eq!(bytes[..10], [3, 1, 2, 3, 4, 5, 6, 7, 8, 0]);
    }

    #[test]
    fn should_send_nothing_when_any_assignment_is_invalid() {
        let good = Assignment {
            layer: 0,
            control: 1,
            binding: Binding::Media(MediaKey::Mute),
        };
        let bad = Assignment {
            layer: 1,
            ..good.clone()
        };
        let command = Command::Upload(vec![good, bad]);
        assert_eq!(
            encode(Dialect::Unnumbered, &command),
            Err(EncodeError::NoSuchLayer)
        );
    }
}

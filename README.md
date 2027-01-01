# <img src=".github/images/logo.svg" width="40" alt=""> Macro Keyboard

[![CI](https://github.com/Gren-95/macro-keyboard-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Gren-95/macro-keyboard-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Gren-95/macro-keyboard-rs)](https://github.com/Gren-95/macro-keyboard-rs/releases/latest)
[![License: MIT](https://img.shields.io/github/license/Gren-95/macro-keyboard-rs)](LICENSE)
![Linux, Windows, macOS](https://img.shields.io/badge/runs%20on-Linux%20%7C%20Windows%20%7C%20macOS-4c6a73)

Configures CH57x mini macro keypads (USB ID `1189:8890`) on Linux, Windows and macOS. An independent replacement for the vendor's Windows-only `MINI KeyBoard.exe`.

Each key and knob can send a macro of up to 5 key presses, a media key or a mouse action, on up to 3 layers.

![The app with a list of keys and knobs on the left and a keyboard to pick from on the right](.github/images/screenshot.png)

Not yet tested on a real keypad. On Windows and macOS only the automated tests have been run.

## Install

Download the file for your system from the [latest release](https://github.com/Gren-95/macro-keyboard-rs/releases/latest) and unpack it.

- **Linux:** allow access to the keypad once, then replug it:

  ```bash
  sudo cp 70-macro-keyboard.rules /etc/udev/rules.d/
  sudo udevadm control --reload
  ```

- **Windows and macOS:** the app is not signed, so the system warns about it the first time. On macOS, allow it under System Settings, Privacy & Security.

## Use

1. Set the number of keys and knobs under **Layout**.
2. Pick a control and choose its action.
3. Press **Upload**.

The app keeps its own copy of your layout, because it cannot read the keypad. **Clear** only changes that copy.

Knob 3 is untested: the vendor app shows it but never programs it.

Bugs and ideas go in the [issues](https://github.com/Gren-95/macro-keyboard-rs/issues). To build it yourself, see [CONTRIBUTING](.github/CONTRIBUTING.md).

## License

[MIT](LICENSE). The bundled National Park font is under the [SIL Open Font License](assets/fonts/OFL.txt).

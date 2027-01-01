# Macro Keyboard

Configures CH57x mini macro keypads (USB ID `1189:8890`) on Linux, Windows and macOS. An independent replacement for the vendor's Windows-only `MINI KeyBoard.exe`.

Each key and knob can send a macro of up to 5 key presses, a media key or a mouse action, on up to 3 layers.

![The app with a list of keys and knobs on the left and a keyboard to pick from on the right](docs/screenshot.png)

Not yet tested on a real keypad. Windows builds but has not been run, and macOS has not been built.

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

## Develop

```bash
cargo run
cargo test
```

Building on Linux needs the udev headers: `systemd-devel` on Fedora, `libudev-dev` on Debian and Ubuntu. The udev rule is in `udev/`.

To release, set the version in `Cargo.toml`, commit, and push a matching tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

## Font

National Park, under the [SIL Open Font License](assets/fonts/OFL.txt).

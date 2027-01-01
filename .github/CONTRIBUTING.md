# Contributing

```bash
cargo run
cargo test
```

Building on Linux needs the udev headers: `systemd-devel` on Fedora, `libudev-dev` on Debian and Ubuntu. The udev rule is in `udev/`.

## Release

Set the version in `Cargo.toml`, commit, and push a matching tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```


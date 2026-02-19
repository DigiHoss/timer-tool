# timer-tool

A simple command-line timer written in Rust.

Summary

- Accepts a duration in hours, minutes, and seconds and runs a countdown.
- Prints a live remaining time display and notifies when the timer finishes.

Usage

Build:

```powershell
cargo build --release
```

Run (interactive):

```powershell
cargo run --release
```

Then enter the duration in the format: `<hours> <minutes> <seconds>` (for example: `0 30 0` for 30 minutes).

Notes / Next steps

- Add command-line flags for non-interactive mode (e.g., `--hours 0 --minutes 30 --seconds 0`).
- Improve output (sound/notification) on supported platforms.

License

MIT — see LICENSE file.

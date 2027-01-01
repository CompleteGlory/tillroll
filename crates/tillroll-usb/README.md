# tillroll-usb

> **Early version.** It has printed on one real printer, a USB label printer
> (Xprinter XP-246B) on a Mac. Try yours before you rely on it.

Find USB receipt printers and write to them on Windows, macOS and Linux. The
bytes are sent unchanged, so any printer language works.

```rust,no_run
use tillroll_usb::{list, send, SendOptions};

for printer in list() {
    println!("{}  {}", printer.name, printer.id.encode());
}

// Save the id. It finds the printer again after it moves to another port.
let saved = list()[0].id.encode();
if let Err(e) = send(&saved, b"Hello\n\n\n\n", SendOptions::default()) {
    // unplugged, permission, busy, timeout, ...
    eprintln!("{}: {e}", e.reason());
}
```

`send` blocks until the job is written, so call it off your main thread. It
never sends a job twice: after a `timeout`, part of it may be on paper.

## What to know first

- **Windows:** a printer that uses Windows' own USB printing support needs
  nothing more. Some models only work through their maker's driver; those are
  listed as an installed print queue.
- **Linux:** the user needs access to the device, usually through the `lp`
  group, or `dialout` for a serial printer. `needs_permission` says when it is
  missing.
- **Serial printers:** set the speed with `SendOptions::baud` (9600 if unset).
- **Two identical printers:** without serial numbers they cannot be told apart
  once they swap ports, and the first is used. `SendOptions::strict` returns
  `ambiguous` instead.
- **Android and iOS** are not covered here. The Flutter plugin has its own
  Android code; iOS does not let apps use USB printers.

Try it with `cargo run --example usb`.

Licensed under MIT or Apache-2.0, as you prefer.

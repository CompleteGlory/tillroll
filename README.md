# tillroll

Print receipts from Flutter and Rust over USB, network and Bluetooth, with
correct Arabic.

| Folder | What it is |
|---|---|
| [`flutter`](flutter) | The Flutter plugin |
| [`crates/tillroll`](crates/tillroll) | Draws receipts and makes print jobs (Rust) |
| [`crates/tillroll-usb`](crates/tillroll-usb) | Finds USB printers and writes to them (Rust) |

**Early version, not yet tested on real printers.** The two Rust crates can be
published; the Flutter plugin is not released yet. The design is in
[`docs/design.md`](docs/design.md).

## Working on it

```bash
cargo test --workspace --all-features
```

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

After a change to `flutter/rust/src/api.rs`, run this in `flutter` (the
generator must be version 2.13.0):

```bash
flutter_rust_bridge_codegen generate
```

The rules for recognising a USB printer exist in Rust and in Kotlin. Both are
checked against `crates/tillroll-usb/testdata/printer_rules.txt`; copy it to
`flutter/android/src/test/` when it changes.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you prefer. The bundled
Cairo font has its own licence, the
[SIL Open Font License](crates/tillroll/fonts/OFL.txt).

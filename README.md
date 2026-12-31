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

### Ready made files

App developers do not need Rust: the plugin's build hook downloads a file built
by GitHub. When `flutter/rust` or a crate changes, a test fails until new files
are pinned:

1. Run the **Ready made files** workflow with a new tag, such as
   `native-v0.1.0`. It builds all twelve files and makes a draft release.
2. Check the draft and publish it. A published tag must never change.
3. Download its `SHA256SUMS`, then run this in `flutter`:

```bash
dart tool/pin_prebuilt.dart native-v0.1.0 path/to/SHA256SUMS
```

Until files are pinned, every build uses Rust. The example app always does, so
it runs the code you are changing.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you prefer. The bundled
Cairo font has its own licence, the
[SIL Open Font License](crates/tillroll/fonts/OFL.txt).

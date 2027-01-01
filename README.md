<p align="center">
  <img src="docs/images/banner.png" alt="tillroll: receipt printing for Flutter and Rust, with Arabic that comes out right" width="100%">
</p>

<p align="center">
  <a href="https://buymeacoffee.com/magdkamal"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="56"></a>
</p>

<p align="center">
  <a href="https://pub.dev/packages/tillroll"><img src="https://img.shields.io/pub/v/tillroll?color=0f5c46&label=pub.dev" alt="Version on pub.dev"></a>
  <a href="https://crates.io/crates/tillroll"><img src="https://img.shields.io/crates/v/tillroll?color=0f5c46&label=tillroll" alt="tillroll on crates.io"></a>
  <a href="https://crates.io/crates/tillroll-usb"><img src="https://img.shields.io/crates/v/tillroll-usb?color=0f5c46&label=tillroll-usb" alt="tillroll-usb on crates.io"></a>
</p>

Print receipts from Flutter and Rust over USB, network and Bluetooth. tillroll
draws each receipt itself, so Arabic comes out joined and in the right order.

![Left: Arabic letters apart and in the wrong order. Right: the same receipt drawn by tillroll, joined and in order](docs/images/arabic.png)

<sup>The left side is an illustration of a common fault, not a photo of a print.</sup>

Why it happens, and how to fix it yourself:
[Why Arabic prints broken on receipt printers](https://dev.to/completeglory/why-arabic-prints-broken-on-receipt-printers-and-how-to-fix-it-2786)
(also [on Medium](https://medium.com/@magddevf/why-arabic-prints-broken-on-receipt-printers-and-how-to-fix-it-7a6a0f42d137)).

It can also print a photo as ASCII art, drawn with small letters:

![A photo of a person printed as ASCII art on a thermal receipt printer](docs/images/letters.jpg)

<sup>Printed on a Star TSP100III by an early version of this feature, from a
photo with its background cut out.</sup>

See how in [Flutter](flutter#print-a-photo-as-ascii-art) or
[Rust](crates/tillroll#print-a-photo-as-ascii-art).

**Early version.** Few real printers have been tried so far: see
[the list](#printers-tried).

## Start here

| Package | Use it to | Install |
|---|---|---|
| [`tillroll` for Flutter](flutter) | Draw receipts and print them from an app | `flutter pub add tillroll` |
| [`tillroll` for Rust](crates/tillroll) | Draw receipts and make print jobs | `cargo add tillroll` |
| [`tillroll-usb`](crates/tillroll-usb) | Find USB printers and write to them | `cargo add tillroll-usb` |

How it works, and why, is in [`docs/design.md`](docs/design.md).

## Printers tried

![Photos of two real prints: an Arabic receipt with a QR code from a Star TSP100III, and an Arabic label from an Xprinter XP-246B](docs/images/printed.jpg)

| Printer | Connection | Commands | Result |
|---|---|---|---|
| Star TSP100III | Network, from a Mac, with the Rust crate | `star` | Printed an Arabic receipt |
| Star TSP100III | Network, from a Mac, with the Flutter plugin | `star` | Printed an Arabic receipt |
| Star TSP100III | Network (Wi-Fi), from an iPhone 11, with the Flutter plugin | `star` | Printed a receipt and a photo as ASCII art |
| Xprinter XP-246B (labels) | USB, from a Mac, with the Rust crates | TSPL2, written by hand | Printed an Arabic label |

If yours works, or does not, please
[open an issue](https://github.com/CompleteGlory/tillroll/issues) with its model.

## Working on it

```bash
cargo test --workspace --all-features
```

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

The Windows and Linux checks on GitHub run only when asked: put `[run ci]` in a
pull request's description, or start the **Example** workflow by hand.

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

### Pictures

The logo and the README pictures are made from `docs/brand`, on a Mac. Their
receipts are drawn by tillroll itself:

```bash
cargo run -p tillroll --all-features --example receipt -- docs/images
```

```bash
swift docs/brand/render.swift
```

## Support

tillroll is free. If it saves you time, you can
[buy me a coffee](https://buymeacoffee.com/magdkamal).

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you prefer. The bundled
Cairo font has its own licence, the
[SIL Open Font License](crates/tillroll/fonts/OFL.txt).

# tillroll

> **Early version.** Few real printers have been tried, and not every platform
> and connection below. Test with your own printer before you rely on it.

Print receipts from Flutter over USB, network and Bluetooth, with correct
Arabic.

```dart
final receipt = await Tillroll.render(
  const [
    ReceiptText('مقهى النيل', size: 40, bold: true, align: ReceiptAlign.center),
    ReceiptRule(),
    ReceiptRow('قهوة تركي', '55.00'),
    ReceiptQr('https://example.com'),
  ],
  paper: const Paper.mm80(rightToLeft: true),
);
final job = await Tillroll.job(receipt);

final printers = await Tillroll.listUsb();
await Tillroll.sendUsb(printers.first.id, job);
```

Already have ESC/POS bytes? Skip the drawing and send them: they are not
changed.

## Where it prints

| | USB | Network | Bluetooth |
|---|---|---|---|
| Android | Yes | Yes | Yes |
| iOS | No | Yes | Yes |
| macOS, Windows | Yes | Yes | Yes |
| Linux | Yes | Yes | No |

USB is written directly, without a print dialog. On Windows some models still
need their maker's driver, and are then listed as an installed print queue.
Bluetooth on iOS, macOS and Windows uses
[`print_bluetooth_thermal`](https://pub.dev/packages/print_bluetooth_thermal).

## Setup

- **Flutter 3.44** or newer.
- **No Rust, CocoaPods or Gradle steps.** The first build downloads the ready
  made Rust half for your platform and checks it before use. See
  [Building with Rust yourself](#building-with-rust-yourself) to avoid the
  download.
- **Android:** nothing to add. Call `requestUsbPermission` or
  `requestBluetoothPermission` before the first print.
- **iOS:** add `NSBluetoothAlwaysUsageDescription` and
  `NSLocalNetworkUsageDescription` to `Info.plist`.
- **macOS:** add `NSBluetoothAlwaysUsageDescription` to `Info.plist`. If your
  app is sandboxed, turn on the `com.apple.security.device.usb`,
  `com.apple.security.device.serial`, `com.apple.security.device.bluetooth` and
  `com.apple.security.network.client` entitlements you need.
- **Linux:** the user needs access to the printer, usually through the `lp`
  group (`dialout` for a serial printer).

## When a print fails

Every failure is a `TillrollException` with a `reason` you can act on:
`unplugged`, `permission`, `busy`, `timeout`, `unreachable`, `bluetoothOff` and
so on.

A failed job is **never sent again by itself**, because part of it may already
be on paper. Ask the person before printing it again.

## Good to know

- Jobs for one printer wait for each other, so two receipts never mix.
- Save the `id` from `listUsb`; it finds the printer after it changes port. Two
  identical printers without serial numbers cannot be told apart: pass
  `strict: true` to get `ambiguous` in place of a guess.
- A network print is not encrypted. Use it only on a network you trust.
- `loadFonts` replaces the built in Cairo with your own fonts.

## Building with Rust yourself

The first build for each platform downloads one file from this project's GitHub
releases. The plugin holds the SHA-256 of every file and refuses one that does
not match.

To build that file from the source in this package instead, install Rust with
rustup (<https://rustup.rs>) and add this to your app's `pubspec.yaml`:

```yaml
hooks:
  user_defines:
    tillroll:
      build_from_source: true
```

If your build machines cannot reach GitHub, keep a copy of the release's files
and set `download_from: https://your.server/folder/` in the same place. The
check stays the same.

Licensed under MIT or Apache-2.0, as you prefer. Cairo has its own licence, the
SIL Open Font License.

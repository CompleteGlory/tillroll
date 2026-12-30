# tillroll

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
- **Rust** must be installed with rustup to build your app (<https://rustup.rs>).
  Flutter builds the Rust half by itself: no CocoaPods and no Gradle steps.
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

Licensed under MIT or Apache-2.0, as you prefer. Cairo has its own licence, the
SIL Open Font License.

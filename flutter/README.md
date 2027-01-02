<p align="center">
  <img src="https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/banner.png" alt="tillroll: receipt printing for Flutter and Rust, with Arabic that comes out right" width="100%">
</p>

<p align="center">
  <a href="https://buymeacoffee.com/magdkamal"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="56"></a>
</p>

<p align="center">
  <a href="https://pub.dev/packages/tillroll"><img src="https://img.shields.io/pub/v/tillroll?color=0f5c46&label=pub.dev" alt="Version on pub.dev"></a>
  <a href="https://crates.io/crates/tillroll"><img src="https://img.shields.io/crates/v/tillroll?color=0f5c46&label=crates.io" alt="Version on crates.io"></a>
  <a href="#licence"><img src="https://img.shields.io/badge/licence-MIT%20or%20Apache%202.0-0f5c46" alt="Licence: MIT or Apache 2.0"></a>
</p>

Print to thermal receipt printers from Flutter over **USB, network and
Bluetooth**. tillroll draws the receipt, turns it into an ESC/POS or Star print
job and sends it, on phones, tablets and desktops.

> **Early version.** Few real printers have been tried, and not every platform
> and connection below. Test with your own printer before you rely on it.

## Print your first receipt

```bash
flutter pub add tillroll
```

```dart
import 'package:tillroll/tillroll.dart';

final receipt = await Tillroll.render(
  const [
    ReceiptText(
      'مقهى النيل',
      size: 40,
      bold: true,
      align: ReceiptAlign.center,
    ),
    ReceiptRule(),
    ReceiptRow('قهوة تركي', '55.00'),
    ReceiptRow('Iced Latte كبير', '85.00'),
    ReceiptRule(),
    ReceiptRow(
      'الإجمالي',
      '140.00 ج.م',
      size: 36,
      bold: true,
    ),
  ],
  paper: const Paper.mm80(rightToLeft: true),
);
```

<p align="center"><img src="https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/receipt-quick.png" alt="The receipt this code draws: Nile Café in Arabic, two coffees and a total" width="380"></p>

Turn it into a job and send it, whichever way the printer is connected:

```dart
final job = await Tillroll.job(receipt);

// USB
final printers = await Tillroll.listUsb();
await Tillroll.sendUsb(printers.first.id, job);

// Network
await Tillroll.sendNetwork('192.168.1.50', job);

// Bluetooth
final nearby = await Tillroll.listBluetooth();
await Tillroll.sendBluetooth(nearby.first.address, job);
```

On Android, ask with `requestUsbPermission` or `requestBluetoothPermission`
first. For Star printers, pass `language: PrinterLanguage.star` to `job`.

If a Bluetooth receipt printer is slow, `Tillroll.job(receipt, trim: true)`
leaves out the white to the right of the ink. The receipts we measured on 80 mm
paper came out 31% to 40% smaller in ESC/POS. It has not been tried on a real
printer yet, and some leave a gap after every image block, which this sends a few
more of, so try it on yours first.

## Arabic that comes out right

![Left: Arabic letters apart and in the wrong order. Right: the same receipt drawn by tillroll, joined and in order](https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/arabic.png)

Printers disagree about Arabic. Some have no Arabic letters; others print them
apart or in the wrong order. tillroll draws every line itself and sends a
picture, so a printer only has to print an image. Arabic and English can share
a line. (The left side is an illustration, not a photo of a print.)

Why it happens, and how to fix it yourself:
[Why Arabic prints broken on receipt printers](https://dev.to/completeglory/why-arabic-prints-broken-on-receipt-printers-and-how-to-fix-it-2786)
(also [on Medium](https://medium.com/@magddevf/why-arabic-prints-broken-on-receipt-printers-and-how-to-fix-it-7a6a0f42d137)).

![Photos of two real prints: an Arabic receipt with a QR code from a Star TSP100III, and an Arabic label from an Xprinter XP-246B](https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/printed.jpg)

Both were sent from a Mac by the Rust crates this plugin is built on. The label
printer's commands were written by hand: tillroll makes receipt jobs, not label
jobs. The plugin itself has since printed an Arabic receipt on the same Star,
over the network from a Mac, and a receipt and a photo as ASCII art over Wi-Fi
from an iPhone. See
[the printers tried](https://github.com/CompleteGlory/tillroll#printers-tried).

## What goes on a receipt

| Block | What it prints |
|---|---|
| `ReceiptText` | A line or paragraph, in any size, bold or aligned |
| `ReceiptRow` | A label and a value at opposite edges |
| `ReceiptBox` | Text in a frame, such as an order number |
| `ReceiptImage` | A logo: PNG, JPEG, WebP or GIF |
| `ReceiptTextPicture` | A photo as ASCII art, drawn with small letters |
| `ReceiptQr` | A QR code |
| `ReceiptRule`, `ReceiptGap` | A line across, or blank paper |

Use `Paper.mm80()`, `Paper.mm58()` or any width in dots. `toRgba()` on the drawn
receipt gives you a preview for the screen, and `openDrawerJob()` opens a cash
drawer plugged into the printer.

Already have ESC/POS bytes? Skip the drawing and send them: they are not
changed.

### Print a photo as ASCII art

![A photo of a person printed as ASCII art on a thermal receipt printer](https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/letters.jpg)

Printed on a Star TSP100III by an early version of this feature, from a photo with
its background cut out.

```dart
final receipt = await Tillroll.render([ReceiptTextPicture(photo)]);

// Or turn the image to ASCII text, for a screen or a file
final text = await Tillroll.textPicture(photo, columns: 96);
```

`photo` is the bytes of a PNG, JPEG, WebP or GIF. A plain background
is drawn lightly so a face stands out. A busy one, such as leaves or a crowd, is
printed as it is and can hide the subject, so cut it out first. Show the plain characters in a font whose
letters are all one width.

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
  `NSLocalNetworkUsageDescription` to `Info.plist`. The iPhone asks for local
  network access at the first network print; tillroll keeps
  trying for 30 seconds and prints once the person allows it. If they say no,
  printing fails with `unreachable` until they turn it on in Settings, under
  Privacy & Security, Local Network.
- **macOS:** add `NSBluetoothAlwaysUsageDescription` to `Info.plist`. If your
  app is sandboxed, turn on the `com.apple.security.device.usb`,
  `com.apple.security.device.serial`, `com.apple.security.device.bluetooth` and
  `com.apple.security.network.client` entitlements you need.
- **Windows:** nothing to add for most apps. If yours was made with an old
  Flutter and cannot find `tillroll_flutter.dll`, add this to
  `windows/CMakeLists.txt`, above the line `# Fully re-copy the assets
  directory`:

  ```cmake
  set(NATIVE_ASSETS_DIR "${PROJECT_BUILD_DIR}native_assets/windows/")
  install(DIRECTORY "${NATIVE_ASSETS_DIR}"
    DESTINATION "${INSTALL_BUNDLE_LIB_DIR}"
    COMPONENT Runtime)
  ```

- **Linux:** the user needs access to the printer, usually through the `lp`
  group (`dialout` for a serial printer).

## When a print fails

Every failure is a `TillrollException` with a `reason` you can act on:
`unplugged`, `permission`, `busy`, `timeout`, `unreachable`, `bluetoothOff` and
so on.

A failed job is **never sent again by itself**, because part of it may already
be on paper. Ask the person before printing it again.

A job that does not fail was **sent**, which is not proof that it printed. If
nothing comes out, try the other language first: the Star TSP100III we
tried printed nothing from ESC/POS, and needed `language: PrinterLanguage.star`.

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

## Support

tillroll is free. If it saves you time, you can
[buy me a coffee](https://buymeacoffee.com/magdkamal).

## Licence

MIT or Apache 2.0, as you prefer. The built in Cairo font has its own licence,
the SIL Open Font License.

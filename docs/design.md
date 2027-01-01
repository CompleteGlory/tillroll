# Design of tillroll

**Status**: in progress. The first versions are published early and say that few real printers have been tried.

## Where the work stands

- **Rust crates** (`crates/tillroll-usb`, `crates/tillroll`): written and tested.
- **Flutter plugin** (`flutter/`): written, with Dart tests.
- **Example app** (`flutter/example/`): run on a Mac, an iPhone simulator and an Android emulator. All three drew the Arabic receipt and sent identical bytes to a stand in network printer. `test_driver/app_test.dart` repeats this check.
- **Ready made files**: released as `native-v0.1.3` and pinned in the plugin. With Rust hidden, the example ran on a Mac and built for Android and iPhone. On GitHub, the example runs and prints to a stand in printer on Windows and Linux (Intel and ARM).
- **Real printers**: an Arabic receipt on a Star TSP100III over the network and an Arabic label on an Xprinter XP-246B over USB, both from a Mac with the Rust crates. The Flutter plugin (0.1.3, from pub.dev) has also printed an Arabic receipt on the Star, over the network from a Mac, and so has a photo as ASCII art.
- **Not done**: a real printer test for every other platform and connection (AC-8). On a real iPhone only network printing has been tried (iPhone 11, iOS 27): the first try failed with `unreachable` because the iPhone refuses local connections until the person allows them, and a later one printed. Since 0.1.6 the plugin keeps trying while the iPhone asks (it is not told that the question is up); in a fresh app, one tap and Allow printed the receipt. A photo from the phone also printed clearly as ASCII art.

## Summary

`tillroll` prints receipts over USB, network and Bluetooth, and draws them with correct Arabic. It has two Rust crates and a Flutter plugin on top.

Many Flutter packages reach desktop USB printers through the system print queue, which needs the printer installed first. Writing straight to the USB printer is the gap this package fills.

## Requirements

- As a Flutter developer, I want to print to a USB receipt printer without asking the shop to install it first.
- As a Flutter developer, I want one package for USB, network and Bluetooth printers, so that I do not combine three.
- As a developer in an Arabic market, I want names, prices and mixed text to print correctly.

**Acceptance criteria**:

- **AC-1**: `list` returns the USB printers connected now, and never fails because one source could not be read.
- **AC-2**: A saved printer id still finds its printer after a replug or restart.
- **AC-3**: Every failed print returns one clear reason. The package never sends a job again by itself.
- **AC-4**: Arabic, English and mixed lines print joined, in the right order and inside the paper, at 384 and 576 dots.
- **AC-5**: The same receipt, paper and fonts give the same bytes on every platform.
- **AC-6**: The code is not tied to any one app, and has no private dependency.
- **AC-7**: A new Flutter app can list printers and print an Arabic test receipt by following only the README, with no Rust installed.
- **AC-8**: Every platform and connection marked as supported has printed on at least one real printer.
- **AC-9**: A network job reaches a printer at a given address. Only connecting is tried again, never the data.
- **AC-10**: A Bluetooth job goes only to the printer that was asked for, even when another one is still connected.

## Main choices

| Topic | Choice | Why |
| --- | --- | --- |
| Shape | Two Rust crates and a Flutter plugin | Each part is useful alone, and Flutter developers can use all of it. |
| Licence | MIT or Apache 2.0, at the user's choice | The usual Rust pair. |
| Arabic | Draw text as an image | Printers' built in Arabic varies by model. |
| Fonts | The app supplies them. Cairo is an optional feature of the Rust crate, and the Flutter plugin turns it on. | Keeps the crate small by default. |
| Rust in Flutter | A build hook (`flutter/hook/build.dart`) | It works on every platform with no podspec. It downloads a ready made file, or builds with Rust when the app asks. |
| iOS | Network and Bluetooth, no USB | iOS has no general USB access for apps. |
| Network | An optional `network` feature of `tillroll` | It is small and needs only the standard library. |
| Bluetooth on Android | Our own Kotlin code | It can also connect to cheap portable printers that refuse a secure link. |
| Bluetooth on iOS, macOS and Windows | `print_bluetooth_thermal` underneath | It already works there. Our own code can follow later. |
| Finding network printers | Not in the first version | The app gives the address. |

## Data

The package stores nothing. The app saves the printer id as text.

| Type | Fields | Rules |
| --- | --- | --- |
| `UsbPrinter` | `id`, `name`, `needs_permission` | A snapshot, never kept open |
| `PrinterId` | platform, kind, vendor id, product id, serial, path hint | Text form starts with `usb1`. A later format gets a new tag. |
| `BluetoothPrinter` | `address`, `name` | Paired devices that look like printers. On iOS the address is an id made by that device, so it cannot be shared between devices. |
| `Paper` | width in dots, direction, default font | Width is limited to 64 to 4096 |
| `Receipt` | an ordered list of blocks | Text, Row (label and value), Rule, Gap, Box, Image, TextPicture, QR |
| `Bitmap` | width, rows, bytes | One bit per dot, 1 is black, leftmost dot is the high bit |

## Platform support planned for the first release

| Platform | USB printer class | USB serial | Network | Bluetooth | Needs |
| --- | --- | --- | --- | --- | --- |
| Windows | direct | COM port | yes | through the other plugin | Nothing for printer class. Vendor specific models still need their driver and then use the print queue. |
| macOS | direct | yes | yes | through the other plugin | USB, network and Bluetooth entitlements if the app is sandboxed, and a Bluetooth usage message |
| Linux | direct | yes | yes | no | For USB, the `lp` or `dialout` group, or a udev rule |
| Android | direct over OTG | yes | yes | Classic, own code | The USB prompt, the `BLUETOOTH_CONNECT` permission, and pairing in the system settings first |
| iOS | no | no | yes | through the other plugin | Usage messages for the local network and Bluetooth |

A row counts as supported only after a real print (AC-8).

## Rules the code keeps

1. The package sends the bytes it is given, unchanged.
2. A failed job is never repeated by the package. Part of it may already be on paper, and the caller decides.
3. Drawing uses only the fonts it is given, never system fonts, so output is the same everywhere.
4. The rules for finding a printer are the same in Rust and Kotlin. One shared list of test cases checks both.
5. No send ever blocks the screen. The plugin runs them all in the background.
6. A network send keeps reading while it writes. Star printers send status back, and the job stalls before printing if nobody reads it.
7. A network connection is tried up to 3 times. The data is written once.
8. One Bluetooth link is open at a time. Before writing, its address is compared with the one asked for, and a different printer is disconnected first.

One risk is kept on purpose: with two printers of the same model and no serial number, a replug can swap them. Strict mode refuses with `ambiguous` instead of guessing.

## Security

- It connects only to the printer address the app gives. There are no accounts, no saved data and no usage tracking.
- Network printing is not encrypted and has no sign in, because port 9100 has neither.
- Receipts can hold customer names, so errors and logs never include the content.
- Images come from the app and may be damaged. Decoding has a size limit and returns an error instead of crashing.
- The build hook downloads a ready made file over HTTPS and uses it only when its SHA-256 matches the one inside the plugin. A published plugin version cannot change, so its checksums cannot either. This does the job of a signature without a key to look after.

## Still to do

1. Print on more real printers and add them to the table in the README (AC-8).
2. Release new ready made files, so the example passes on Windows.

Text sent as printer commands, barcodes, printer status, network search and Bluetooth on Linux are left out of the first version.

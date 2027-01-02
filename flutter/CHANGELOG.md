## Unreleased

- Added: `Tillroll.job(receipt, trim: true)` makes a smaller print job for slow
  Bluetooth receipt printers, by leaving out the white to the right of the ink.
  It is off unless you ask for it: try it on your thermal printer first.
- The example app can pick a photo, or take one with a phone's camera, and print
  it as ASCII art on a receipt printer.

## 0.1.6

- Fixed: on an iPhone (iOS), the first print to a network receipt printer could
  fail with `unreachable` while the iPhone was still asking for local network
  access. It now keeps trying for 30 seconds and prints once the person allows
  it.

## 0.1.5

- Photos as ASCII art are clearer: faces stand out more, and a plain background
  is drawn lightly.

## 0.1.4

- Added: `ReceiptTextPicture` prints a photo as ASCII art, drawn with small
  letters, and `Tillroll.textPicture` turns an image to ASCII text.
- Fixed: on a Mac, the list of USB printers no longer shows Bluetooth speakers
  and earbuds.
- The example app can print on Star printers.

## 0.1.3

- Fixed: on Windows, a network print could wait for as long as the printer kept
  the connection open, even after the receipt was sent.
- A network connection cut in the middle of a large job is now noticed on
  Windows too.
- The example app now runs on Linux, and is checked on Windows and Linux.
- The README has photos of the first real prints, and help for when nothing
  comes out.

## 0.1.2

Topics and a clearer description, so the package is easier to find. The code is
unchanged.

## 0.1.1

A clearer README, with pictures. The code is unchanged.

## 0.1.0

First version: USB, network and Bluetooth printing, and drawing receipts with
correct Arabic. Few real printers have been tried so far.

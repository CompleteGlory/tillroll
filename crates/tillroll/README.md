# tillroll

> **Early version.** Few real printers have been tried. Try yours before you
> rely on it.

Draw a receipt as an image and turn it into a print job.

Receipt printers disagree about Arabic: some have no Arabic letters, others
print them unjoined or in the wrong order. This crate draws every line itself,
with joined letters and right to left order, so any printer that can print an
image prints it correctly.

```rust,ignore
use tillroll::{escpos, network, render, Block, Fonts, Paper, TextStyle};

let mut fonts = Fonts::cairo();
let blocks = [
    Block::text("مقهى النيل", TextStyle::new(40.0).bold().centered()),
    Block::Rule,
    Block::row("قهوة تركي", "55.00", TextStyle::new(29.0)),
    Block::qr("https://example.com"),
];
let drawn = render(&blocks, &Paper::mm80().rtl(), &mut fonts)?;
network::send("192.168.1.50", 9100, &escpos(&drawn.bitmap, true))?;
```

- Text, label and value rows, boxes, lines, pictures and QR codes.
- Photos as ASCII art, drawn with small letters,
  [as below](#print-a-photo-as-ascii-art).
- 80 mm and 58 mm paper, or any width in dots.
- ESC/POS and Star graphic commands, and the cash drawer.
- `drawn.missing` lists characters your fonts do not have.
- No system fonts, so a receipt looks the same everywhere.

| Feature | Adds |
|---|---|
| `cairo` | The Cairo font (Latin and Arabic), under the SIL Open Font License |
| `network` | Sending to a printer on port 9100, not encrypted |

For USB, use `tillroll-usb`.

## Print a photo as ASCII art

![A photo of a person printed as ASCII art on a thermal receipt printer](https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/letters.jpg)

Printed on a Star TSP100III by an early version of this feature, from a photo
with its background cut out.

```rust,ignore
use tillroll::{render, text_picture, Block, Fonts, Paper};

let photo = std::fs::read("photo.png")?;

// On a receipt
let drawn = render(&[Block::text_picture(photo.clone())], &Paper::mm80(), &mut Fonts::cairo())?;

// Or turn the image to ASCII text, 96 characters to a line
let text = text_picture(&photo, 96);
```

It takes a PNG, JPEG, WebP or GIF. A plain
background is drawn lightly so a face stands out. A busy one, such as leaves or a
crowd, is printed as it is and can hide the subject, so cut it out first.

## Choose the right commands

Most receipt printers take `escpos`. The Star TSP100 family takes `star`.

With the wrong one, sending still succeeds and nothing prints: a printer does
not say that it did not understand. `Ok` means the job was sent, not that it is
on paper.

## Smaller jobs for Bluetooth thermal printers

`escpos_trimmed` and `star_trimmed` leave out the white to the right of the ink,
so there is less to send to a slow Bluetooth receipt printer. The receipts we
measured on 80 mm paper came out 31% to 40% smaller in ESC/POS.

Try it on your printer first. It has not been tried on a real one yet, and some
printers leave a gap after every image block, which this sends a few more of.

## Printers tried

![Photos of two real prints: an Arabic receipt with a QR code from a Star TSP100III, and an Arabic label from an Xprinter XP-246B](https://raw.githubusercontent.com/CompleteGlory/tillroll/main/docs/images/printed.jpg)

| Printer | Connection | Commands | Result |
|---|---|---|---|
| Star TSP100III | Network, from a Mac | `star` | Printed an Arabic receipt |
| Xprinter XP-246B (labels) | USB, from a Mac | TSPL2, written by hand | Printed an Arabic label |

Licensed under MIT or Apache-2.0, as you prefer. Cairo has its own licence, in
`fonts/OFL.txt`.

# tillroll

> **Not yet tested on real printers.** This is an early version. Try it with
> your own printer before you rely on it.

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
- 80 mm and 58 mm paper, or any width in dots.
- ESC/POS and Star graphic commands, and the cash drawer.
- `drawn.missing` lists characters your fonts do not have.
- No system fonts, so a receipt looks the same everywhere.

| Feature | Adds |
|---|---|
| `cairo` | The Cairo font (Latin and Arabic), under the SIL Open Font License |
| `network` | Sending to a printer on port 9100, not encrypted |

For USB, use `tillroll-usb`.

Licensed under MIT or Apache-2.0, as you prefer. Cairo has its own licence, in
`fonts/OFL.txt`.

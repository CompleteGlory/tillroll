# Changelog

## Unreleased

- Added: `escpos_trimmed` and `star_trimmed` make a smaller print job for slow
  links such as Bluetooth, by leaving out the white to the right of the ink. Try
  them on your thermal printer first. `escpos` and `star` send what they did.

## 0.1.3

- Photos as ASCII art are clearer: eyes, glasses and other fine lines are drawn
  darker, and a plain background is drawn lightly. A busy background and a
  picture already cut out keep their tones.

## 0.1.2

- Added: `Block::TextPicture` prints a photo drawn with small letters, and
  `text_picture` gives it as plain characters.
- Corrected the oldest Rust stated, from 1.88 to 1.89: the drawing library needs
  it.

## 0.1.1

- Fixed: on Windows, `network::send` could wait for as long as the printer kept
  the connection open.
- A large job is handed over in small pieces, so a connection cut in the middle
  is noticed on Windows too.
- Printed on a first real receipt printer, a Star TSP100III.

## 0.1.0

- First version.

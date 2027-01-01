import 'dart:typed_data';

/// The paper a receipt is drawn for.
class Paper {
  /// [width] is the printable width in dots, between 64 and 4,096.
  const Paper(this.width, {this.rightToLeft = false, this.font});

  /// 80 mm paper: 576 dots.
  const Paper.mm80({this.rightToLeft = false, this.font}) : width = 576;

  /// 58 mm paper: 384 dots.
  const Paper.mm58({this.rightToLeft = false, this.font}) : width = 384;

  final int width;

  /// Whether the paper is read from the right. It decides where labels stand,
  /// whatever language each word is in.
  final bool rightToLeft;

  /// Font family, or null for the first loaded font.
  final String? font;
}

enum ReceiptAlign {
  /// The side reading starts on.
  start,

  /// Every line centred.
  center,

  /// The lines centred together as one block.
  centerBlock,

  /// The side reading ends on.
  end,
}

/// One piece of a receipt, printed under the one before it. Sizes and gaps are
/// in dots on 80 mm paper and shrink on narrower paper.
sealed class ReceiptBlock {
  const ReceiptBlock();
}

/// A line or paragraph.
class ReceiptText extends ReceiptBlock {
  const ReceiptText(
    this.text, {
    this.size = 29,
    this.bold = false,
    this.align = ReceiptAlign.start,
    this.indent = 0,
  });

  final String text;
  final double size;
  final bool bold;
  final ReceiptAlign align;
  final int indent;
}

/// A label where reading starts and a value at the other edge.
class ReceiptRow extends ReceiptBlock {
  const ReceiptRow(
    this.label,
    this.value, {
    this.size = 29,
    this.bold = false,
    this.indent = 0,
  });

  final String label;
  final String value;
  final double size;
  final bool bold;
  final int indent;
}

/// A thin line across the paper.
class ReceiptRule extends ReceiptBlock {
  const ReceiptRule();
}

/// Blank paper.
class ReceiptGap extends ReceiptBlock {
  const ReceiptGap(this.dots);

  final int dots;
}

/// Centred text in a frame, such as an order number.
class ReceiptBox extends ReceiptBlock {
  const ReceiptBox(this.text, {this.size = 64, this.bold = true});

  final String text;
  final double size;
  final bool bold;
}

/// A PNG, JPEG, WebP or GIF, printed in solid black, never wider than the
/// paper.
class ReceiptImage extends ReceiptBlock {
  const ReceiptImage(this.file, {this.maxWidth = 544, this.maxHeight = 216});

  /// The file's bytes.
  final Uint8List file;
  final int maxWidth;
  final int maxHeight;
}

/// A picture as ASCII art, drawn with small letters, as wide as the paper
/// allows. Made for photos: clear parts stay blank, so cut the background out first.
class ReceiptTextPicture extends ReceiptBlock {
  const ReceiptTextPicture(this.file, {this.letter = 1, this.maxHeight = 1600});

  /// The bytes of a PNG, JPEG, WebP or GIF.
  final Uint8List file;

  /// 1 is the smallest letter and the clearest picture, 4 by 7 dots; 2 doubles
  /// it, and so on up to 8. Not scaled to the paper.
  final int letter;

  /// The picture gets narrower to fit.
  final int maxHeight;
}

/// A QR code with [module] dots to each square, less if it would not fit.
class ReceiptQr extends ReceiptBlock {
  const ReceiptQr(this.text, {this.module = 6});

  final String text;
  final int module;
}

/// A drawn receipt.
class ReceiptImageData {
  const ReceiptImageData({
    required this.width,
    required this.height,
    required this.bits,
    this.missing = const [],
  });

  final int width;
  final int height;

  /// Packed rows, one bit a dot: 1 is black, the leftmost dot is the high bit.
  final Uint8List bits;

  /// Characters no loaded font has. They print as empty boxes.
  final List<String> missing;

  /// The picture as RGBA, for showing a preview with `decodeImageFromPixels`.
  Uint8List toRgba() {
    final out = Uint8List(width * height * 4);
    final row = (width + 7) >> 3;
    var at = 0;
    for (var y = 0; y < height; y++) {
      for (var x = 0; x < width; x++) {
        final black = bits[y * row + (x >> 3)] & (0x80 >> (x & 7)) != 0;
        out[at] = out[at + 1] = out[at + 2] = black ? 0 : 255;
        out[at + 3] = 255;
        at += 4;
      }
    }
    return out;
  }
}

/// The commands a printer understands.
enum PrinterLanguage {
  /// Epson and nearly every other receipt printer.
  escPos,

  /// Star's own graphic mode (the TSP100 family).
  star,
}

import 'dart:typed_data';

import 'bluetooth.dart';
import 'failure.dart';
import 'jobs.dart';
import 'local_network.dart';
import 'native.dart';
import 'native/api.dart' as native;
import 'receipt.dart';
import 'usb.dart';

export 'bluetooth.dart' show BluetoothPrinter;
export 'usb.dart' show UsbPrinter;

/// Draw receipts and send them to printers.
///
/// Every call that fails throws a [TillrollException]. Nothing blocks the
/// screen, and jobs for one printer wait for each other.
abstract final class Tillroll {
  static final _jobs = JobQueue();
  static final _usb = platformUsb();
  static final _bluetooth = BluetoothLink(platformBluetooth());
  static final _localNetwork = LocalNetworkAccess();
  static Future<native.FontSet>? _fonts;

  // Drawing

  /// Use these TTF or OTF files in place of the built in Cairo. The first is
  /// the default; a letter it lacks is looked for in the others.
  static Future<void> loadFonts(List<Uint8List> files) async {
    if (files.isEmpty) {
      throw const TillrollException(TillrollReason.badFont, 'no font given');
    }
    final loaded = await callNative(() => native.loadFonts(files: files));
    _fonts = Future.value(loaded);
  }

  /// Draw a receipt.
  static Future<ReceiptImageData> render(
    List<ReceiptBlock> blocks, {
    Paper paper = const Paper.mm80(),
  }) async {
    final fonts = await (_fonts ??= callNative(
      () => native.loadFonts(files: const []),
    ));
    final drawn = await callNative(
      () => native.draw(
        blocks: [for (final block in blocks) blockData(block)],
        width: paper.width.clamp(64, 4096),
        rtl: paper.rightToLeft,
        font: paper.font,
        fonts: fonts,
      ),
    );
    return ReceiptImageData(
      width: drawn.width,
      height: drawn.height,
      bits: drawn.bytes,
      missing: drawn.missing,
    );
  }

  /// Turn a PNG, JPEG, WebP or GIF into ASCII art: lines of plain characters,
  /// [columns] wide (held between 8 and 1,024).
  ///
  /// Show it in a font whose letters are all one width. Clear parts stay
  /// blank, so cut the background out for the clearest result. To print one,
  /// use [ReceiptTextPicture].
  static Future<String> textPicture(Uint8List file, {int columns = 96}) =>
      callNative(
        () => native.textPicture(file: file, columns: columns.clamp(8, 1024)),
      );

  /// The bytes that print [image]. [cut] cuts the paper after it; a Star
  /// printer always cuts.
  ///
  /// [trim] leaves out the white to the right of the ink, so a slow Bluetooth
  /// printer has less to receive. Try it on the printer first: some leave a gap
  /// after every image block, and this sends a few more of them.
  static Future<Uint8List> job(
    ReceiptImageData image, {
    PrinterLanguage language = PrinterLanguage.escPos,
    bool cut = true,
    bool trim = false,
  }) => callNative(
    () => native.job(
      width: image.width,
      bytes: image.bits,
      star: language == PrinterLanguage.star,
      cut: cut,
      trim: trim,
    ),
  );

  /// The bytes that open a cash drawer plugged into the printer.
  static Future<Uint8List> openDrawerJob({
    PrinterLanguage language = PrinterLanguage.escPos,
  }) => callNative(
    () async => native.drawer(star: language == PrinterLanguage.star),
  );

  // USB

  /// The USB printers connected now. Always empty on iOS.
  static Future<List<UsbPrinter>> listUsb() => _usb.list();

  /// On Android, ask the user to allow the printer. True when allowed, and
  /// always on systems that do not ask.
  static Future<bool> requestUsbPermission(String id) =>
      _usb.requestPermission(id);

  /// Send [bytes], unchanged, to the USB printer saved as [id].
  ///
  /// [baud] is the speed of a serial printer (9600 when null). A printer that
  /// moved to another port and has no serial number is taken to be the first
  /// one of its model; [strict] refuses instead when that is a guess.
  static Future<void> sendUsb(
    String id,
    Uint8List bytes, {
    int? baud,
    bool strict = false,
  }) => _jobs.run(
    'usb $id',
    () => _usb.send(id, bytes, baud: baud, strict: strict),
  );

  // Network

  /// Send [bytes], unchanged, to the printer at [host].
  ///
  /// The connection is not encrypted: use it only on a network you trust.
  ///
  /// The first time on an iPhone, the system asks the person to allow local
  /// network access. This keeps trying for up to 30 seconds while they answer.
  static Future<void> sendNetwork(
    String host,
    Uint8List bytes, {
    int port = 9100,
  }) {
    if (port < 1 || port > 65535) {
      throw ArgumentError.value(port, 'port', 'must be from 1 to 65535');
    }
    return _jobs.run(
      'net $host:$port',
      () => _localNetwork.send(
        () => callNative(
          () => native.networkSend(host: host, port: port, bytes: bytes),
        ),
      ),
    );
  }

  // Bluetooth

  /// Ask the user to allow Bluetooth. True when allowed.
  static Future<bool> requestBluetoothPermission() =>
      _bluetooth.requestPermission();

  /// Bluetooth printers this device can use: paired ones on Android, nearby
  /// ones elsewhere (this takes a few seconds).
  static Future<List<BluetoothPrinter>> listBluetooth() =>
      _jobs.run('bluetooth', _bluetooth.list);

  /// Send [bytes], unchanged, to the Bluetooth printer at [address]. The link
  /// stays open for the next receipt.
  static Future<void> sendBluetooth(String address, Uint8List bytes) =>
      _jobs.run('bluetooth', () => _bluetooth.send(address, bytes));

  /// Close the open Bluetooth link, if any, so another device can print.
  static Future<void> disconnectBluetooth() =>
      _jobs.run('bluetooth', _bluetooth.disconnect);
}

/// [block] in the form Rust takes. Numbers are held to what it can store.
native.BlockData blockData(ReceiptBlock block) {
  int dots(int value) => value.clamp(0, 65535);
  native.BlockData data(
    native.BlockKind kind, {
    String text = '',
    String value = '',
    double size = 0,
    bool bold = false,
    ReceiptAlign align = ReceiptAlign.start,
    int indent = 0,
    Uint8List? file,
    int a = 0,
    int b = 0,
  }) => native.BlockData(
    kind: kind,
    text: text,
    value: value,
    size: size,
    bold: bold,
    side: switch (align) {
      ReceiptAlign.start => native.Side.start,
      ReceiptAlign.center => native.Side.center,
      ReceiptAlign.centerBlock => native.Side.centerBlock,
      ReceiptAlign.end => native.Side.end,
    },
    indent: dots(indent),
    file: file ?? Uint8List(0),
    a: dots(a),
    b: dots(b),
  );
  return switch (block) {
    ReceiptText b => data(
      native.BlockKind.text,
      text: b.text,
      size: b.size,
      bold: b.bold,
      align: b.align,
      indent: b.indent,
    ),
    ReceiptRow b => data(
      native.BlockKind.row,
      text: b.label,
      value: b.value,
      size: b.size,
      bold: b.bold,
      indent: b.indent,
    ),
    ReceiptRule _ => data(native.BlockKind.rule),
    ReceiptGap b => data(native.BlockKind.gap, a: b.dots),
    ReceiptBox b => data(
      native.BlockKind.boxed,
      text: b.text,
      size: b.size,
      bold: b.bold,
    ),
    ReceiptImage b => data(
      native.BlockKind.image,
      file: b.file,
      a: b.maxWidth,
      b: b.maxHeight,
    ),
    ReceiptTextPicture b => data(
      native.BlockKind.textPicture,
      file: b.file,
      a: b.letter,
      b: b.maxHeight,
    ),
    ReceiptQr b => data(native.BlockKind.qr, text: b.text, b: b.module),
  };
}

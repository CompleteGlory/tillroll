import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/native/api.dart' as native;
import 'package:tillroll/src/tillroll.dart' show blockData;
import 'package:tillroll/tillroll.dart';

void main() {
  test('a preview shows black dots as black', () {
    // Nine dots wide, so each row is two bytes: the first and last are black.
    final image = ReceiptImageData(
      width: 9,
      height: 1,
      bits: Uint8List.fromList([0x80, 0x80]),
    );
    final rgba = image.toRgba();
    expect(rgba, hasLength(9 * 4));
    expect(rgba.sublist(0, 4), [0, 0, 0, 255]);
    expect(rgba.sublist(4, 8), [255, 255, 255, 255]);
    expect(rgba.sublist(32, 36), [0, 0, 0, 255]);
  });

  test('blocks reach Rust with their fields', () {
    final row = blockData(
      const ReceiptRow('Tea', '20.00', size: 24, bold: true, indent: 8),
    );
    expect(row.kind, native.BlockKind.row);
    expect((row.text, row.value), ('Tea', '20.00'));
    expect((row.size, row.bold, row.indent), (24, true, 8));

    final centred = blockData(
      const ReceiptText('x', align: ReceiptAlign.centerBlock),
    );
    expect(centred.side, native.Side.centerBlock);
    expect(blockData(const ReceiptQr('x', module: 4)).b, 4);
  });

  test('a text picture reaches Rust with its size', () {
    final file = Uint8List.fromList([1, 2]);
    final plain = blockData(ReceiptTextPicture(file));
    expect(plain.kind, native.BlockKind.textPicture);
    expect((plain.file, plain.a, plain.b), (file, 1, 1600));
    final big = blockData(ReceiptTextPicture(file, letter: 2, maxHeight: 400));
    expect((big.a, big.b), (2, 400));
  });

  test('numbers too big for Rust are held to its limit', () {
    expect(blockData(const ReceiptGap(-5)).a, 0);
    expect(blockData(const ReceiptGap(1000000)).a, 65535);
  });

  test('a network port must be a real one', () {
    expect(
      () => Tillroll.sendNetwork('printer', Uint8List(0), port: 0),
      throwsArgumentError,
    );
  });
}

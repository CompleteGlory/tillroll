import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/bluetooth.dart';
import 'package:tillroll/src/usb.dart';
import 'package:tillroll/tillroll.dart';

/// What the Android code is asked, and how its answers are read.
void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
  const usb = MethodChannel('dev.tillroll/usb');
  const bluetooth = MethodChannel('dev.tillroll/bluetooth');
  final asked = <MethodCall>[];
  Object? Function(MethodCall)? answer;

  setUp(() {
    asked.clear();
    answer = null;
    for (final channel in [usb, bluetooth]) {
      messenger.setMockMethodCallHandler(channel, (call) async {
        asked.add(call);
        return answer?.call(call);
      });
    }
  });

  tearDown(() {
    messenger
      ..setMockMethodCallHandler(usb, null)
      ..setMockMethodCallHandler(bluetooth, null);
  });

  test('reads the USB printers', () async {
    answer = (_) => [
      {
        'id': 'usb1;android;printer;0483;5743;;/dev/bus/usb/001/002',
        'name': 'Receipt printer',
        'serial': false,
        'needsPermission': true,
      },
    ];
    final printer = (await const AndroidUsb().list()).single;
    expect(printer.name, 'Receipt printer');
    expect(printer.isSerial, isFalse);
    expect(printer.needsPermission, isTrue);
  });

  test('sends the job unchanged with its options', () async {
    final job = Uint8List.fromList([0x1b, 0x40, 0xff]);
    await const AndroidUsb().send('id', job, baud: 19200, strict: true);
    expect(asked.single.method, 'write');
    expect(asked.single.arguments, {
      'id': 'id',
      'bytes': job,
      'baud': 19200,
      'strict': true,
    });
  });

  for (final reason in TillrollReason.values) {
    test('passes on the reason ${reason.code}', () async {
      answer = (_) => throw PlatformException(code: reason.code, message: 'm');
      await expectLater(
        const AndroidUsb().send('id', Uint8List(1), strict: false),
        throwsA(
          isA<TillrollException>()
              .having((e) => e.reason, 'reason', reason)
              .having((e) => e.detail, 'detail', 'm'),
        ),
      );
    });
  }

  test('an unknown reason reads as io', () {
    expect(TillrollReason.of('something new'), TillrollReason.io);
  });

  test('reads the Bluetooth printers', () async {
    answer = (_) => [
      {'address': '00:11', 'name': 'Printer'},
    ];
    final printer = (await const AndroidBluetooth().list()).single;
    expect((printer.address, printer.name), ('00:11', 'Printer'));
  });
}

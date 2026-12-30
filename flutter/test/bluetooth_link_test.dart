import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/bluetooth.dart';
import 'package:tillroll/tillroll.dart';

class FakeBluetooth implements BluetoothBackend {
  bool on = true;
  bool reachable = true;
  bool takesJobs = true;
  Object? writeError;
  String? linked;
  final calls = <String>[];

  @override
  Future<bool> isOn() async => on;

  @override
  Future<List<BluetoothPrinter>> list() async => const [
    BluetoothPrinter(address: 'A', name: 'Printer A'),
  ];

  @override
  Future<bool> requestPermission() async => true;

  @override
  Future<bool> isConnected() async => linked != null;

  @override
  Future<bool> connect(String address) async {
    calls.add('connect $address');
    if (reachable) linked = address;
    return reachable;
  }

  @override
  Future<bool> write(Uint8List bytes) async {
    calls.add('write to $linked');
    if (writeError case final error?) throw error;
    return takesJobs;
  }

  @override
  Future<void> disconnect() async {
    calls.add('disconnect');
    linked = null;
  }
}

Matcher failsWith(TillrollReason reason) =>
    throwsA(isA<TillrollException>().having((e) => e.reason, 'reason', reason));

void main() {
  late FakeBluetooth fake;
  late BluetoothLink link;
  final job = Uint8List.fromList([1, 2, 3]);

  setUp(() {
    fake = FakeBluetooth();
    link = BluetoothLink(fake);
  });

  test('keeps the link open for the next receipt', () async {
    await link.send('A', job);
    await link.send('A', job);
    expect(fake.calls, ['disconnect', 'connect A', 'write to A', 'write to A']);
  });

  test('never prints to a printer other than the one asked for', () async {
    await link.send('A', job);
    fake.calls.clear();
    await link.send('B', job);
    expect(fake.calls, ['disconnect', 'connect B', 'write to B']);
  });

  test('drops a link it did not make before printing', () async {
    fake.linked = 'someone else';
    await link.send('A', job);
    expect(fake.calls, ['disconnect', 'connect A', 'write to A']);
  });

  test('connects again after the printer went away', () async {
    await link.send('A', job);
    fake
      ..linked = null
      ..calls.clear();
    await link.send('A', job);
    expect(fake.calls, ['disconnect', 'connect A', 'write to A']);
  });

  test('a failed job is sent once, then the link is dropped', () async {
    fake.takesJobs = false;
    await expectLater(link.send('A', job), failsWith(TillrollReason.io));
    expect(fake.calls, ['disconnect', 'connect A', 'write to A', 'disconnect']);
  });

  test('an error while writing also drops the link', () async {
    fake.writeError = const TillrollException(TillrollReason.timeout);
    await expectLater(link.send('A', job), failsWith(TillrollReason.timeout));
    expect(fake.calls.last, 'disconnect');
    expect(fake.calls.where((c) => c.startsWith('write')), hasLength(1));
  });

  test('says when the printer does not answer', () async {
    fake.reachable = false;
    await expectLater(
      link.send('A', job),
      failsWith(TillrollReason.unreachable),
    );
    expect(fake.calls, isNot(contains(startsWith('write'))));
  });

  test('says when Bluetooth is off', () async {
    fake.on = false;
    await expectLater(
      link.send('A', job),
      failsWith(TillrollReason.bluetoothOff),
    );
    await expectLater(link.list(), failsWith(TillrollReason.bluetoothOff));
    expect(fake.calls, isEmpty);
  });

  test('says when the platform has no Bluetooth printing', () async {
    final none = BluetoothLink(null);
    await expectLater(
      none.send('A', job),
      failsWith(TillrollReason.unsupported),
    );
    expect(await none.requestPermission(), isFalse);
    await none.disconnect();
  });

  test('lists likely printers, or everything when none looks like one', () {
    const printer = BluetoothPrinter(address: '1', name: 'Thermal-58');
    const headset = BluetoothPrinter(address: '2', name: 'Headset');
    expect(PluginBluetooth.likely([headset, printer]), [printer]);
    expect(PluginBluetooth.likely([headset]), [headset]);
  });
}

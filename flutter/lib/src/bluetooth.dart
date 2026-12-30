import 'dart:async';
import 'dart:io' show Platform;

import 'package:flutter/services.dart';
import 'package:print_bluetooth_thermal/print_bluetooth_thermal.dart';

import 'failure.dart';
import 'usb.dart' show guardChannel;

/// A Bluetooth printer that can be printed to.
class BluetoothPrinter {
  const BluetoothPrinter({required this.address, required this.name});

  /// What to save and send to. On iOS and macOS this device made it up, so it
  /// means nothing on another one.
  final String address;
  final String name;
}

/// One platform's way of reaching Bluetooth printers.
abstract interface class BluetoothBackend {
  Future<bool> isOn();
  Future<List<BluetoothPrinter>> list();
  Future<bool> requestPermission();
  Future<bool> isConnected();
  Future<bool> connect(String address);
  Future<bool> write(Uint8List bytes);
  Future<void> disconnect();
}

BluetoothBackend? platformBluetooth() {
  if (Platform.isAndroid) return const AndroidBluetooth();
  if (Platform.isIOS || Platform.isMacOS || Platform.isWindows) {
    return const PluginBluetooth();
  }
  return null;
}

/// The one open link, and the rule that a job only goes to the printer it was
/// meant for.
class BluetoothLink {
  BluetoothLink(this._backend);

  final BluetoothBackend? _backend;

  /// The printer the open link goes to, as far as this package knows.
  String? _linked;

  BluetoothBackend get _available =>
      _backend ?? (throw const TillrollException(TillrollReason.unsupported));

  Future<BluetoothBackend> _on() async {
    final backend = _available;
    if (!await backend.isOn()) {
      throw const TillrollException(TillrollReason.bluetoothOff);
    }
    return backend;
  }

  Future<List<BluetoothPrinter>> list() async => (await _on()).list();

  Future<bool> requestPermission() async =>
      await _backend?.requestPermission() ?? false;

  Future<void> send(String address, Uint8List bytes) async {
    final backend = await _on();
    if (_linked != address || !await backend.isConnected()) {
      // Drop whatever is open, even a link this package did not make.
      await _drop(backend);
      if (!await backend.connect(address)) {
        await _drop(backend);
        throw const TillrollException(TillrollReason.unreachable);
      }
      _linked = address;
    }
    var written = false;
    try {
      written = await backend.write(bytes);
    } finally {
      // A broken link may still look open: start fresh next time.
      if (!written) await _drop(backend);
    }
    if (!written) {
      throw const TillrollException(
        TillrollReason.io,
        'the printer did not take the whole job',
      );
    }
  }

  Future<void> disconnect() async {
    final backend = _backend;
    if (backend != null) await _drop(backend);
  }

  Future<void> _drop(BluetoothBackend backend) async {
    _linked = null;
    try {
      await backend.disconnect();
    } on Object {
      // Nothing was open, or it is already gone.
    }
  }
}

/// This plugin's own Kotlin code (Bluetooth Classic).
class AndroidBluetooth implements BluetoothBackend {
  const AndroidBluetooth();

  static const _channel = MethodChannel('dev.tillroll/bluetooth');

  @override
  Future<bool> isOn() async =>
      await guardChannel(() => _channel.invokeMethod<bool>('isOn')) ?? false;

  @override
  Future<List<BluetoothPrinter>> list() async {
    final found = await guardChannel(
      () => _channel.invokeListMethod<Map<Object?, Object?>>('list'),
    );
    return [
      for (final printer in found ?? const <Map<Object?, Object?>>[])
        BluetoothPrinter(
          address: printer['address']! as String,
          name: printer['name']! as String,
        ),
    ];
  }

  @override
  Future<bool> requestPermission() async =>
      await guardChannel(
        () => _channel.invokeMethod<bool>('requestPermission'),
      ) ??
      false;

  @override
  Future<bool> isConnected() async =>
      await guardChannel(() => _channel.invokeMethod<bool>('isConnected')) ??
      false;

  @override
  Future<bool> connect(String address) async =>
      await guardChannel(
        () => _channel.invokeMethod<bool>('connect', {'address': address}),
      ) ??
      false;

  @override
  Future<bool> write(Uint8List bytes) async =>
      await guardChannel(
        () => _channel.invokeMethod<bool>('write', {'bytes': bytes}),
      ) ??
      false;

  @override
  Future<void> disconnect() =>
      guardChannel(() => _channel.invokeMethod<void>('disconnect'));
}

/// `print_bluetooth_thermal`, for iOS, macOS and Windows (Bluetooth LE).
class PluginBluetooth implements BluetoothBackend {
  const PluginBluetooth();

  /// Words in the names of receipt printers, as there is no device type here.
  static const nameHints = [
    'print', 'pos', 'receipt', 'thermal', 'xp-', 'p300', 'p323', 'rpp', //
    'mpt', 'mtp', 'ppt', 'spp-r', 'bixolon', 'goojprt', 'zjiang', 'sunmi',
    'btp', 'znt', 'esc/pos',
  ];

  static const _chunk = 4096;

  /// The printers among [found], or all of them when no name looks like one:
  /// better a stray device than a hidden printer.
  static List<BluetoothPrinter> likely(List<BluetoothPrinter> found) {
    final printers = [
      for (final device in found)
        if (nameHints.any(device.name.toLowerCase().contains)) device,
    ];
    return printers.isEmpty ? found : printers;
  }

  @override
  Future<bool> isOn() async {
    // Apple's Bluetooth starts on the first question and answers "off" until
    // it is ready.
    for (var tries = 0; tries < 10; tries++) {
      if (await PrintBluetoothThermal.bluetoothEnabled) return true;
      await Future<void>.delayed(const Duration(milliseconds: 200));
    }
    return false;
  }

  @override
  Future<List<BluetoothPrinter>> list() async => likely([
    for (final device in await PrintBluetoothThermal.pairedBluetooths)
      BluetoothPrinter(
        address: device.macAdress,
        name: device.name.isEmpty ? device.macAdress : device.name,
      ),
  ]);

  /// Apple asks by itself on first use; Windows does not ask.
  @override
  Future<bool> requestPermission() async {
    await isOn();
    return PrintBluetoothThermal.isPermissionBluetoothGranted;
  }

  @override
  Future<bool> isConnected() => PrintBluetoothThermal.connectionStatus;

  @override
  Future<bool> connect(String address) async {
    if (!await PrintBluetoothThermal.connect(macPrinterAddress: address)) {
      return false;
    }
    if (!Platform.isWindows) {
      // It answers before it has found where to write; writing at once fails.
      await Future<void>.delayed(const Duration(milliseconds: 1500));
    }
    return true;
  }

  @override
  Future<bool> write(Uint8List bytes) async {
    for (var at = 0; at < bytes.length; at += _chunk) {
      final end = at + _chunk < bytes.length ? at + _chunk : bytes.length;
      if (!await PrintBluetoothThermal.writeBytes(bytes.sublist(at, end))) {
        return false;
      }
    }
    return true;
  }

  @override
  Future<void> disconnect() async {
    if (await isConnected()) await PrintBluetoothThermal.disconnect;
  }
}

import 'dart:io' show Platform;

import 'package:flutter/services.dart';

import 'failure.dart';
import 'native.dart';
import 'native/api.dart' as native;

/// A USB printer connected now.
class UsbPrinter {
  const UsbPrinter({
    required this.id,
    required this.name,
    required this.isSerial,
    required this.needsPermission,
  });

  /// What to save and send to. It finds the printer again after a replug.
  final String id;
  final String name;

  /// Reached as a serial port, so its speed may need setting.
  final bool isSerial;

  /// The system will refuse a print now. On Android ask with
  /// `Tillroll.requestUsbPermission`; on Linux the user needs access to the
  /// device (the `lp` or `dialout` group).
  final bool needsPermission;
}

/// One platform's way of reaching USB printers.
abstract interface class UsbBackend {
  Future<List<UsbPrinter>> list();
  Future<bool> requestPermission(String id);
  Future<void> send(
    String id,
    Uint8List bytes, {
    int? baud,
    required bool strict,
  });
}

UsbBackend platformUsb() {
  if (Platform.isAndroid) return const AndroidUsb();
  if (Platform.isWindows || Platform.isMacOS || Platform.isLinux) {
    return const DesktopUsb();
  }
  return const NoUsb();
}

/// Turn a channel's error codes into a [TillrollException].
Future<T?> guardChannel<T>(Future<T?> Function() call) async {
  try {
    return await call();
  } on PlatformException catch (e) {
    throw TillrollException(TillrollReason.of(e.code), e.message ?? '');
  }
}

/// This plugin's own Kotlin code.
class AndroidUsb implements UsbBackend {
  const AndroidUsb();

  static const _channel = MethodChannel('dev.tillroll/usb');

  @override
  Future<List<UsbPrinter>> list() async {
    final found = await guardChannel(
      () => _channel.invokeListMethod<Map<Object?, Object?>>('list'),
    );
    return [
      for (final printer in found ?? const <Map<Object?, Object?>>[])
        UsbPrinter(
          id: printer['id']! as String,
          name: printer['name']! as String,
          isSerial: printer['serial']! as bool,
          needsPermission: printer['needsPermission']! as bool,
        ),
    ];
  }

  @override
  Future<bool> requestPermission(String id) async =>
      await guardChannel(
        () => _channel.invokeMethod<bool>('requestPermission', {'id': id}),
      ) ??
      false;

  @override
  Future<void> send(
    String id,
    Uint8List bytes, {
    int? baud,
    required bool strict,
  }) => guardChannel(
    () => _channel.invokeMethod<void>('write', {
      'id': id,
      'bytes': bytes,
      'baud': baud,
      'strict': strict,
    }),
  );
}

/// The Rust crate.
class DesktopUsb implements UsbBackend {
  const DesktopUsb();

  @override
  Future<List<UsbPrinter>> list() async {
    final found = await callNative(native.usbList);
    return [
      for (final printer in found)
        UsbPrinter(
          id: printer.id,
          name: printer.name,
          isSerial: printer.serial,
          needsPermission: printer.needsPermission,
        ),
    ];
  }

  /// These systems have no question to ask.
  @override
  Future<bool> requestPermission(String id) async => true;

  @override
  Future<void> send(
    String id,
    Uint8List bytes, {
    int? baud,
    required bool strict,
  }) => callNative(
    () => native.usbSend(id: id, bytes: bytes, baud: baud, strict: strict),
  );
}

/// iOS: apps cannot use USB printers.
class NoUsb implements UsbBackend {
  const NoUsb();

  @override
  Future<List<UsbPrinter>> list() async => const [];

  @override
  Future<bool> requestPermission(String id) async => false;

  @override
  Future<void> send(
    String id,
    Uint8List bytes, {
    int? baud,
    required bool strict,
  }) async => throw const TillrollException(TillrollReason.unsupported);
}

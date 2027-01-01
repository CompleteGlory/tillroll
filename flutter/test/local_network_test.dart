import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/local_network.dart';
import 'package:tillroll/tillroll.dart';

const _refused = TillrollException(
  TillrollReason.unreachable,
  'the printer could not be reached: No route to host (os error 65)',
);

void main() {
  setUp(() => debugDefaultTargetPlatformOverride = TargetPlatform.iOS);
  tearDown(() => debugDefaultTargetPlatformOverride = null);

  LocalNetworkAccess access({
    Duration patience = const Duration(seconds: 30),
    bool Function()? inFront,
  }) => LocalNetworkAccess(
    pause: Duration.zero,
    patience: patience,
    inFront: inFront ?? () => true,
  );

  /// Sends with [fails] failures first. Gives the number of tries and how it
  /// ended.
  Future<(int, TillrollReason?)> send(
    LocalNetworkAccess access, {
    required int fails,
    TillrollException failure = _refused,
  }) async {
    var tries = 0;
    try {
      await access.send(() async {
        if (++tries <= fails) throw failure;
      });
      return (tries, null);
    } on TillrollException catch (e) {
      return (tries, e.reason);
    }
  }

  const unreachable = TillrollReason.unreachable;

  test('a print that works is sent once', () async {
    expect(await send(access(), fails: 0), (1, null));
  });

  test('keeps trying until the person allows it, then prints once', () async {
    expect(await send(access(), fails: 8), (9, null));
  });

  test('a no fails as unreachable, and the next print does not wait', () async {
    final phone = access(patience: Duration.zero);
    expect(await send(phone, fails: 99), (1, unreachable));
    expect(await send(phone, fails: 99), (1, unreachable));
    expect(await send(phone, fails: 0), (1, null));
  });

  test('does not wait once a print has worked', () async {
    final phone = access();
    await send(phone, fails: 0);
    expect(await send(phone, fails: 1), (1, unreachable));
  });

  test('a printer that is off fails without more tries', () async {
    for (final why in ['connection timed out', 'Host is down (os error 64)']) {
      final failure = TillrollException(unreachable, why);
      final sent = await send(access(), fails: 1, failure: failure);
      expect(sent, (1, unreachable));
    }
  });

  test('stops when the person leaves the app', () async {
    var looks = 0;
    final phone = access(inFront: () => ++looks < 3);
    expect(await send(phone, fails: 99), (3, unreachable));
  });

  test('a job that may be on paper is never sent again', () async {
    for (final reason in [TillrollReason.io, TillrollReason.timeout]) {
      final failure = TillrollException(reason, 'os error 65');
      final sent = await send(access(), fails: 1, failure: failure);
      expect(sent, (1, reason));
    }
  });

  test('other systems do not wait', () async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    expect(await send(access(), fails: 1), (1, unreachable));
  });
}

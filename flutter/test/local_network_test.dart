import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/local_network.dart';
import 'package:tillroll/tillroll.dart';

const _on = AppLifecycleState.resumed;
const _asking = AppLifecycleState.inactive;

void main() {
  tearDown(() => debugDefaultTargetPlatformOverride = null);

  /// Sends with [fails] failures first, while the app goes through [states]
  /// and stays in the last one. Gives the number of tries and the failure.
  Future<(int, TillrollReason?)> send({
    required int fails,
    required List<AppLifecycleState?> states,
    TillrollReason reason = TillrollReason.unreachable,
    TargetPlatform platform = TargetPlatform.iOS,
  }) async {
    debugDefaultTargetPlatformOverride = platform;
    var tries = 0;
    var looks = 0;
    try {
      await sendPastPrompt(
        () async {
          if (++tries <= fails) throw TillrollException(reason);
        },
        state: () =>
            states[looks < states.length ? looks++ : states.length - 1],
        step: Duration.zero,
      );
      return (tries, null);
    } on TillrollException catch (e) {
      return (tries, e.reason);
    }
  }

  test('a print that works is sent once', () async {
    expect(await send(fails: 0, states: [_on]), (1, null));
  });

  test('waits for the answer, then prints', () async {
    final states = [_on, _asking, _asking, _on];
    expect(await send(fails: 1, states: states), (2, null));
    expect(await send(fails: 3, states: states), (4, null));
  });

  test('a no still fails as unreachable', () async {
    final sent = await send(fails: 99, states: [_asking, _on]);
    expect(sent, (5, TillrollReason.unreachable));
  });

  test('a printer that is off fails at once when nothing was asked', () async {
    final sent = await send(fails: 99, states: [_on]);
    expect(sent, (1, TillrollReason.unreachable));
  });

  test('gives up when the person leaves the app or never answers', () async {
    for (final last in [AppLifecycleState.paused, _asking, null]) {
      final sent = await send(fails: 1, states: [_asking, last]);
      expect(sent, (1, TillrollReason.unreachable));
    }
  });

  test('a job that may be on paper is never sent again', () async {
    for (final reason in [TillrollReason.io, TillrollReason.timeout]) {
      final states = [_asking, _on];
      expect(await send(fails: 1, states: states, reason: reason), (1, reason));
    }
  });

  test('other systems do not wait', () async {
    final sent = await send(
      fails: 1,
      states: [_asking, _on],
      platform: TargetPlatform.android,
    );
    expect(sent, (1, TillrollReason.unreachable));
  });
}

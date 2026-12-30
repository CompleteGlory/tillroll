import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:tillroll/src/jobs.dart';

void main() {
  test('jobs for one printer run one after another', () async {
    final queue = JobQueue();
    final log = <String>[];
    final gate = Completer<void>();
    final first = queue.run('a', () async {
      log.add('first starts');
      await gate.future;
      log.add('first ends');
    });
    final second = queue.run('a', () async => log.add('second'));
    await pumpEventQueue();
    expect(log, ['first starts']);
    gate.complete();
    await Future.wait([first, second]);
    expect(log, ['first starts', 'first ends', 'second']);
  });

  test('another printer does not wait', () async {
    final queue = JobQueue();
    final gate = Completer<void>();
    final stuck = queue.run('a', () => gate.future);
    expect(await queue.run('b', () async => 7), 7);
    gate.complete();
    await stuck;
  });

  test('a failure reaches its caller and not the next job', () async {
    final queue = JobQueue();
    final failing = queue.run<void>('a', () async => throw StateError('no'));
    final next = queue.run('a', () async => 'printed');
    await expectLater(failing, throwsStateError);
    expect(await next, 'printed');
  });
}

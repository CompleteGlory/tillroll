import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import 'failure.dart';

/// Keeps a print going while an iPhone asks for local network access.
///
/// The first connection to a local address brings up that question, and every
/// connection is refused until the person taps Allow. The app is not told that
/// the question is up, so the only way to know the answer is to try again.
/// [TillrollReason.unreachable] means no connection was made, so nothing was
/// sent and nothing can print twice.
class LocalNetworkAccess {
  LocalNetworkAccess({
    this.pause = const Duration(milliseconds: 500),
    this.patience = const Duration(seconds: 30),
    this.inFront = _appInFront,
  });

  /// Between two tries.
  final Duration pause;

  /// How long to keep trying.
  final Duration patience;

  /// Whether the person still has the app open.
  final bool Function() inFront;

  /// Waiting is for the first answer only. After a no, the next print fails
  /// at once.
  bool _settled = false;

  Future<void> send(Future<void> Function() send) async {
    final waited = Stopwatch()..start();
    while (true) {
      final took = Stopwatch()..start();
      try {
        await send();
        _settled = true;
        return;
      } on TillrollException catch (e) {
        if (_settled || !_refused(e, took.elapsed)) rethrow;
        if (waited.elapsed >= patience || !inFront()) {
          _settled = true;
          rethrow;
        }
      }
      await Future<void>.delayed(pause);
    }
  }

  /// The iPhone itself said no: "No route to host", without the wait there is
  /// for a printer that does not answer.
  static bool _refused(TillrollException e, Duration took) =>
      defaultTargetPlatform == TargetPlatform.iOS &&
      e.reason == TillrollReason.unreachable &&
      e.detail.contains('os error 65') &&
      took < const Duration(seconds: 2);
}

bool _appInFront() {
  try {
    return switch (WidgetsBinding.instance.lifecycleState) {
      AppLifecycleState.resumed || AppLifecycleState.inactive => true,
      _ => false,
    };
  } catch (_) {
    // No app is on screen, for example in a background isolate.
    return false;
  }
}

import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import 'failure.dart';

/// Runs [send], and on an iPhone waits while the system asks the person to
/// allow local network access, then tries again.
///
/// The first connection to a local address brings up that question and fails
/// before anyone can answer it. [TillrollReason.unreachable] means no
/// connection was made, so nothing was sent and nothing can print twice.
Future<void> sendPastPrompt(
  Future<void> Function() send, {
  AppLifecycleState? Function() state = _appState,
  Duration step = const Duration(milliseconds: 100),
}) async {
  try {
    return await send();
  } on TillrollException catch (e) {
    if (defaultTargetPlatform != TargetPlatform.iOS ||
        e.reason != TillrollReason.unreachable ||
        !await _asked(state, step)) {
      rethrow;
    }
  }
  // Access can take a moment to start after the person allows it.
  for (var left = 3; ; left--) {
    try {
      return await send();
    } on TillrollException catch (e) {
      if (e.reason != TillrollReason.unreachable || left == 0) rethrow;
    }
    await Future<void>.delayed(step * 10);
  }
}

/// True once a question over the app has been answered. False when there was
/// none, when the person left the app, or after a minute without an answer.
Future<bool> _asked(AppLifecycleState? Function() state, Duration step) async {
  var asked = false;
  for (var i = 0; i < 600; i++) {
    switch (state()) {
      case AppLifecycleState.inactive:
        asked = true;
      case AppLifecycleState.resumed:
        if (asked) return true;
        // The question can come up just after the connection fails.
        if (i == 5) return false;
      case _:
        return false;
    }
    await Future<void>.delayed(step);
  }
  return false;
}

AppLifecycleState? _appState() {
  try {
    return WidgetsBinding.instance.lifecycleState;
  } catch (_) {
    // No app is on screen, for example in a background isolate.
    return null;
  }
}

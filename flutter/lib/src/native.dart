import 'failure.dart';
import 'native/api.dart';
import 'native/frb_generated.dart';

Future<void>? _loaded;

/// Call into Rust, loading the library first, with its failures as
/// [TillrollException]s.
Future<T> callNative<T>(Future<T> Function() call) async {
  await (_loaded ??= TillrollNative.init());
  try {
    return await call();
  } on Failure catch (e) {
    throw TillrollException(TillrollReason.of(e.reason), e.detail);
  }
}

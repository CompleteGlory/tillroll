import 'package:flutter_rust_bridge_hooks/flutter_rust_bridge_hooks.dart';

/// Builds the Rust half and adds it to the app, on every platform.
void main(List<String> args) => build(
  args,
  (input, output) => const FlutterRustBridgeNativeAssetsBuilder(
    assetName: 'src/native/frb_generated.io.dart',
  ).run(input: input, output: output),
);

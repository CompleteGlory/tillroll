import 'package:code_assets/code_assets.dart';
import 'package:flutter_rust_bridge_hooks/flutter_rust_bridge_hooks.dart';

import 'package:tillroll/src/hook/prebuilt.dart';
import 'package:tillroll/src/hook/prebuilt_files.dart';

const _assetName = 'src/native/frb_generated.io.dart';

/// Adds the Rust half to the app: a ready made file, or a build with Rust when
/// the app asks for one or no file exists for the target.
void main(List<String> args) => build(args, (input, output) async {
  if (!input.config.buildCodeAssets) return;
  final code = input.config.code;
  final target = code.linkModePreference == LinkModePreference.static
      ? null
      : targetTriple(
          code.targetOS,
          code.targetArchitecture,
          iOSSdk: code.targetOS == OS.iOS ? code.iOS.targetSdk : null,
        );
  final sha256 = prebuiltSha256[target];

  if (sha256 == null || wantsSource(input.userDefines['build_from_source'])) {
    await const FlutterRustBridgeNativeAssetsBuilder(
      assetName: _assetName,
    ).run(input: input, output: output);
    return;
  }

  final file = await fetchPrebuilt(
    from: downloadBase(input.userDefines['download_from'], prebuiltTag),
    target: target!,
    sha256: sha256,
    cache: input.outputDirectoryShared,
  );
  output.assets.code.add(
    CodeAsset(
      package: input.packageName,
      name: _assetName,
      linkMode: DynamicLoadingBundled(),
      file: file,
    ),
  );
});

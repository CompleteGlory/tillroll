// ignore_for_file: avoid_print

import 'dart:io';

import 'package:tillroll/src/hook/prebuilt.dart';

/// Writes lib/src/hook/prebuilt_files.dart from a release's SHA256SUMS file:
///
///     dart tool/pin_prebuilt.dart native-v0.1.0 path/to/SHA256SUMS
void main(List<String> args) {
  if (args.length != 2) {
    print('usage: dart tool/pin_prebuilt.dart <tag> <SHA256SUMS>');
    exit(64);
  }
  final [tag, sums] = args;
  final byName = {
    for (final line in File(sums).readAsLinesSync())
      if (line.trim().split(RegExp(r'\s+\*?')) case [final sha, final name])
        name: sha,
  };
  final targets = RegExp(
    '"([a-z0-9_]+-[a-z0-9_-]+)"',
  ).allMatches(File('rust/rust-toolchain.toml').readAsStringSync());
  final entries = StringBuffer();
  for (final target in targets.map((m) => m[1]!)) {
    final sha = byName[prebuiltName(target)];
    if (sha == null || !RegExp(r'^[0-9a-f]{64}$').hasMatch(sha)) {
      print('No checksum for ${prebuiltName(target)}');
      exit(1);
    }
    entries.write("  '$target':\n      '$sha',\n");
  }
  File('lib/src/hook/prebuilt_files.dart').writeAsStringSync('''
// Written by tool/pin_prebuilt.dart. Do not edit by hand.

/// The GitHub release that holds the files.
const prebuiltTag = '$tag';

/// The Rust code they were built from, see `rustFingerprint`.
const prebuiltFingerprint =
    '${rustFingerprint(Directory.current)}';

/// Rust target to the SHA-256 of its file. While this is empty, every build
/// uses Rust.
const prebuiltSha256 = <String, String>{
$entries};
''');
  print('Pinned ${byName.length} files from $tag.');
}

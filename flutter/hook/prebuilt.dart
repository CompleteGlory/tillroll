import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:code_assets/code_assets.dart';
import 'package:crypto/crypto.dart' as crypto;
import 'package:hooks/hooks.dart';

const _releases = 'https://github.com/CompleteGlory/tillroll/releases/download';

/// The Rust name of the target, or null when only a build with Rust will do.
String? targetTriple(OS os, Architecture architecture, {IOSSdk? iOSSdk}) {
  final simulator = iOSSdk == IOSSdk.iPhoneSimulator;
  return switch ((os, architecture)) {
    (OS.android, Architecture.arm) => 'armv7-linux-androideabi',
    (OS.android, Architecture.arm64) => 'aarch64-linux-android',
    (OS.android, Architecture.x64) => 'x86_64-linux-android',
    (OS.iOS, Architecture.arm64) when simulator => 'aarch64-apple-ios-sim',
    (OS.iOS, Architecture.arm64) => 'aarch64-apple-ios',
    (OS.iOS, Architecture.x64) => 'x86_64-apple-ios',
    (OS.macOS, Architecture.arm64) => 'aarch64-apple-darwin',
    (OS.macOS, Architecture.x64) => 'x86_64-apple-darwin',
    (OS.windows, Architecture.arm64) => 'aarch64-pc-windows-msvc',
    (OS.windows, Architecture.x64) => 'x86_64-pc-windows-msvc',
    (OS.linux, Architecture.arm64) => 'aarch64-unknown-linux-gnu',
    (OS.linux, Architecture.x64) => 'x86_64-unknown-linux-gnu',
    _ => null,
  };
}

/// The name of a target's file in the release.
String prebuiltName(String target) =>
    'tillroll-$target.${_libraryName(target).split('.').last}';

String _libraryName(String target) => switch (target) {
  _ when target.contains('windows') => 'tillroll_flutter.dll',
  _ when target.contains('apple') => 'libtillroll_flutter.dylib',
  _ => 'libtillroll_flutter.so',
};

/// Whether the app's pubspec has `build_from_source: true`.
bool wantsSource(Object? setting) => switch (setting) {
  null || false => false,
  true => true,
  _ => throw BuildError(
    message: 'tillroll: build_from_source must be true or false.',
  ),
};

/// Where the files are: the GitHub release, or the app's own copy of it.
Uri downloadBase(Object? setting, String tag) {
  if (setting == null) return Uri.parse('$_releases/$tag/');
  final uri = setting is String ? Uri.tryParse(setting) : null;
  if (uri == null || !(uri.isScheme('https') || uri.isScheme('http'))) {
    throw BuildError(message: 'tillroll: download_from must be a web address.');
  }
  return uri.path.endsWith('/') ? uri : uri.replace(path: '${uri.path}/');
}

/// The checked file for [target], downloaded once and then kept in [cache].
///
/// A file whose SHA-256 is not [sha256] is never used.
Future<Uri> fetchPrebuilt({
  required Uri from,
  required String target,
  required String sha256,
  required Uri cache,
}) async {
  final file = File.fromUri(
    cache.resolve('prebuilt/$sha256/${_libraryName(target)}'),
  );
  if (file.existsSync() && _sha256(await file.readAsBytes()) == sha256) {
    return file.uri;
  }

  final url = from.resolve(prebuiltName(target));
  final bytes = await _download(url);
  final actual = _sha256(bytes);
  if (actual != sha256) {
    throw BuildError(
      message:
          'tillroll: the file from $url is not the one this version expects, '
          'so it was not used.\n  expected $sha256\n  received $actual',
    );
  }

  // Two builds can run at once: write beside it, then move it into place.
  await file.parent.create(recursive: true);
  final own = await file.parent.createTemp('part');
  try {
    final part = File('${own.path}/file');
    await part.writeAsBytes(bytes, flush: true);
    await part.rename(file.path);
  } on FileSystemException {
    // Windows refuses while another build is using the same file.
    if (!file.existsSync() || _sha256(await file.readAsBytes()) != sha256) {
      rethrow;
    }
  } finally {
    await own.delete(recursive: true);
  }
  return file.uri;
}

String _sha256(List<int> bytes) => crypto.sha256.convert(bytes).toString();

Future<List<int>> _download(Uri url) async {
  const attempts = 3;
  for (var attempt = 1; ; attempt++) {
    final client = HttpClient()
      ..connectionTimeout = const Duration(seconds: 20);
    try {
      final response = await (await client.getUrl(url)).close();
      if (response.statusCode != HttpStatus.ok) {
        throw HttpException('the server answered ${response.statusCode}');
      }
      final bytes = BytesBuilder(copy: false);
      await response.timeout(const Duration(seconds: 60)).forEach(bytes.add);
      return bytes.takeBytes();
    } on Exception catch (e) {
      if (attempt < attempts) {
        await Future<void>.delayed(Duration(seconds: attempt));
        continue;
      }
      throw InfraError(
        message:
            'tillroll: could not download $url ($e).\n'
            'Check the connection and build again. To build without the '
            'download, install Rust (https://rustup.rs) and add this to your '
            "app's pubspec.yaml:\n"
            'hooks:\n  user_defines:\n    tillroll:\n'
            '      build_from_source: true',
      );
    } finally {
      client.close(force: true);
    }
  }
}

/// A SHA-256 over the Rust code in this repository, given the plugin's folder.
/// It shows when the ready made files are older than the code.
String rustFingerprint(Directory plugin) {
  final root = plugin.absolute.uri.resolve('../');
  final sums = <String>[];
  for (final folder in ['flutter/rust/', 'crates/']) {
    final files = Directory.fromUri(
      root.resolve(folder),
    ).listSync(recursive: true).whereType<File>();
    for (final file in files) {
      final name = file.uri.path.substring(root.path.length);
      if (!RegExp(r'(/src/.*\.rs|Cargo\.toml|\.ttf)$').hasMatch(name)) continue;
      var bytes = file.readAsBytesSync();
      if (!name.endsWith('.ttf')) {
        // Line endings differ between checkouts.
        bytes = utf8.encode(utf8.decode(bytes).replaceAll('\r\n', '\n'));
      }
      sums.add('$name ${_sha256(bytes)}');
    }
  }
  return _sha256(utf8.encode((sums..sort()).join('\n')));
}

import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:crypto/crypto.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:hooks/hooks.dart';

import 'package:tillroll/src/hook/prebuilt.dart';
import 'package:tillroll/src/hook/prebuilt_files.dart';

void main() {
  const target = 'aarch64-apple-darwin';
  final good = [1, 2, 3, 4];
  final goodSha = sha256.convert(good).toString();
  late HttpServer server;
  late Directory cache;
  late List<String> asked;
  late void Function(HttpResponse) answer;

  setUp(() async {
    asked = [];
    answer = (response) => response.add(good);
    cache = Directory.systemTemp.createTempSync('tillroll_test');
    // flutter_test answers every request with 400 unless told otherwise.
    HttpOverrides.global = null;
    server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    server.listen((request) async {
      asked.add(request.uri.path);
      answer(request.response);
      await request.response.close();
    });
  });
  tearDown(() async {
    await server.close(force: true);
    cache.deleteSync(recursive: true);
  });

  Future<Uri> fetch() => fetchPrebuilt(
    from: Uri.parse('http://127.0.0.1:${server.port}/v1/'),
    target: target,
    sha256: goodSha,
    cache: cache.uri,
  );

  test('downloads once, then uses the kept file', () async {
    final file = File.fromUri(await fetch());
    expect(file.readAsBytesSync(), good);
    expect(file.uri.pathSegments.last, 'libtillroll_flutter.dylib');
    await fetch();
    expect(asked, ['/v1/tillroll-aarch64-apple-darwin.dylib']);
  });

  test('a damaged kept file is downloaded again', () async {
    File.fromUri(await fetch()).writeAsBytesSync([9]);
    expect(File.fromUri(await fetch()).readAsBytesSync(), good);
    expect(asked, hasLength(2));
  });

  test('a file with the wrong checksum is never kept', () async {
    answer = (response) => response.add([6, 6, 6]);
    await expectLater(
      fetch(),
      throwsA(
        isA<BuildError>().having((e) => e.message, 'message', contains('not')),
      ),
    );
    expect(asked, hasLength(1));
    expect(cache.listSync(recursive: true).whereType<File>(), isEmpty);
  });

  test('a failed download is tried again, then explained', () async {
    answer = (response) => response.statusCode = 404;
    await expectLater(
      fetch(),
      throwsA(
        isA<InfraError>().having(
          (e) => e.message,
          'message',
          allOf(contains('404'), contains('build_from_source: true')),
        ),
      ),
    );
    expect(asked, hasLength(3));
  });

  test('two builds at once both get the file', () async {
    final files = await Future.wait([fetch(), fetch()]);
    expect(files.first, files.last);
    expect(File.fromUri(files.first).readAsBytesSync(), good);
    expect(cache.listSync(recursive: true).whereType<File>(), hasLength(1));
  });

  test('settings are read strictly', () {
    expect(wantsSource(null), isFalse);
    expect(wantsSource(true), isTrue);
    expect(() => wantsSource('yes'), throwsA(isA<BuildError>()));
    expect(
      downloadBase(null, 'native-v1').toString(),
      'https://github.com/CompleteGlory/tillroll/releases/download/native-v1/',
    );
    expect(
      downloadBase('https://example.com/files', 'x').resolve('a').toString(),
      'https://example.com/files/a',
    );
    expect(() => downloadBase('files', 'x'), throwsA(isA<BuildError>()));
  });

  test('every platform Flutter builds for has a Rust target', () {
    final found = {
      for (final arch in [Architecture.arm64, Architecture.x64]) ...{
        targetTriple(OS.android, arch),
        targetTriple(OS.iOS, arch, iOSSdk: IOSSdk.iPhoneSimulator),
        targetTriple(OS.linux, arch),
        targetTriple(OS.macOS, arch),
        targetTriple(OS.windows, arch),
      },
      targetTriple(OS.android, Architecture.arm),
      targetTriple(OS.iOS, Architecture.arm64, iOSSdk: IOSSdk.iPhoneOS),
    };
    final listed = RegExp('"([a-z0-9_]+-[a-z0-9_-]+)"')
        .allMatches(File('rust/rust-toolchain.toml').readAsStringSync())
        .map((m) => m[1])
        .toSet();
    expect(found, listed);
    if (prebuiltSha256.isNotEmpty) expect(prebuiltSha256.keys.toSet(), listed);
  });

  test('the ready made files were built from this Rust code', () {
    if (prebuiltSha256.isEmpty) return;
    expect(
      rustFingerprint(Directory.current),
      prebuiltFingerprint,
      reason: 'build and pin the ready made files again',
    );
  });
}

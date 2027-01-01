// Written by tool/pin_prebuilt.dart. Do not edit by hand.

/// The GitHub release that holds the files.
const prebuiltTag = 'native-v0.1.2';

/// The Rust code they were built from, see `rustFingerprint`.
const prebuiltFingerprint =
    'f77b54a4eeb34ed60ea820efd712ed932ead3a07befb47df376318a915526c0e';

/// Rust target to the SHA-256 of its file. While this is empty, every build
/// uses Rust.
const prebuiltSha256 = <String, String>{
  'armv7-linux-androideabi':
      '470c05fd4e4af01d70742139e45ed439fecc00b9cae1ae88c871a2f1ad2d94fe',
  'aarch64-linux-android':
      '389824aa83ee2b80027c8aa88e1abbccefe3ec0eac061c9a17bc09da5e15aaf5',
  'x86_64-linux-android':
      'f330e2306485ca5f1fbc2efeddb2de54e7b8c0c3dcbc0160458f7fbd4c6c65cf',
  'aarch64-apple-ios':
      '62b915b2a7275b313882c51eaf86d7d3782b4164854fc0cfc86f5fe31323ba2c',
  'aarch64-apple-ios-sim':
      '1b1f32754bc545e3625b31306d153764940e5f378e8262efd68d0ad0f900e83a',
  'x86_64-apple-ios':
      'e55dad4ed42a82bbc6f746479ea95c3e00c220e9dd58cb189c8eb77494a60d60',
  'aarch64-apple-darwin':
      'ce6a71fa44c94ad52e3a8961e25c58295126c16e09760142a445491df5a0c3f4',
  'x86_64-apple-darwin':
      'f1ea02e353a56cb494612421781d51ab5f5c9ee7e36a090c0cabdb0e0cdbe53d',
  'aarch64-pc-windows-msvc':
      '7312a7a2de8c68debabc632f246d286f461641697fa4d2937c0f474a30088fbb',
  'x86_64-pc-windows-msvc':
      '9435e1df5536bf695319da1602b8dd27c217cdcbf5081f4e273093349666d45d',
  'aarch64-unknown-linux-gnu':
      'e958325a4a8d008d592a9995c0375ebad3f9ca6e82f85840ef3ea8575deaee4b',
  'x86_64-unknown-linux-gnu':
      'f7e17d494cc8d0c37bf3bc4c3349c368fe94fabd7867277d2d1bef8e1858244d',
};

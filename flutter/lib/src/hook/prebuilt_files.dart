// Written by tool/pin_prebuilt.dart. Do not edit by hand.

/// The GitHub release that holds the files.
const prebuiltTag = 'native-v0.1.1';

/// The Rust code they were built from, see `rustFingerprint`.
const prebuiltFingerprint =
    'e9cf48d64e1314943938d9c0372a3577a4afbc0500797e61424ef549f8774a2e';

/// Rust target to the SHA-256 of its file. While this is empty, every build
/// uses Rust.
const prebuiltSha256 = <String, String>{
  'armv7-linux-androideabi':
      'a559ad8a51a859510c7fdd8b2d701c9e43b6c4bac100aa9b789d4d92b86623b1',
  'aarch64-linux-android':
      'fe87461ea3fee2f9eb7ac872b3d05f0fbd0e7cec5f9e290a4b8c70f83c6cc2a1',
  'x86_64-linux-android':
      '6295745ed52633106879afcff2fdf7d2a101f79c613fcc578eaedd75cf6c1a47',
  'aarch64-apple-ios':
      '0832ac097daed48e6e4abcb04be37ef01298b2d1e8e93c9ba141645d1440cd35',
  'aarch64-apple-ios-sim':
      '688db991c835d2d18f1aa178eb2b211fe690caec40e76ac0cd4a43e0fceca0bf',
  'x86_64-apple-ios':
      '7ca7fea74025f4a160291fb7779e4aad37eea2fb8ac321dc2e2f3147e0f45383',
  'aarch64-apple-darwin':
      '20f8cfe6069d04179a89f7f9d2ef67e0beef6577c459fef38a2a47acb8c08d71',
  'x86_64-apple-darwin':
      '11f975e4be5dc7ce16886f503f62c84fb0b3d5957c44627475c9bf17e591863f',
  'aarch64-pc-windows-msvc':
      '43b860a2ab7f96f76c785b60106e429f5cde43fa65039388ec86c10c03a587c3',
  'x86_64-pc-windows-msvc':
      '1e30d658720c2caf56ceee547a53831b6a2b01fcbb714a787f7decd39f367c89',
  'aarch64-unknown-linux-gnu':
      'e78d1fdaebf2b8e4465f65089cdf18aa529065910f1371eaabc88cecdc45d4c1',
  'x86_64-unknown-linux-gnu':
      '5e9d249018ac76de1fbb6f43f340fb8e27759cbb630f1470d489fe5731036f7f',
};

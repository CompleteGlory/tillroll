// Written by tool/pin_prebuilt.dart. Do not edit by hand.

/// The GitHub release that holds the files.
const prebuiltTag = 'native-v0.1.0';

/// The Rust code they were built from, see `rustFingerprint`.
const prebuiltFingerprint =
    '7ee6c7b8d048f9447f3d8b04280069d6eb329210290074b4ca7e522e9c6ebb8f';

/// Rust target to the SHA-256 of its file. While this is empty, every build
/// uses Rust.
const prebuiltSha256 = <String, String>{
  'armv7-linux-androideabi':
      '9c6ee50d874ee98c818ebcb1a2b60460b4c88e0ebb8be37d916bba49e0f7b6ad',
  'aarch64-linux-android':
      '01f80dc6c31100a43e87eb0d1fd5d0487c38a832eb1676acee88d34769d8c58a',
  'x86_64-linux-android':
      'd9e868705db05f85a03be3bd03c24114d891035c26d9d47af157f23997da2e9b',
  'aarch64-apple-ios':
      'a346bbeafe6500e56e7190a213d82bf7ddb9936156bb1fab544c94394ae9a215',
  'aarch64-apple-ios-sim':
      '419f2c20abf680e262ffd36e6905b35f6ac38a51203b03a03d89889a1039c18a',
  'x86_64-apple-ios':
      '86cf07b7dc4170870591f0925ab86da90eda80e82a4b1006487b967c7244e805',
  'aarch64-apple-darwin':
      '2bdcd6648a3d45e10727047b6f1710039245a94694cb14182824d565c241a803',
  'x86_64-apple-darwin':
      '5c299712af05d79f7892e3fb7e8f087f0891d96416a05349a7b6d5d9e2c71ba1',
  'aarch64-pc-windows-msvc':
      'd32d878c65bb93b82323855ca35bc02de59c2f6a53fe7001c20c747d73c0a697',
  'x86_64-pc-windows-msvc':
      '161b41c88332f88affbef92020aa38071992cd47c86185d0fd854ff11eb167a7',
  'aarch64-unknown-linux-gnu':
      '9fa7c5f5490f84218ab7f5dc1d6fb74ff866b8fde266980c69119ce703908880',
  'x86_64-unknown-linux-gnu':
      '90b9f85f94b605dace45f0c10c4e638df4fc5449c096691499b10bf0821892e7',
};

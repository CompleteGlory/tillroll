// Written by tool/pin_prebuilt.dart. Do not edit by hand.

/// The GitHub release that holds the files.
const prebuiltTag = 'native-v0.1.3';

/// The Rust code they were built from, see `rustFingerprint`.
const prebuiltFingerprint =
    '8286d4096449d56ee65e5f51cd06fb2e700c85b84beeaa7ba1aab56867ac57cc';

/// Rust target to the SHA-256 of its file. While this is empty, every build
/// uses Rust.
const prebuiltSha256 = <String, String>{
  'armv7-linux-androideabi':
      '48bb45e1a1dd492698cf768137e549cf123e45d89064b08025a25a974fa999f9',
  'aarch64-linux-android':
      'eda85a292bda9723951b8da4c9d49301daab91e59965655dff9306749ebf3c4d',
  'x86_64-linux-android':
      '15acafe09ac8078f33d4d8ee3db5753a72cf9a3d45b42d1c872518cb1aba9d9b',
  'aarch64-apple-ios':
      '358ae75936991ca6e43c7de56a9300361331c850df235e8cce7256a97a782f92',
  'aarch64-apple-ios-sim':
      'f5210e53131c0428dd7f1903f69cc90494abcb0ee564cbb904169de42c8ca620',
  'x86_64-apple-ios':
      '20bee18b88296c6bade40b1d68ca2a12f85eb9eed95afac6d29bacbf28da794c',
  'aarch64-apple-darwin':
      '489565b4ccd84fea0bacf3c5081da8bea71fb607c9cf9e270dabd44e0f929bf7',
  'x86_64-apple-darwin':
      'a269abd242445cacf4dc85db04121e653930f321bd6f7b9dd9ceccedb3ed7a4e',
  'aarch64-pc-windows-msvc':
      '6a7efd7da1cc32c4837d33bb12469e032ec081d62ee1fc5df15b518882a3f681',
  'x86_64-pc-windows-msvc':
      '302d672b9d8aa249db8da53054aa98f17333a5037a7f0ddd31db0502b327e4ce',
  'aarch64-unknown-linux-gnu':
      'e52860323625f038396084ab8f69769335b1b198e441438408e1b7a467df55cb',
  'x86_64-unknown-linux-gnu':
      '1f3797290dfd0fd73aa92b87b70b2b14946a4c2f75ac5ace648061842a2ab569',
};

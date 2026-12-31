#!/usr/bin/env bash
# Builds the ready made file for each Rust target given, into <out>:
#   tool/build_prebuilt.sh <out> aarch64-apple-darwin ...
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$1; shift
mkdir -p "$out"

export CARGO_PROFILE_RELEASE_STRIP=symbols
# The oldest systems Flutter supports.
export MACOSX_DEPLOYMENT_TARGET=10.15 IPHONEOS_DEPLOYMENT_TARGET=13.0
android_api=24

for target in "$@"; do
  flags=""
  case $target in
    # Flutter renames the library inside the app, which needs room.
    *apple*) flags="-C link-arg=-Wl,-headerpad_max_install_names"; lib=libtillroll_flutter.dylib ;;
    *windows*) lib=tillroll_flutter.dll ;;
    *android*)
      lib=libtillroll_flutter.so
      # Google Play asks for 16 KB pages.
      flags="-C link-arg=-Wl,-z,max-page-size=16384"
      bin=$(echo "${ANDROID_NDK_HOME:?set it to an NDK, version 27 or newer}"/toolchains/llvm/prebuilt/*/bin)
      clang=$bin/${target/armv7-/armv7a-}$android_api-clang
      under=${target//-/_}
      export "CC_$under=$clang" "AR_$under=$bin/llvm-ar"
      export "CARGO_TARGET_$(echo "$under" | tr '[:lower:]' '[:upper:]')_LINKER=$clang"
      ;;
    *) lib=libtillroll_flutter.so ;;
  esac
  rustup target add "$target" >/dev/null 2>&1
  RUSTFLAGS="$flags" cargo build --locked --release -p tillroll_flutter --target "$target"
  cp "${CARGO_TARGET_DIR:-target}/$target/release/$lib" "$out/tillroll-$target.${lib##*.}"
done

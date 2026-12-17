#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

UNIVERSAL_TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)

rust_profile() {
  echo "${SLUICE_RUST_PROFILE:-debug}"
}

target_directory() {
  echo "${CARGO_TARGET_DIR:-$(repository_root)/target}"
}

build_library() {
  if [[ "$(rust_profile)" == release ]]; then
    cargo build -p sluice-ffi --locked --release
    return
  fi
  cargo build -p sluice-ffi --locked
}

generate_bindings() {
  local library="$1"
  local output="$2"
  rm -rf "${output}"
  mkdir -p "${output}/bindings" "${output}/lib"
  cargo run -p uniffi-bindgen --locked -- generate --library "${library}/libsluice_ffi.dylib" \
    --language swift --out-dir "${output}/bindings"
  mv "${output}/bindings/sluice_ffiFFI.modulemap" "${output}/bindings/module.modulemap"
  cp "${library}/libsluice_ffi.a" "${output}/lib/"
}

build_host_bridge() {
  local output="$1"
  build_library
  generate_bindings "$(target_directory)/$(rust_profile)" "${output}"
}

build_universal_bridge() {
  local output="$1"
  local libraries=()
  for target in "${UNIVERSAL_TARGETS[@]}"; do
    cargo build -p sluice-ffi --locked --release --target "${target}"
    libraries+=("$(target_directory)/${target}/release/libsluice_ffi.a")
  done
  generate_bindings "$(target_directory)/${UNIVERSAL_TARGETS[0]}/release" "${output}"
  lipo -create "${libraries[@]}" -output "${output}/lib/libsluice_ffi.a"
  lipo -info "${output}/lib/libsluice_ffi.a"
}

main() {
  export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-15.0}"
  local output
  output="$(repository_root)/apps/macos/Generated"
  cd "$(repository_root)"
  if [[ "${SLUICE_UNIVERSAL:-0}" == 1 ]]; then
    build_universal_bridge "${output}"
    return
  fi
  build_host_bridge "${output}"
}

main "$@"

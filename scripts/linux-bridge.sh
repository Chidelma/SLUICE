#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  cd "$(repository_root)"
  local profile="${1:-debug}"
  local target="${CARGO_TARGET_DIR:-target}"
  local output=apps/shared/SluiceBridge/Generated
  local flag=()
  if [[ "${profile}" == release ]]; then
    flag=(--release)
  fi
  cargo build -p sluice-ffi --locked "${flag[@]}"
  rm -rf "${output}"
  mkdir -p "${output}/native"
  cargo run --locked --manifest-path tools/uniffi-bindgen-cs/Cargo.toml -- \
    --library "${target}/${profile}/libsluice_ffi.so" --out-dir "${output}" --config crates/sluice-ffi/uniffi.toml
  cp "${target}/${profile}/libsluice_ffi.so" "${output}/native/libsluice_ffi.so"
}

main "$@"

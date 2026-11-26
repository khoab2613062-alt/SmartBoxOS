#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rustup toolchain install 1.85.1 --profile minimal
rustup target add --toolchain 1.85.1 aarch64-unknown-linux-musl
cargo +1.85.1 test --locked
# rust-lld uses the musl self-contained CRT supplied by rustup.
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
RUSTFLAGS='-C target-feature=+crt-static -C link-self-contained=yes' \
  cargo +1.85.1 build --locked --release --target aarch64-unknown-linux-musl
mkdir -p dist
for bin in storageos buildbox; do
  cp "target/aarch64-unknown-linux-musl/release/$bin" "dist/$bin"
  file "dist/$bin"
  readelf -h "dist/$bin" | grep 'AArch64'
  if readelf -l "dist/$bin" | grep -q 'INTERP'; then echo 'Unexpected dynamic interpreter' >&2; exit 1; fi
  if readelf -d "dist/$bin" | grep -q '(NEEDED)'; then echo 'Unexpected shared dependency' >&2; exit 1; fi
done
(cd dist && sha256sum storageos buildbox > SHA256SUMS)

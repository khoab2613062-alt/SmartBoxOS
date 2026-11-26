#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(id -u) != 0 ]] || { echo 'Native build test requires non-root'; exit 1; }
export RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
cargo +1.85.1 build --locked --bin buildbox
BIN=$(realpath target/debug/buildbox)
TMP=$(mktemp -d)
trap 'rm -rf -- "$TMP"' EXIT
export HOME="$TMP"
export RUSTUP_TOOLCHAIN=1.85.1
"$BIN" init
P="$HOME/buildbox/projects/hello"
mkdir -p "$P/src"
printf '[package]\nname="hello"\nversion="0.1.0"\nedition="2021"\n' > "$P/Cargo.toml"
printf 'fn main(){println!("buildbox-ok");}\n' > "$P/src/main.rs"
(cd "$P" && cargo generate-lockfile --offline)
"$BIN" build cargo hello
[[ $("$P/target/release/hello") == buildbox-ok ]]
if "$BIN" build cargo ../hello; then echo 'Invalid project accepted' >&2; exit 1; fi

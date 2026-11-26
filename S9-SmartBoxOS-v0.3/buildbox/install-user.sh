#!/usr/bin/env bash
# Install only the supplied, hash-verified BuildBox binary to the current user's HOME.
set -euo pipefail
[[ $(id -u) != 0 ]] || { echo 'Run as ordinary Linux user, not root' >&2; exit 1; }
[[ $(uname -m) == aarch64 ]] || { echo 'Requires ARM64 Linux' >&2; exit 1; }
[[ $# == 1 ]] || { echo 'Usage: install-user.sh /path/to/dist' >&2; exit 1; }
D=$(realpath "$1")
(cd "$D" && sha256sum -c --strict SHA256SUMS)
mkdir -p "$HOME/.local/bin"
install -m 0755 "$D/buildbox" "$HOME/.local/bin/buildbox"
"$HOME/.local/bin/buildbox" version
"$HOME/.local/bin/buildbox" init
printf 'Installed. Use %s/.local/bin/buildbox status\n' "$HOME"

#!/usr/bin/env bash
# Explicit opt-in on an already booted Debian/Ubuntu ARM64 userspace. No TWRP.
set -euo pipefail
[[ $(id -u) == 0 && $(uname -m) == aarch64 && $# == 1 && $1 == --install-tools ]] || { echo 'Usage on Debian/Ubuntu ARM64: sudo bash install-tools-debian.sh --install-tools' >&2; exit 1; }
source /etc/os-release
[[ ${ID:-} == debian || ${ID:-} == ubuntu ]] || { echo 'Unsupported distribution' >&2; exit 1; }
apt-get update
apt-get install --no-install-recommends build-essential cmake ninja-build git pkg-config util-linux ca-certificates openssh-server
# Rust is installed separately as the unprivileged build user; do not install random toolchains as root.
echo 'Install Rust via official rustup as the unprivileged user; configure SSH keys and verify firewall before enabling access.'

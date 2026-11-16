#!/usr/bin/env bash
# Install Rust if it is missing or too old, then build every program in release mode.
# Tested on Ubuntu 24.04. Usage: scripts/install.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Tokio needs Rust 1.85 or newer. (Ubuntu's own cargo package is older.)
rust_is_new_enough() {
    command -v cargo >/dev/null || return 1
    local version
    version="$(cargo --version | cut -d' ' -f2)"
    # sort -V puts the older version first: if that is 1.85.0, ours is new enough.
    [ "$(printf '%s\n1.85.0\n' "$version" | sort -V | head -1)" = "1.85.0" ]
}

if ! rust_is_new_enough; then
    echo "Rust 1.85 or newer not found. Installing it with rustup..."
    if command -v apt-get >/dev/null; then
        sudo=""
        if [ "$(id -u)" -ne 0 ]; then sudo="sudo"; fi
        $sudo apt-get update -qq
        $sudo apt-get install -y -qq curl build-essential netcat-openbsd
    fi
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env" # puts rustup's cargo first in PATH
fi

cargo --version
cargo build --release --workspace
echo
echo "Build done. Next: scripts/run.sh"

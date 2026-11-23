#!/usr/bin/env bash
# Install Rust if it is missing or too old, then build every program in release mode.
# Tested on Ubuntu 24.04. Usage: scripts/install.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Tokio needs Rust 1.85 or newer. (Ubuntu's own cargo package is older.)
rust_is_new_enough() {
    command -v cargo >/dev/null || return 1
    # sort -V orders version numbers and -C only checks the order: it succeeds if
    # 1.85.0 already comes first, which means ours is the same or newer.
    printf '1.85.0\n%s\n' "$(cargo --version | cut -d' ' -f2)" | sort -V -C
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

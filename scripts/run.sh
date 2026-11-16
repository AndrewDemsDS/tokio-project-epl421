#!/usr/bin/env bash
# Run one of the built programs. Usage: scripts/run.sh <program> [arguments]
set -euo pipefail
cd "$(dirname "$0")/.."

if [ $# -eq 0 ]; then
    echo "usage: scripts/run.sh <program> [arguments]"
    echo
    echo "examples:"
    echo "  scripts/run.sh chat-server                    # Tokio chat server on 127.0.0.1:8080"
    echo "  scripts/run.sh thread-chat                    # thread-per-client chat server"
    echo "  nc 127.0.0.1 8080                             # connect as a chat client"
    echo "  scripts/run.sh loadtest 127.0.0.1:8080 1000   # 1,000 clients against a server"
    echo "  scripts/run.sh hello                          # any slide example by name"
    echo
    echo "programs:"
    find target/release -maxdepth 1 -type f -executable -printf '  %f\n' 2>/dev/null | sort
    exit 1
fi

program="target/release/$1"
shift
if [ ! -x "$program" ]; then
    echo "$program not found. Run scripts/install.sh first."
    exit 1
fi
# Each client needs open files (2 per client in the thread server). Ubuntu allows only
# 1024 by default, so raise the limit as far as the system allows.
ulimit -n "$(ulimit -Hn)" 2>/dev/null || true
exec "$program" "$@"

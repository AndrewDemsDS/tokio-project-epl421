#!/usr/bin/env bash
# Check that the zip installs and runs on a fresh Ubuntu 24.04 (needs Docker).
# The container first gets Ubuntu's own (too old) cargo, like a grader might have,
# so this also checks that install.sh still installs a recent Rust.
# Usage: scripts/test-clean-install.sh
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/package.sh
# The script below runs inside the container, so its $ expressions are meant for there.
# shellcheck disable=SC2016
timeout 900 docker run --rm -v "$PWD/epl421-g5-tokio.zip:/zip/project.zip:ro" ubuntu:24.04 bash -c '
    set -euo pipefail
    apt-get update -qq && apt-get install -y -qq unzip cargo >/dev/null
    echo "preinstalled: $(cargo --version)"
    cd /root && unzip -q /zip/project.zip && cd epl421-g5-tokio
    scripts/install.sh >/tmp/install.log 2>&1 || { tail -20 /tmp/install.log; exit 1; }
    scripts/run.sh hello
    scripts/run.sh thread-chat 127.0.0.1:8080 >/dev/null &
    sleep 1
    result=$(scripts/run.sh loadtest 127.0.0.1:8080 100 | tail -1)
    echo "loadtest: $result"
    # 100 clients, 10 senders, 10 messages: all 100 connected, 0 errors, 0 lost
    [[ "$result" == 100,10,10,100,0,0,* ]]
'
rm -f epl421-g5-tokio.zip
echo "clean install test passed"

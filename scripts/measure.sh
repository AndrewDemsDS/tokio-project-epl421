#!/usr/bin/env bash
# Measure one chat server under load, for slide 23.
# Usage: scripts/measure.sh <server-binary> <clients>
# Example: scripts/measure.sh target/release/thread-chat 1000
#
# Starts the server, runs loadtest against it, and every 0.2 s records the server's
# thread count and memory (from ps). Appends one line to docs/results/results.csv.
set -euo pipefail
cd "$(dirname "$0")/.."

server="$1"
clients="$2"
port=18200
ulimit -n "$(ulimit -Hn)" 2>/dev/null || true # many clients need many open files

"$server" "127.0.0.1:$port" >/dev/null 2>&1 &
pid=$!
sleep 1

# Sample threads and memory in the background while the test runs.
samples="$(mktemp)"
(while kill -0 "$pid" 2>/dev/null; do ps -o nlwp=,rss= -p "$pid" >>"$samples"; sleep 0.2; done) &
sampler=$!

result="$(target/release/loadtest "127.0.0.1:$port" "$clients" | tail -1)"

kill "$sampler" 2>/dev/null || true
kill -9 "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true
peak_threads="$(sort -n -k1 "$samples" | tail -1 | awk '{print $1}')"
peak_rss_mb="$(sort -n -k2 "$samples" | tail -1 | awk '{printf "%d", $2 / 1024}')"
rm -f "$samples"

mkdir -p docs/results
file=docs/results/results.csv
if [ ! -f "$file" ]; then
    echo "server,peak_threads,peak_rss_mb,clients,senders,messages,connected,errors,lost,connect_ms,total_ms,p50_us,p99_us" >"$file"
fi
line="$(basename "$server"),$peak_threads,$peak_rss_mb,$result"
echo "$line" >>"$file"
echo "$line"

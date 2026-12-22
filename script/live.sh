#!/bin/sh
# `live`: the development loop for the one server. Builds the server binary,
# runs it, and restarts it whenever a crate source changes. Ctrl-C stops it.
#
# The loop watches `crates/*/src` with a content checksum, so an editor's
# in-progress saves restart the server only when a file actually changed.
# The server picks up everything except the TUI: the TUI is served by
# romacode-server from the compiled-in assets, so a TUI change needs the
# rebuild this script does too.

set -u

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

BIN="target/debug/romacode-server"

if ! command -v cargo >/dev/null 2>&1; then
  echo "[live] cargo is not on PATH" >&2
  exit 1
fi

echo "[live] building romacode-server (debug)"
cargo build --quiet -p romacode-server || exit 1

checksum() {
  find crates -name '*.rs' -not -path '*/target/*' -print0 2>/dev/null \
    | sort -z | xargs -0 cat 2>/dev/null | md5sum | cut -d' ' -f1
}

LAST="$(checksum)"
SERVER_PID=""

stop_server() {
  if [ -n "$SERVER_PID" ]; then
    # a graceful stop: the server's own shutdown path runs, then the kill
    kill "$SERVER_PID" 2>/dev/null
    wait "$SERVER_PID" 2>/dev/null
    SERVER_PID=""
  fi
}

on_exit() {
  stop_server
  exit 0
}
trap on_exit INT TERM

echo "[live] starting $BIN (watching crates/*/src)"
"$BIN" &
SERVER_PID=$!

while :; do
  sleep 1
  NOW="$(checksum)"
  if [ "$NOW" != "$LAST" ]; then
    echo "[live] sources changed; rebuilding"
    if cargo build --quiet -p romacode-server; then
      stop_server
      echo "[live] restarting $BIN"
      "$BIN" &
      SERVER_PID=$!
    else
      echo "[live] the rebuild failed; keeping the running server until sources compile"
    fi
    LAST="$NOW"
  fi
  # a server that exited on its own is not restarted blind: say so and stop
  if ! kill -0 "$SERVER_PID" 2>/dev/null; then
    wait "$SERVER_PID"
    CODE=$?
    echo "[live] the server exited (code $CODE); watching for the next source change"
    SERVER_PID=""
    while [ "$(checksum)" = "$LAST" ]; do sleep 1; done
  fi
done

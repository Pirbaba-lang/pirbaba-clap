#!/bin/sh
# Fuzz widening round 13: build real-clap reference/driver
# (cargo, offline, tooling only) + Pirbaba side (released
# compiler), then run seeded differential modes.
# Usage: sh tools/fuzz-r13/run.sh [seed] [per-tree]
# Env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all),
#      DIVDIR=/path (keep divergence files there)
set -eu
cd "$(dirname "$0")"
ROOT=$(cd ../.. && pwd)
PIRBABA="${PIRBABA:-$HOME/.local/share/pirbaba/pirbaba-0.13.1/pirbaba}"
export PIRBABA_HOME="${PIRBABA_HOME:-$(dirname "$PIRBABA")}"
SEED="${1:-20261230}"
PER="${2:-600}"
MODES="${MODES:-run dyn locale}"
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --offline >/dev/null
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
# Minimal library package copy: fetching the whole repo tree
# recurses through in-repo vendor/ copies and fails; the
# library is src/lib.prr + src/clap/*.prr modules + manifest (CL52 split).
mkdir -p "$TMP/lib/src" "$TMP/pr"
cp "$ROOT/src/lib.prr" "$TMP/lib/src/lib.prr"
cp -r "$ROOT/src/clap" "$TMP/lib/src/clap"
cp "$ROOT/pirbaba.toml" "$TMP/lib/pirbaba.toml"
cp pr/main.prr "$TMP/pr/main.prr"
cat > "$TMP/pr/pirbaba.toml" <<EOF
[package]
name = "clap-fuzz-r13-pr"
version = "0.1.0"
entry = "main.prr"
output = "clap-fuzz-r13-pr"

[dependencies]
clap = { path = "../lib" }
EOF
(cd "$TMP/pr" && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
for mode in $MODES; do
  per=$PER
  [ "$mode" = dyn ] && per=1100
  [ "$mode" = locale ] && per=300
  S24_MODE=$mode S24_DIV="${DIVDIR:-$TMP}/div-$mode.txt" \
    ./target/release/clap-fuzz-r13 "$TMP/pr/clap-fuzz-r13-pr" "$SEED" "$per" || true
  if [ -s "${DIVDIR:-$TMP}/div-$mode.txt" ]; then
    echo "--- first divergences ($mode) ---"
    head -n 40 "${DIVDIR:-$TMP}/div-$mode.txt"
  fi
done

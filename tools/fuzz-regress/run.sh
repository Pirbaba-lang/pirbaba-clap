#!/bin/sh
# Persisted Step 12/13/14 regression fuzz runners (recovered
# from scratch at Step 15 residue; previously not in repo).
# Byte-compares stdout/stderr/exit + matches dump vs real
# clap 4.6.10 (~/workspace/clap-upstream, path deps; Rust
# side is tooling only, never shipped; no Python).
#
# Usage: sh tools/fuzz-regress/run.sh [section]
#   section: s12 | s13dyn | s13derive | s14 | all (default)
#     s12       Step 12 static, seed 20261221 -> 4200 cases
#     s13dyn    Step 13 dynamic completion  -> 923 cases
#     s13derive Step 13 derive trees        -> 759 cases
#     s14       Step 14 round 3 (7 trees, derive3 excluded),
#               fresh seed 777001           -> 4200 cases
#   Regression 5123 = s12 4200 + s13dyn 923.
# Env: PIRBABA=/path/to/pirbaba (default released 0.13.0),
#      S12_SEED, S14_SEED override seeds.
# s14 harness-default seed 333332 also 4200/4200 since
# Step 15 residue A2 (tmpl3 wrap fixed; was 4199/4200).
# Measured trees/seeds only -- not universal parity.
set -eu
cd "$(dirname "$0")"
ROOT=$(cd ../.. && pwd)
PIRBABA="${PIRBABA:-$HOME/.local/share/pirbaba/0.13.0/pirbaba}"
export PIRBABA_HOME="${PIRBABA_HOME:-$(dirname "$PIRBABA")}"
SECTION="${1:-all}"
export PATH="$HOME/.cargo/bin:$PATH"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# Minimal library package copy (whole-repo fetch recurses
# through in-repo vendor/ copies); library is src/lib.prr + src/clap/*.prr (CL52 split).
mkdir -p "$TMP/lib/src"
cp "$ROOT/src/lib.prr" "$TMP/lib/src/lib.prr"
cp -r "$ROOT/src/clap" "$TMP/lib/src/clap"
cp "$ROOT/pirbaba.toml" "$TMP/lib/pirbaba.toml"

build_pr() { # srcdir name [extra files...]
  _src="$1"; _name="$2"; shift 2
  mkdir -p "$TMP/$_name"
  cp "$_src/main.prr" "$TMP/$_name/main.prr"
  for _f in "$@"; do cp "$_src/$_f" "$TMP/$_name/$_f"; done
  cat > "$TMP/$_name/pirbaba.toml" <<EOF
[package]
name = "$_name"
version = "0.1.0"
entry = "main.prr"
output = "$_name"

[dependencies]
clap = { path = "../lib" }
EOF
  (cd "$TMP/$_name" && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}

want() { [ "$SECTION" = all ] || [ "$SECTION" = "$1" ]; }

if want s12 || want s13dyn || want s13derive; then
  (cd s12 && cargo build --release --offline >/dev/null)
fi
if want s12; then
  build_pr s12/pr s12-fuzz-pr
  echo "== s12 static (seed ${S12_SEED:-20261221}) =="
  S12_OUT="$TMP/s12-div.txt" s12/target/release/runner \
    s12/target/release/s12-fuzz-ref "$TMP/s12-fuzz-pr/s12-fuzz-pr" \
    540 "${S12_SEED:-20261221}" || true
  [ -s "$TMP/s12-div.txt" ] && head -n 20 "$TMP/s12-div.txt" || true
fi
if want s13dyn || want s13derive; then
  build_pr s12/pr13 s13-pr gen_d1.prr gen_d2.prr
  mkdir -p "$TMP/fixture"
  cp -r fixture/. "$TMP/fixture/"
  mkdir -p "$TMP/fixture/with dir"
  chmod +x "$TMP/fixture/script.sh" || true
fi
if want s13dyn; then
  echo "== s13 dynamic =="
  S13_FIXTURE="$TMP/fixture" S13_OUT="$TMP/s13dyn-div.txt" \
    s12/target/release/s13run s12/target/release/s13ref \
    "$TMP/s13-pr/s13-pr" dyn || true
  [ -s "$TMP/s13dyn-div.txt" ] && head -n 20 "$TMP/s13dyn-div.txt" || true
fi
if want s13derive; then
  echo "== s13 derive =="
  S13_FIXTURE="$TMP/fixture" S13_OUT="$TMP/s13derive-div.txt" \
    s12/target/release/s13run s12/target/release/s13ref \
    "$TMP/s13-pr/s13-pr" derive || true
  [ -s "$TMP/s13derive-div.txt" ] && head -n 20 "$TMP/s13derive-div.txt" || true
fi
if want s14; then
  (cd s14 && cargo build --release --offline >/dev/null)
  build_pr s14/pr s14-fuzz-pr
  echo "== s14 round 3 (seed ${S14_SEED:-777001}) =="
  S14_OUT="$TMP/s14-div.txt" s14/target/release/runner \
    s14/target/release/s14-fuzz-ref "$TMP/s14-fuzz-pr/s14-fuzz-pr" \
    600 "${S14_SEED:-777001}" \
    tmpl,tmpl2,tmpl3,styles,stylesauto,envinfer,deepglobal || true
  [ -s "$TMP/s14-div.txt" ] && head -n 20 "$TMP/s14-div.txt" || true
fi

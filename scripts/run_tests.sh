#!/bin/sh
# pirbaba-clap Step 1 tests: build demo + subcommand + in-binary
# cases, then assert stdout / stderr / exit codes.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
#        sh scripts/run_tests.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  # installed layout: <dest>/pirbaba with <dest>/std beside it
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0

build_pkg() { # dir
  (cd "$1" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}
for pkg in examples/demo examples/subcommand tests/cases; do
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg"
  else fail=$((fail+1)); echo "FAIL build $pkg"; fi
done

# examples/demo.prr is a byte-identical copy of the package entry
if cmp -s examples/demo.prr examples/demo/main.prr; then
  pass=$((pass+1)); echo "ok examples/demo.prr == examples/demo/main.prr"
else fail=$((fail+1)); echo "FAIL examples/demo.prr drifted"; fi

# check <name> <want_exit> <stdout_substr|-> <stderr_substr|-> cmd...
check() {
  name=$1; want=$2; out_sub=$3; err_sub=$4; shift 4
  set +e; "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?; set -e
  ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "$out_sub" != "-" ]; then grep -qF "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$err_sub" != "-" ]; then grep -qF "$err_sub" "$TMP/err" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

DEMO=examples/demo/demo
SUB=examples/subcommand/subcommand-demo

check "in-binary cases"        0 "PASS " - tests/cases/clap-cases
check "demo greet"             0 "Hello World!" - "$DEMO" -n World
check "demo count"             0 "Hello World!" - "$DEMO" --name World --count 2
check "demo eq form"           0 "Hello Eq!" - "$DEMO" --name=Eq
check "demo short attached"    0 "Hello Jo!" - "$DEMO" -nJo
check "demo debug flag"        0 "Hello World!" "debug: on" "$DEMO" -d -n World
check "demo help"              0 "Usage: demo [OPTIONS] --name <NAME>" - "$DEMO" --help
check "demo help options"      0 "Options:" - "$DEMO" -h
check "demo help default"      0 "[default: 1]" - "$DEMO" --help
check "demo version"           0 "demo 0.1.0" - "$DEMO" --version
check "demo -V"                0 "demo 0.1.0" - "$DEMO" -V
check "demo missing required"  2 - "the following required arguments were not provided:" "$DEMO"
check "demo unknown + tip"     2 - "a similar argument exists: '--name'" "$DEMO" --naem X
check "demo unknown tail"      2 - "For more information, try '--help'." "$DEMO" --bogus
check "demo missing value"     2 - "a value is required for" "$DEMO" --name
check "demo unexpected pos"    2 - "unexpected argument 'extra'" "$DEMO" -n World extra
check "demo flag with value"   2 - "unexpected value 'x' for '--debug'" "$DEMO" -n World --debug=x
check "demo help stdout only"  0 "Print help" - "$DEMO" --help
check "sub help"               0 "Commands:" - "$SUB" --help
check "sub add"                0 "added file.txt" - "$SUB" add file.txt
check "sub status"             0 "clean" - "$SUB" status
check "sub add --help"         0 "Usage: gitish add" - "$SUB" add --help
check "sub help add"           0 "Usage: gitish add" - "$SUB" help add
check "sub bare = help err"    2 - "Usage: gitish" "$SUB"
check "sub unknown + tip"      2 - "a similar subcommand exists: 'status'" "$SUB" stats
check "sub add missing file"   2 - "the following required arguments were not provided:" "$SUB" add
check "sub count combined"     0 "clean" - "$SUB" -vv status
check "sub version"            0 "gitish 0.1.0" - "$SUB" --version

echo "pass=$pass fail=$fail"
[ "$fail" = 0 ]

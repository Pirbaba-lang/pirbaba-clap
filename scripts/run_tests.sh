#!/bin/sh
# pirbaba-clap Steps 1+2 tests: build demos + in-binary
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
for pkg in examples/demo examples/subcommand examples/demo_en examples/demo_bn examples/generate examples/derive tests/cases tools/derive; do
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
  if [ "$out_sub" != "-" ]; then grep -qF -- "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$err_sub" != "-" ]; then grep -qF -- "$err_sub" "$TMP/err" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

DEMO=examples/demo/demo
SUB=examples/subcommand/subcommand-demo
DEMO_EN=examples/demo_en/demo-en
DEMO_BN=examples/demo_bn/demo-bn
GEN=examples/generate/generate-demo
DERIVE=examples/derive/derive-demo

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

# --- Step 2 shell assertions ---
check "demo_en greet"          0 "Hello World!" - "$DEMO_EN" -n World -c 2
check "demo_en help"           0 "Usage: demo [OPTIONS] --name <NAME>" - "$DEMO_EN" --help
check "demo_en ranged error"   2 - "42 is not in 1..=10" "$DEMO_EN" -n World -c 42
check "demo_bn greet"          0 "Hello Rahim!" - "$DEMO_BN" -n Rahim
check "generate bash"          0 "complete -o nosort -o bashdefault -o default -F _demo demo" - "$GEN" --generate bash
check "generate bash values"   0 "compgen -W \"red green blue" - "$GEN" --generate bash
check "generate zsh"           0 "#compdef demo" - "$GEN" --generate zsh
check "generate zsh sub"       0 "'add:Add a file'" - "$GEN" --generate zsh
check "generate fish"          0 "__fish_use_subcommand" - "$GEN" --generate fish
check "generate elvish"        0 "edit:completion:arg-completer[demo]" - "$GEN" --generate elvish
check "generate powershell"    0 "Register-ArgumentCompleter -Native -CommandName 'demo'" - "$GEN" --generate powershell
check "generate man TH"        0 ".TH demo 1" - "$GEN" --generate man
check "generate man sub ref"   0 'demo\-add(1)' - "$GEN" --generate man
check "generate bad shell"     2 - "[possible values: bash, zsh, fish, elvish, powershell, man]" "$GEN" --generate tcsh
check "derive greet"           0 "Hello World!" - "$DERIVE" -n World -c 2
check "derive help"            0 "Usage: greet [OPTIONS] --name <NAME> [COMMAND]" - "$DERIVE" --help
check "derive ranged error"    2 - "42 is not in 1..=10" "$DERIVE" -n World -c 42

# derive generator (Pirbaba tool) output is byte-identical
DERIVE_TOOL=tools/derive/pirbaba-clap-derive
if "$DERIVE_TOOL" examples/derive/schema.toml -o "$TMP/generated.prr" >/dev/null \
   && cmp -s "$TMP/generated.prr" examples/derive/generated.prr; then
  pass=$((pass+1)); echo "ok derive codegen drift (pirbaba tool)"
else fail=$((fail+1)); echo "FAIL derive codegen drift"; fi

# --- Step 3 shell assertions ---
check "dynamic COMPLETE=bash"  0 "_PIRBABA_CLAP_COMPLETE=1" - env COMPLETE=bash "$GEN"
check "dynamic sub candidates" 0 "status" - env _PIRBABA_CLAP_COMPLETE=1 "$GEN" st
check "dynamic flag candidates" 0 "--color" - env _PIRBABA_CLAP_COMPLETE=1 "$GEN" --co
check "dynamic value candidates" 0 "red" - env _PIRBABA_CLAP_COMPLETE=1 "$GEN" --color r
check "derive tool help"       0 "Usage: pirbaba-clap-derive" - "$DERIVE_TOOL" --help
printf 'name = "x"\n[[arg]]\nid = "a"\nbogus_key = "y"\n' > "$TMP/bad1.toml"
check "derive unknown key"     1 - "unknown" "$DERIVE_TOOL" "$TMP/bad1.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "nope"\n' > "$TMP/bad2.toml"
check "derive unknown type"    1 - "unknown arg type" "$DERIVE_TOOL" "$TMP/bad2.toml"
printf '[[arg]]\nid = "a"\n' > "$TMP/bad3.toml"
check "derive missing name"    1 - "root name is required" "$DERIVE_TOOL" "$TMP/bad3.toml"
# wider schema: count/possible/bool_value/f64/set_false/env/alias
cat > "$TMP/wide.toml" <<'EOF2'
name = "wide"
version = "2.0"
about = "Wide schema"
[[arg]]
id = "verbose"
type = "count"
short = "v"
long = "verbose"
[[arg]]
id = "mode"
long = "mode"
possible = ["fast", "slow"]
default = "fast"
[[arg]]
id = "ratio"
type = "f64"
long = "ratio"
default = "1.5"
[[arg]]
id = "color"
long = "no-color"
action = "set_false"
[[arg]]
id = "token"
long = "token"
env = "WIDE_TOKEN"
EOF2
mkdir -p "$TMP/widepkg"
if "$DERIVE_TOOL" "$TMP/wide.toml" -o "$TMP/widepkg/generated.prr" >/dev/null 2>&1; then
  pass=$((pass+1)); echo "ok derive wide schema generates"
else fail=$((fail+1)); echo "FAIL derive wide schema generates"; fi
cat > "$TMP/widepkg/pirbaba.toml" <<EOF2
[package]
name = "widepkg"
version = "0.1.0"
entry = "main.prr"
output = "widepkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/widepkg/main.prr" <<'EOF2'
byabohar std;
byabohar clap;
byabohar generated;
kaj mul() -> songkhya {
  dhoro bodlano args: WideArgs = wide_parse();
  dhoro a: songkhya = nijlekha_chhapao_line(&args.mode);
  dhoro b: songkhya = songkhya_chhapao_line(args.verbose);
  jodi args.color { dhoro c: songkhya = chhapao_line("color-on"); } nahole { dhoro c: songkhya = chhapao_line("color-off"); }
  ferot 0;
}
EOF2
# generated module must sit beside main as generated.prr; check
# the toolchain resolves it, else inline it
if (cd "$TMP/widepkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive wide schema builds"
  check "derive wide runs" 0 "slow" - "$TMP/widepkg/widepkg" -vv --mode slow --no-color
else
  # fallback: inline generated code into main
  python3 - "$TMP/widepkg" <<'PYEOF2'
import sys
d=sys.argv[1]
gen=open(d+'/generated.prr').read()
main=open(d+'/main.prr').read().replace('byabohar generated;'+chr(10),'')
lines=[l for l in gen.splitlines() if not l.startswith('byabohar ')]
open(d+'/main.prr','w').write(main+chr(10)+chr(10).join(lines)+chr(10))
PYEOF2
  if (cd "$TMP/widepkg" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
    pass=$((pass+1)); echo "ok derive wide schema builds (inlined)"
    check "derive wide runs" 0 "slow" - "$TMP/widepkg/widepkg" -vv --mode slow --no-color
  else fail=$((fail+1)); echo "FAIL derive wide schema builds"; fi
fi

# shell syntax checks where the shell exists (honest skip otherwise)
"$GEN" --generate bash > "$TMP/demo.bash"
if bash -n "$TMP/demo.bash"; then pass=$((pass+1)); echo "ok bash -n completion"
else fail=$((fail+1)); echo "FAIL bash -n completion"; fi
"$GEN" --generate zsh > "$TMP/_demo"
if command -v zsh >/dev/null 2>&1; then
  if zsh -n "$TMP/_demo"; then pass=$((pass+1)); echo "ok zsh -n completion"
  else fail=$((fail+1)); echo "FAIL zsh -n completion"; fi
else echo "skip zsh -n (zsh not installed)"; fi
"$GEN" --generate fish > "$TMP/demo.fish"
if command -v fish >/dev/null 2>&1; then
  if fish --no-execute "$TMP/demo.fish"; then pass=$((pass+1)); echo "ok fish --no-execute completion"
  else fail=$((fail+1)); echo "FAIL fish --no-execute completion"; fi
else echo "skip fish --no-execute (fish not installed)"; fi

# man page roff validation where groff exists
"$GEN" --generate man > "$TMP/demo.1"
if command -v groff >/dev/null 2>&1; then
  # --error-exit is not in older groff; warnings go to stderr, so
  # require both exit 0 and an empty warning stream.
  if groff -man -Tascii -ww "$TMP/demo.1" >/dev/null 2>"$TMP/groff.err" && [ ! -s "$TMP/groff.err" ]; then
    pass=$((pass+1)); echo "ok groff man page"
  else fail=$((fail+1)); echo "FAIL groff man page"; cat "$TMP/groff.err"; fi
else echo "skip groff man check (groff not installed)"; fi


echo "pass=$pass fail=$fail"
[ "$fail" = 0 ]

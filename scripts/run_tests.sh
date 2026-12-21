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
for pkg in examples/demo examples/subcommand examples/demo_en examples/demo_bn examples/generate examples/derive examples/os_env examples/realworld tests/cases tools/derive; do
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
OSENV=examples/os_env/os-env-demo
DERIVE=examples/derive/derive-demo

check "in-binary cases"        0 "PASS " - tests/cases/clap-cases
# Step 7 F: API reference covers every public name in lib.prr
check "api docs coverage"      0 "missing=0" - sh scripts/check_api_docs.sh
# Step 7 E: real-world consumer shapes (ripgrep-style + git-style)
check "realworld search"       0 "search:needle ignore-case line-number" - examples/realworld/realworld -in needle src
check "realworld git commit"   0 "git:commit" - examples/realworld/realworld commit -m init
check "realworld git help"     0 "Usage: pgit <COMMAND>" - examples/realworld/realworld git-help
check "realworld search help"  0 "Usage: psearch [OPTIONS] <pattern> [path]..." - examples/realworld/realworld --help
# Step 5 C: env invalid UTF-8 (OsString keeps bytes, String errors)
check "env os invalid utf8"    0 "path-len 5" - env "OS_PATH=$(printf '\377\376abc')" "$OSENV"
check "env string invalid utf8" 2 - "invalid UTF-8 was detected" env "OS_NAME=$(printf '\377\376')" "$OSENV"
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
check "generate bash"          0 "complete -F _demo -o nosort -o bashdefault -o default demo" - "$GEN" --generate bash
check "generate bash values"   0 "compgen -W \"red green blue" - "$GEN" --generate bash
check "generate zsh"           0 "#compdef demo" - "$GEN" --generate zsh
check "generate zsh sub"       0 "'add:Add a file'" - "$GEN" --generate zsh
check "generate fish"          0 "__fish_demo_needs_command" - "$GEN" --generate fish
check "generate elvish"        0 "edit:completion:arg-completer[demo]" - "$GEN" --generate elvish
check "generate powershell"    0 "Register-ArgumentCompleter -Native -CommandName 'demo'" - "$GEN" --generate powershell
check "generate man TH"        0 ".TH demo 1" - "$GEN" --generate man
check "generate man sub ref"   0 'demo\-add(1)' - "$GEN" --generate man
check "generate bad shell"     2 - "[possible values: bash, zsh, fish, elvish, powershell, man]" "$GEN" --generate tcsh
check "derive greet"           0 "Hello World!" - "$DERIVE" -n World -c 2
check "derive help"            0 "Usage: greet [OPTIONS] --name <NAME> [COMMAND]" - "$DERIVE" --help
check "derive ranged error"    2 - "42 is not in 1..=10" "$DERIVE" -n World -c 42
check "derive value_enum default" 0 "mode: normal" - "$DERIVE" -n World
check "derive value_enum ignore_case" 0 "mode: loud" - "$DERIVE" -n World --mode LOUD
check "derive value_enum invalid" 2 - "possible values: normal, loud" "$DERIVE" -n World --mode bogus
check "derive os default"      0 "output: greet.txt" - "$DERIVE" -n World
check "derive string twin"     0 "en name: World" - "$DERIVE" -n World

# derive generator (Pirbaba tool) output is byte-identical
DERIVE_TOOL=tools/derive/pirbaba-clap-derive
if "$DERIVE_TOOL" examples/derive/schema.toml -o "$TMP/generated.prr" >/dev/null \
   && cmp -s "$TMP/generated.prr" examples/derive/generated.prr; then
  pass=$((pass+1)); echo "ok derive codegen drift (pirbaba tool)"
else fail=$((fail+1)); echo "FAIL derive codegen drift"; fi

# --- Step 5 A dynamic completion (upstream unstable-dynamic) ---
check "dynamic COMPLETE=bash registration" 0 "_clap_complete_demo" - env COMPLETE=bash "$GEN"
check "dynamic COMPLETE=fish registration" 0 "complete --keep-order --exclusive --command demo" - env COMPLETE=fish "$GEN"
check "dynamic fish sub candidates" 0 "status" - env COMPLETE=fish "$GEN" -- demo st
check "dynamic fish flag candidates" 0 "--color" - env COMPLETE=fish "$GEN" -- demo --co
check "dynamic fish value candidates" 0 "red" - env COMPLETE=fish "$GEN" -- demo --color r
check "dynamic bash callback" 0 "status" - env COMPLETE=bash _CLAP_COMPLETE_INDEX=1 "$GEN" -- demo ""
check "dynamic unknown shell" 2 - "error: unknown shell \`tcsh\`" env COMPLETE=tcsh "$GEN"
check "dynamic COMPLETE=0 runs app" 0 "Hello World!" - env COMPLETE=0 "$GEN" --name World
check "dynamic default completer absolute" 0 "COMPLETE=fish $PWD/$GEN --" - env COMPLETE=fish "$PWD/$GEN"
check "dynamic old protocol retired" 2 - "unrecognized subcommand" env _PIRBABA_CLAP_COMPLETE=1 "$GEN" st
check "derive tool help"       0 "Usage: pirbaba-clap-derive" - "$DERIVE_TOOL" --help
printf 'name = "x"\n[[arg]]\nid = "a"\nbogus_key = "y"\n' > "$TMP/bad1.toml"
check "derive unknown key"     1 - "unknown" "$DERIVE_TOOL" "$TMP/bad1.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "nope"\n' > "$TMP/bad2.toml"
check "derive unknown type"    1 - "unknown arg type" "$DERIVE_TOOL" "$TMP/bad2.toml"
printf '[[arg]]\nid = "a"\n' > "$TMP/bad3.toml"
check "derive missing name"    1 - "root name is required" "$DERIVE_TOOL" "$TMP/bad3.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "value_enum"\n' > "$TMP/bad4.toml"
check "derive enum no variants" 1 - "requires variants" "$DERIVE_TOOL" "$TMP/bad4.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ndefault = "d"\ndefault_os = "e"\n' > "$TMP/bad5.toml"
check "derive default+os"      1 - "both set" "$DERIVE_TOOL" "$TMP/bad5.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "i64"\nmin = 5\nmax = 2\n' > "$TMP/bad6.toml"
check "derive min>max"         1 - "min is greater than max" "$DERIVE_TOOL" "$TMP/bad6.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\n[[arg]]\nid = "a"\n' > "$TMP/bad7.toml"
check "derive dup id"          1 - "duplicate generated field" "$DERIVE_TOOL" "$TMP/bad7.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "string"\nignore_case = true\n' > "$TMP/bad8.toml"
check "derive ignore_case orphan" 1 - "ignore_case requires" "$DERIVE_TOOL" "$TMP/bad8.toml"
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
byabohar alloc;
byabohar io;
byabohar vec;
byabohar string;
byabohar unicode;
byabohar file;
byabohar fs;
byabohar env;
byabohar process;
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
  # inline generated code into main (shell only, no Python)
  grep -v '^byabohar generated;$' "$TMP/widepkg/main.prr" > "$TMP/widepkg/main.inline"
  grep -v '^byabohar ' "$TMP/widepkg/generated.prr" >> "$TMP/widepkg/main.inline"
  mv "$TMP/widepkg/main.inline" "$TMP/widepkg/main.prr"
  if (cd "$TMP/widepkg" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
    pass=$((pass+1)); echo "ok derive wide schema builds (inlined)"
    check "derive wide runs" 0 "slow" - "$TMP/widepkg/widepkg" -vv --mode slow --no-color
  else fail=$((fail+1)); echo "FAIL derive wide schema builds"; fi
fi



# --- Step 4 B: derive chunked structs (>8 fields) ---
# schema generation in shell (no Python in Pirbaba repos)
{
  printf 'name = "big"\nversion = "1.0"\nabout = "Big schema"\n'
  i=1
  while [ "$i" -le 10 ]; do
    printf '[[arg]]\nid = "f%s"\nlong = "f%s"\ntype = "string"\ndefault = "v%s"\n' "$i" "$i" "$i"
    i=$((i+1))
  done
  printf '[[arg]]\nid = "num"\nlong = "num"\ntype = "i64"\ndefault = "7"\n'
  printf '[[arg]]\nid = "tag"\nlong = "tag"\naction = "append"\ntype = "string"\n'
  printf '[[subcommand]]\nname = "run"\nabout = "Run it"\n'
  printf '[[subcommand.arg]]\nid = "file"\nrequired = true\ntype = "string"\n'
} > "$TMP/big.toml"
# 57 flattened fields: over the 56 chunked capacity
{
  printf 'name = "huge"\n'
  i=1
  while [ "$i" -le 57 ]; do
    printf '[[arg]]\nid = "f%s"\nlong = "f%s"\ntype = "i64"\ndefault = "1"\n' "$i" "$i"
    i=$((i+1))
  done
} > "$TMP/huge.toml"
mkdir -p "$TMP/bigpkg"
if "$DERIVE_TOOL" "$TMP/big.toml" -o "$TMP/bigpkg/generated.prr" >/dev/null 2>&1 \
   && grep -q "BigArgsChunk0" "$TMP/bigpkg/generated.prr" \
   && grep -q "BigArgsChunk1" "$TMP/bigpkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive chunked schema generates (2 chunks)"
else fail=$((fail+1)); echo "FAIL derive chunked schema generates"; fi
cat > "$TMP/bigpkg/pirbaba.toml" <<EOF2
[package]
name = "bigpkg"
version = "0.1.0"
entry = "main.prr"
output = "bigpkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/bigpkg/main.prr" <<'EOF2'
byabohar alloc;
byabohar io;
byabohar vec;
byabohar string;
byabohar unicode;
byabohar file;
byabohar fs;
byabohar env;
byabohar process;
byabohar clap;
byabohar generated;
kaj mul() -> songkhya {
  dhoro bodlano args: BigArgs = big_parse();
  dhoro bodlano f10: nijlekha = nijlekha_notun();
  dhoro s0: songkhya = nijlekha_shuru(&bodlano f10);
  dhoro g: bul = big_args_f10(&args, &bodlano f10);
  dhoro a: songkhya = nijlekha_chhapao_line(&f10);
  dhoro b: songkhya = songkhya_chhapao_line(big_args_num(&args));
  dhoro bodlano tags: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro ts: songkhya = vektor_shuru(&bodlano tags);
  dhoro n: songkhya = big_args_tag(&args, &bodlano tags);
  dhoro c: songkhya = songkhya_chhapao_line(n);
  jodi big_args_run_present(&args) {
    dhoro bodlano file: nijlekha = nijlekha_notun();
    dhoro fs: songkhya = nijlekha_shuru(&bodlano file);
    dhoro gf: bul = big_args_run_file(&args, &bodlano file);
    dhoro d: songkhya = chhapao("run ");
    dhoro e: songkhya = nijlekha_chhapao_line(&file);
  }
  ferot 0;
}
EOF2
if (cd "$TMP/bigpkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive chunked builds"
  check "derive chunked accessors" 0 "hello" - "$TMP/bigpkg/bigpkg" --f10 hello --num 42 --tag a --tag b
  check "derive chunked subcommand straddle" 0 "run data.txt" - "$TMP/bigpkg/bigpkg" run data.txt
else fail=$((fail+1)); echo "FAIL derive chunked builds"; fi
check "derive 57 fields errors" 1 - "exceeds 56-field chunked capacity" "$DERIVE_TOOL" "$TMP/huge.toml" -o "$TMP/huge.prr"
printf 'name = "x"\n[[arg]]\nid = "chunk0"\nlong = "chunk0"\n' > "$TMP/reserved.toml"
check "derive reserved chunk0 errors" 1 - "reserved" "$DERIVE_TOOL" "$TMP/reserved.toml" -o "$TMP/reserved.prr"

# --- Step 4 shell assertions: OsString / InvalidUtf8 ---
BADUTF8=$(printf '\377\376a')
check "invalid utf8 string arg" 2 - "error: invalid UTF-8 was detected in one or more arguments" "$DEMO_EN" --name "$BADUTF8"
mkdir -p "$TMP/ospkg"
cat > "$TMP/ospkg/pirbaba.toml" <<EOF2
[package]
name = "ospkg"
version = "0.1.0"
entry = "main.prr"
output = "ospkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/ospkg/main.prr" <<'EOF2'
use alloc;
use io;
use vec;
use string;
use unicode;
use file;
use fs;
use env;
use process;
use clap;
fn main() -> i64 {
  let mut cmd: Command = command!("osdemo", "1.0");
  let mut a1: Arg = cmd.arg_new("name").long("name").value_parser_os_string();
  let mut a2: Arg = cmd.arg_new("vals").long("vals").action_append().value_parser_path_buf();
  let mut m: ArgMatches = cmd.get_matches();
  let mut os: OsString = OsString::new();
  let g: bool = m.get_one_os("name", &mut os);
  let a: i64 = print("len=");
  let b: i64 = println_i64(os.len());
  let mut i: i64 = 0;
  while i < os.len() {
    let c: i64 = print("byte=");
    let d: i64 = println_i64(os.byte_at(i));
    i = i + 1;
  }
  if os.is_valid_utf8() { let e: i64 = println("valid"); } else { let e: i64 = println("invalid"); }
  let mut os2: OsString = OsString::new();
  if m.get_many_os_at("vals", 1, &mut os2) {
    let f: i64 = print("vals1len=");
    let h: i64 = println_i64(os2.len());
  }
  return 0;
}
EOF2
if (cd "$TMP/ospkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok os_string pkg builds (macro command!)"
  check "os_string invalid bytes preserved" 0 "byte=255" - "$TMP/ospkg/ospkg" --name "$BADUTF8" --vals ok --vals "$BADUTF8"
  check "os_string invalid flagged" 0 "invalid" - "$TMP/ospkg/ospkg" --name "$BADUTF8"
  check "os_string many_os_at" 0 "vals1len=3" - "$TMP/ospkg/ospkg" --name x --vals ok --vals "$BADUTF8"
else fail=$((fail+1)); echo "FAIL os_string pkg builds"; fi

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


# --- Step 6: COLUMNS end-to-end (stdout redirected, so the
# COLUMNS path is exercised; terminal-beats-COLUMNS needs a pty)
if COLUMNS=40 "$DEMO" --help >"$TMP/columns.out" 2>/dev/null \
   && awk 'length($0) > 42 { bad=1 } END { exit bad }' "$TMP/columns.out"; then
  pass=$((pass+1)); echo "ok COLUMNS=40 wraps help"
else fail=$((fail+1)); echo "FAIL COLUMNS=40 wraps help"; cat "$TMP/columns.out"; fi
if COLUMNS=notanumber "$DEMO" --help >"$TMP/columns2.out" 2>/dev/null \
   && grep -q "Usage:" "$TMP/columns2.out"; then
  pass=$((pass+1)); echo "ok bad COLUMNS falls back"
else fail=$((fail+1)); echo "FAIL bad COLUMNS falls back"; fi

# --- Step 6: derive rename_all (kebab + explicit rename +
# verbatim overlay + alias/help/hide + default canonicalised)
cat > "$TMP/rename.toml" <<'EOF2'
name = "modes"
version = "1.0"
[[arg]]
id = "mode"
long = "mode"
type = "value_enum"
rename_all = "kebab-case"
variants = ["FastMode", "HTTPServer", "SecretMode"]
ignore_case = true
default = "FastMode"
[[arg.variant]]
name = "FastMode"
alias = "turbo"
help = "Go fast"
[[arg.variant]]
name = "HTTPServer"
rename = "httpd"
[[arg.variant]]
name = "SecretMode"
hide = true
rename_all = "verbatim"
EOF2
if "$DERIVE_TOOL" "$TMP/rename.toml" -o "$TMP/rename.prr" >/dev/null 2>&1 \
   && grep -q 'variant("fast-mode")' "$TMP/rename.prr" \
   && grep -q 'variant("httpd")' "$TMP/rename.prr" \
   && grep -q 'variant("SecretMode")' "$TMP/rename.prr" \
   && grep -q 'variant_hide("SecretMode")' "$TMP/rename.prr" \
   && grep -q 'variant_alias("fast-mode", "turbo")' "$TMP/rename.prr" \
   && grep -q 'default_value("fast-mode")' "$TMP/rename.prr"; then
  pass=$((pass+1)); echo "ok derive rename_all generates canonical names"
else fail=$((fail+1)); echo "FAIL derive rename_all generates"; fi
cat > "$TMP/rename_bad.toml" <<'EOF2'
name = "bad"
[[arg]]
id = "mode"
long = "mode"
type = "value_enum"
rename_all = "screaming-kebab-case"
variants = ["FastMode"]
EOF2
check "derive rename_all screaming-kebab rejected" 1 - "rename_all" "$DERIVE_TOOL" "$TMP/rename_bad.toml"
cat > "$TMP/rename_bad2.toml" <<'EOF2'
name = "bad"
[[arg]]
id = "mode"
long = "mode"
type = "string"
rename_all = "kebab-case"
EOF2
check "derive rename_all non-value_enum rejected" 1 - "rename_all" "$DERIVE_TOOL" "$TMP/rename_bad2.toml"


echo "pass=$pass fail=$fail"
[ "$fail" = 0 ]

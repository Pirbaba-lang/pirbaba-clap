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
for pkg in examples/demo examples/subcommand examples/demo_en examples/demo_bn examples/generate examples/derive examples/os_env examples/realworld tests/cases tests/thread_locale tests/thread_render tools/derive; do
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
# Step 12: per-Command locale -- 9 threads, own Command each,
# locales cycling EN/BN/BL, help+error renders must not bleed
# (was ~17% wrong-locale with the CL_LOCALE global).
check "thread locale no bleed" 0 "wrong_help=0 wrong_err=0" - tests/thread_locale/thread-locale
# Step 13: per-Command/per-parse render state -- 9 threads,
# own Command each, kinds cycling Always+Styles+long-help+
# sequence-width / Never+short / Auto+short, 600 help renders
# + 600 error parses per thread must not bleed (before Step 13
# ~15-18% of help renders and ~13-14% of errors were wrong:
# colour, Styles, long/short and width mode were process
# globals). Remaining process state is the env/tty cache and
# the arena; see docs/API.md thread-safety for the exact
# supported/unsupported sharing this does and does not prove.
check "thread render no bleed" 0 "wrong_help=0 wrong_err=0 wrong_color=0 wrong_styles=0 wrong_long=0 wrong_width=0" - tests/thread_render/thread-render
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
check "derive nested dispatch" 0 "add remote https://example.com" - "$DERIVE" -n World add file.txt remote https://example.com
check "derive nested help"     0 "Usage: greet add <FILE> remote" - "$DERIVE" -n World add file.txt remote --help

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
check "derive unknown key points at SCHEMA.md" 1 - "docs/SCHEMA.md" "$DERIVE_TOOL" "$TMP/bad1.toml"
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
# Step 23 derive keys: flatten_help, singular required_if_eq /
# requires_if, env_os / default_missing_*_os
cat > "$TMP/s23.toml" <<'EOF2'
name = "s23tool"
flatten_help = true
[[arg]]
id = "mode"
long = "mode"
[[arg]]
id = "cfg"
long = "cfg"
required_if_eq = "mode=fast,slow"
[[arg]]
id = "out"
long = "out"
requires_if = "a=b=cfg"
[[arg]]
id = "tok"
long = "tok"
env_os = "S23_TOK"
[[arg]]
id = "tag"
long = "tag"
num_args = 0
default_missing_values_os = ["m1", "m2"]
[[subcommand]]
name = "add"
about = "Add a file"
EOF2
if "$DERIVE_TOOL" "$TMP/s23.toml" -o "$TMP/s23.prr" >/dev/null \
   && grep -q 'flatten_help(sotto)' "$TMP/s23.prr" \
   && grep -q 'required_if_eq("mode", "fast,slow")' "$TMP/s23.prr" \
   && grep -q 'requires_if("a=b", "cfg")' "$TMP/s23.prr" \
   && grep -q 'env_os(&' "$TMP/s23.prr" \
   && grep -q 'default_missing_values_os(&' "$TMP/s23.prr"; then
  pass=$((pass+1)); echo "ok derive step23 keys"
else fail=$((fail+1)); echo "FAIL derive step23 keys"; fi
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nrequired_if_eq = "noequals"\n' > "$TMP/bad9.toml"
check "derive singular pair format" 1 - "required_if_eq must look like" "$DERIVE_TOOL" "$TMP/bad9.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nrequires_if = "v=ghost"\n' > "$TMP/bad10.toml"
check "derive singular pair unknown id" 1 - "unknown arg id 'ghost'" "$DERIVE_TOOL" "$TMP/bad10.toml"
# Step 24 derive Unicode short/value_delimiter: one
# Unicode character, not one byte (upstream char)
cat > "$TMP/s24uni.toml" <<'EOF2'
name = "unitool"
[[arg]]
id = "name"
short = "é"
long = "name"
[[arg]]
id = "tag"
short = "ক"
long = "tag"
[[arg]]
id = "items"
long = "items"
value_delimiter = "é"
EOF2
mkdir -p "$TMP/s24unipkg"
if "$DERIVE_TOOL" "$TMP/s24uni.toml" -o "$TMP/s24unipkg/generated.prr" >/dev/null 2>&1 \
   && grep -q 'short("é")' "$TMP/s24unipkg/generated.prr" \
   && grep -q 'short("ক")' "$TMP/s24unipkg/generated.prr" \
   && grep -q 'value_delimiter("é")' "$TMP/s24unipkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive unicode short generates"
else fail=$((fail+1)); echo "FAIL derive unicode short generates"; fi
cat > "$TMP/s24unipkg/pirbaba.toml" <<EOF2
[package]
name = "s24unipkg"
version = "0.1.0"
entry = "main.prr"
output = "s24unipkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s24unipkg/main.prr" <<'EOF2'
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
  dhoro bodlano args: UnitoolArgs = unitool_parse();
  dhoro bodlano name: nijlekha = nijlekha_notun();
  dhoro ns: songkhya = nijlekha_shuru(&bodlano name);
  dhoro g1: bul = unitool_args_name(&args, &bodlano name);
  dhoro a: songkhya = chhapao("name:");
  dhoro b: songkhya = nijlekha_chhapao_line(&name);
  dhoro bodlano tag: nijlekha = nijlekha_notun();
  dhoro ts: songkhya = nijlekha_shuru(&bodlano tag);
  dhoro g2: bul = unitool_args_tag(&args, &bodlano tag);
  dhoro c: songkhya = chhapao("tag:");
  dhoro d: songkhya = nijlekha_chhapao_line(&tag);
  dhoro bodlano items: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro is0: songkhya = vektor_shuru(&bodlano items);
  dhoro n: songkhya = unitool_args_items(&args, &bodlano items);
  dhoro e: songkhya = chhapao("items:");
  dhoro f: songkhya = songkhya_chhapao_line(n);
  ferot 0;
}
EOF2
if (cd "$TMP/s24unipkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive unicode short pkg builds"
  check "derive unicode short runs" 0 "name:x" - "$TMP/s24unipkg/s24unipkg" -é x -ক y --items "aéb"
  check "derive unicode delimiter splits" 0 "items:2" - "$TMP/s24unipkg/s24unipkg" -é x -ক y --items "aéb"
else fail=$((fail+1)); echo "FAIL derive unicode short pkg builds"; fi
printf 'name = "x"\n[[arg]]\nid = "a"\nshort = "éx"\n' > "$TMP/s24bad.toml"
check "derive unicode short two chars errors" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s24bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nshort = "e\314\201"\n' > "$TMP/s24bad.toml"
check "derive unicode short combining errors" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s24bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nvalue_delimiter = "éé"\n' > "$TMP/s24bad.toml"
check "derive unicode delimiter two chars errors" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s24bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nshort = "\303\050"\n' > "$TMP/s24bad.toml"
check "derive unicode short invalid utf8 errors" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s24bad.toml"
# Step 25 derive keys (worker B): Step 24 builder
# additions as schema keys -- command override_help /
# display_name / subcommand_negates_reqs / help_expected
# / next_line_help / hide_possible_values, arg
# value_names / default_values_if(s) / short aliases /
# group(s) / raw / number_of_values, group arg /
# conflicts_with_all / requires_all, ValueParser
# spellings, external_subcommand_value_parser
cat > "$TMP/s25.toml" <<'EOF2'
name = "s25demo"
version = "1.0"
about = "Step 25 derive demo"
display_name = "s25disp"
next_line_help = true
hide_possible_values = true
[[arg]]
id = "mode"
long = "mode"
help = "Mode"
possible = ["fast", "slow"]
default = "fast"
[[arg]]
id = "pair"
long = "pair"
help = "Pair"
num_args = 2
value_names = ["KEY", "VAL"]
default_values_if = ["mode=fast:a,b"]
[[arg]]
id = "extra"
long = "extra"
help = "Extra"
num_args = 2
default_values_ifs = ["mode:one,two"]
[[arg]]
id = "verbose"
short = "v"
long = "verbose"
type = "count"
help = "Verbosity"
short_alias = "w"
visible_short_alias = "q"
short_aliases = ["x"]
visible_short_aliases = ["y"]
[[arg]]
id = "color"
long = "color"
help = "Color"
possible = ["red", "blue"]
value_parser = "possible_values"
[[arg]]
id = "flag"
long = "flag"
type = "bool"
help = "Flag"
group = "opts"
[[arg]]
id = "other"
long = "other"
type = "bool"
help = "Other"
groups = ["opts"]
[[group]]
id = "opts"
args = ["flag"]
multiple = true
conflicts_with_all = ["pair"]
requires_all = ["mode"]
[[subcommand]]
name = "run"
about = "Run it"
subcommand_negates_reqs = true
help_expected = true
override_help = "CUSTOM RUN HELP"
[[subcommand.arg]]
id = "target"
help = "Target"
EOF2
mkdir -p "$TMP/s25pkg"
if "$DERIVE_TOOL" "$TMP/s25.toml" -o "$TMP/s25pkg/generated.prr" >/dev/null 2>&1 \
   && grep -q 'display_name("s25disp")' "$TMP/s25pkg/generated.prr" \
   && grep -q 'value_names(&ids_' "$TMP/s25pkg/generated.prr" \
   && grep -q 'default_values_if("mode=fast", &ids_' "$TMP/s25pkg/generated.prr" \
   && grep -q 'default_values_ifs("mode", &ids_' "$TMP/s25pkg/generated.prr" \
   && grep -q 'short_aliases(&ids_' "$TMP/s25pkg/generated.prr" \
   && grep -q 'ValueParser::possible_values(&ids_' "$TMP/s25pkg/generated.prr" \
   && grep -q 'override_help("CUSTOM RUN HELP")' "$TMP/s25pkg/generated.prr" \
   && grep -q 'conflicts_with_all(&ids_' "$TMP/s25pkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive step25 keys generate"
else fail=$((fail+1)); echo "FAIL derive step25 keys generate"; fi
cat > "$TMP/s25pkg/pirbaba.toml" <<EOF2
[package]
name = "s25pkg"
version = "0.1.0"
entry = "main.prr"
output = "s25pkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s25pkg/main.prr" <<'EOF2'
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
  dhoro bodlano args: S25demoArgs = s25demo_parse();
  dhoro bodlano pair: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro ps: songkhya = vektor_shuru(&bodlano pair);
  dhoro pn: songkhya = s25demo_args_pair(&args, &bodlano pair);
  dhoro a: songkhya = chhapao("pair:");
  dhoro b: songkhya = songkhya_chhapao_line(pn);
  dhoro bodlano extra: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro es: songkhya = vektor_shuru(&bodlano extra);
  dhoro en: songkhya = s25demo_args_extra(&args, &bodlano extra);
  dhoro c: songkhya = chhapao("extra:");
  dhoro d: songkhya = songkhya_chhapao_line(en);
  dhoro e: songkhya = chhapao("verbose:");
  dhoro f: songkhya = songkhya_chhapao_line(s25demo_args_verbose(&args));
  ferot 0;
}
EOF2
if (cd "$TMP/s25pkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step25 pkg builds"
  check "derive step25 dvif hit" 0 "pair:2" - "$TMP/s25pkg/s25pkg"
  check "derive step25 dvif miss" 0 "pair:0" - "$TMP/s25pkg/s25pkg" --mode slow
  check "derive step25 short aliases" 0 "verbose:4" - "$TMP/s25pkg/s25pkg" -w -q -x -y
  check "derive step25 value_names help" 0 "--pair <KEY> <VAL>" - "$TMP/s25pkg/s25pkg" --help
  check "derive step25 override_help" 0 "CUSTOM RUN HELP" - "$TMP/s25pkg/s25pkg" run --help
  check "derive step25 display_name version" 0 "s25disp 1.0" - "$TMP/s25pkg/s25pkg" --version
  check "derive step25 possible_values parser" 2 - "possible values: red, blue" "$TMP/s25pkg/s25pkg" --color green
  check "derive step25 group conflicts_with_all" 2 - "cannot be used with" "$TMP/s25pkg/s25pkg" --flag --pair a b
else fail=$((fail+1)); echo "FAIL derive step25 pkg builds"; fi
cat > "$TMP/s25ext.toml" <<'EOF2'
name = "exttool"
version = "1.0"
about = "External demo"
external_subcommand = true
external_subcommand_value_parser = "i64"
dont_collapse_args_in_usage = true
EOF2
mkdir -p "$TMP/s25extpkg"
"$DERIVE_TOOL" "$TMP/s25ext.toml" -o "$TMP/s25extpkg/generated.prr" >/dev/null 2>&1 || true
cat > "$TMP/s25extpkg/pirbaba.toml" <<EOF2
[package]
name = "s25extpkg"
version = "0.1.0"
entry = "main.prr"
output = "s25extpkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s25extpkg/main.prr" <<'EOF2'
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
  dhoro bodlano args: ExttoolArgs = exttool_parse();
  dhoro bodlano ext: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro es: songkhya = vektor_shuru(&bodlano ext);
  dhoro en: songkhya = exttool_args_external_args(&args, &bodlano ext);
  dhoro a: songkhya = chhapao("ext:");
  dhoro b: songkhya = songkhya_chhapao_line(en);
  ferot 0;
}
EOF2
if (cd "$TMP/s25extpkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step25 external parser pkg builds"
  check "derive step25 external parser ok" 0 "ext:2" - "$TMP/s25extpkg/s25extpkg" git 1 2
  check "derive step25 external parser rejects" 2 - "invalid value 'x' for '...'" "$TMP/s25extpkg/s25extpkg" git x
else fail=$((fail+1)); echo "FAIL derive step25 external parser pkg builds"; fi
cat > "$TMP/s25raw.toml" <<'EOF2'
name = "rawtool"
version = "1.0"
about = "Raw demo"
allow_hyphen_values = true
[[arg]]
id = "cmd"
raw = true
help = "Raw command"
[[arg]]
id = "nums"
long = "nums"
type = "i64"
number_of_values = 2
help = "Two numbers"
EOF2
mkdir -p "$TMP/s25rawpkg"
"$DERIVE_TOOL" "$TMP/s25raw.toml" -o "$TMP/s25rawpkg/generated.prr" >/dev/null 2>&1 || true
cat > "$TMP/s25rawpkg/pirbaba.toml" <<EOF2
[package]
name = "s25rawpkg"
version = "0.1.0"
entry = "main.prr"
output = "s25rawpkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s25rawpkg/main.prr" <<'EOF2'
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
  dhoro bodlano args: RawtoolArgs = rawtool_parse();
  dhoro bodlano cmd: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro cs: songkhya = vektor_shuru(&bodlano cmd);
  dhoro cn: songkhya = rawtool_args_cmd(&args, &bodlano cmd);
  dhoro a: songkhya = chhapao("cmd:");
  dhoro b: songkhya = songkhya_chhapao_line(cn);
  dhoro bodlano nums: vektor<songkhya> = vektor_notun::<songkhya>();
  dhoro ns: songkhya = vektor_shuru(&bodlano nums);
  dhoro nn: songkhya = rawtool_args_nums(&args, &bodlano nums);
  dhoro c: songkhya = chhapao("nums:");
  dhoro d: songkhya = songkhya_chhapao_line(nn);
  ferot 0;
}
EOF2
if (cd "$TMP/s25rawpkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step25 raw pkg builds"
  check "derive step25 raw+number_of_values" 0 "nums:2" - "$TMP/s25rawpkg/s25rawpkg" --nums 1 2 -- echo -n hi
else fail=$((fail+1)); echo "FAIL derive step25 raw pkg builds"; fi
printf 'name = "x"\nhelp_expected = "yes"\n' > "$TMP/s25bad.toml"
check "derive step25 help_expected type" 1 - "must be a boolean" "$DERIVE_TOOL" "$TMP/s25bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nvalue_names = "K"\n' > "$TMP/s25bad.toml"
check "derive step25 value_names list type" 1 - "must be a string list" "$DERIVE_TOOL" "$TMP/s25bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nnum_args = 2\ndefault_values_if = ["ghost:a,b"]\n' > "$TMP/s25bad.toml"
check "derive step25 dvif unknown cond" 1 - "unknown arg id 'ghost'" "$DERIVE_TOOL" "$TMP/s25bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nshort = "a"\nshort_alias = "xy"\n' > "$TMP/s25bad.toml"
check "derive step25 short_alias one char" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s25bad.toml"
printf 'name = "x"\nexternal_subcommand_value_parser = "nope"\n' > "$TMP/s25bad.toml"
check "derive step25 external parser name" 1 - "unknown external_subcommand_value_parser" "$DERIVE_TOOL" "$TMP/s25bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nvalue_parser = "possible_values"\n' > "$TMP/s25bad.toml"
check "derive step25 possible_values needs possible" 1 - "requires possible" "$DERIVE_TOOL" "$TMP/s25bad.toml"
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
  // Step 10: _present fields push this struct past the
  // 8-field flat cap into chunked form; use accessors.
  dhoro bodlano mode: nijlekha = nijlekha_notun();
  dhoro ms: songkhya = nijlekha_shuru(&bodlano mode);
  dhoro gm: bul = wide_args_mode(&args, &bodlano mode);
  dhoro a: songkhya = nijlekha_chhapao_line(&mode);
  dhoro b: songkhya = songkhya_chhapao_line(wide_args_verbose(&args));
  jodi wide_args_color(&args) { dhoro c: songkhya = chhapao_line("color-on"); } nahole { dhoro c: songkhya = chhapao_line("color-off"); }
  ferot 0;
}
EOF2
# generated module must sit beside main as generated.prr; check
# the toolchain resolves it, else inline it
if (cd "$TMP/widepkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive wide schema builds"
  check "derive wide runs" 0 "slow" - "$TMP/widepkg/widepkg" -vv --mode slow --no-color
  check "derive wide set_false absent is on" 0 "color-on" - "$TMP/widepkg/widepkg"
else
  # fallback: inline generated code into main
  # inline generated code into main (shell only, no Python)
  grep -v '^byabohar generated;$' "$TMP/widepkg/main.prr" > "$TMP/widepkg/main.inline"
  grep -v '^byabohar ' "$TMP/widepkg/generated.prr" >> "$TMP/widepkg/main.inline"
  mv "$TMP/widepkg/main.inline" "$TMP/widepkg/main.prr"
  if (cd "$TMP/widepkg" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
    pass=$((pass+1)); echo "ok derive wide schema builds (inlined)"
    check "derive wide runs" 0 "slow" - "$TMP/widepkg/widepkg" -vv --mode slow --no-color
    check "derive wide set_false absent is on" 0 "color-on" - "$TMP/widepkg/widepkg"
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
  # Step 10: long defaults to the kebab-case id, so the
  # positional file arg must say positional = true.
  printf '[[subcommand.arg]]\nid = "file"\nrequired = true\ntype = "string"\npositional = true\n'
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


# --- Step 10 B: derive validation + completeness ---
# Bad schemas must fail at codegen naming the key/line, exit
# nonzero, and write no generated file (no silent wrong code).
printf 'name = "x"\n[[arg]]\nid = "a"\nrequired = "yes"\n' > "$TMP/s10bad.toml"
rm -f "$TMP/s10bad.prr"
check "derive bool key string errors" 1 - "key 'required' must be a boolean" "$DERIVE_TOOL" "$TMP/s10bad.toml" -o "$TMP/s10bad.prr"
if [ ! -e "$TMP/s10bad.prr" ]; then
  pass=$((pass+1)); echo "ok derive bad schema writes no file"
else fail=$((fail+1)); echo "FAIL derive bad schema writes no file"; fi
printf 'name = "x"\ninfer_long_args = "yes"\n' > "$TMP/s10bad.toml"
check "derive root bool key string errors" 1 - "key 'infer_long_args' must be a boolean" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nnum_args = "two"\n' > "$TMP/s10bad.toml"
check "derive num_args string errors" 1 - "key 'num_args' must be an integer" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ndisplay_order = "first"\n' > "$TMP/s10bad.toml"
check "derive display_order string errors" 1 - "key 'display_order' must be an integer" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ndefault = 1\n' > "$TMP/s10bad.toml"
check "derive default int errors" 1 - "key 'default' must be a string" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\naliases = "a"\n' > "$TMP/s10bad.toml"
check "derive aliases string errors" 1 - "key 'aliases' must be a string list" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\naliases = []\n' > "$TMP/s10bad.toml"
check "derive empty list errors" 1 - "must not be an empty list" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\nname = "y"\n' > "$TMP/s10bad.toml"
check "derive duplicate key errors" 1 - "key 'name' is defined twice" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nlong = "b"\n' > "$TMP/s10bad.toml"
check "derive duplicate arg key errors" 1 - "key 'long' is defined twice" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nconflicts = "nope"\n' > "$TMP/s10bad.toml"
check "derive unknown conflicts id errors" 1 - "unknown arg id 'nope'" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nrequires_all = ["nope"]\n' > "$TMP/s10bad.toml"
check "derive unknown requires_all id errors" 1 - "unknown arg id 'nope'" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\n[[group]]\nid = "g"\nargs = ["nope"]\n' > "$TMP/s10bad.toml"
check "derive unknown group member errors" 1 - "unknown arg id 'nope'" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "root_only"\n[[subcommand]]\nname = "sub"\n[[subcommand.arg]]\nid = "a"\nconflicts = "root_only"\n' > "$TMP/s10bad.toml"
check "derive subcommand ref scope errors" 1 - "unknown arg id 'root_only'" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ndefault_value_if = "nope=1:dflt"\n' > "$TMP/s10bad.toml"
check "derive unknown default_value_if cond errors" 1 - "unknown arg id" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[subcommand]]\nname = "a"\n[[subcommand.subcommand]]\nname = "b"\n' > "$TMP/s10bad.toml"
check "derive nested section points at parent key" 1 - "parent" "$DERIVE_TOOL" "$TMP/s10bad.toml"
# Step 11: nested subcommands via parent = "<name>"
printf 'name = "x"\n[[subcommand]]\nname = "add"\nparent = "nope"\n' > "$TMP/s10bad.toml"
check "derive unknown parent errors" 1 - "unknown parent" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[subcommand]]\nname = "a"\nparent = "b"\n[[subcommand]]\nname = "b"\nparent = "a"\n' > "$TMP/s10bad.toml"
check "derive cyclic parent errors" 1 - "cyclic" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\nuse_shared = ["nope"]\n' > "$TMP/s10bad.toml"
check "derive unknown shared errors" 1 - "unknown shared group 'nope'" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[shared]]\nname = "common"\n[[shared.arg]]\nid = "v"\ntype = "bool"\n' > "$TMP/s10bad.toml"
check "derive unused shared errors" 1 - "never used" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\nuse_shared = ["common", "common"]\n[[shared]]\nname = "common"\n[[shared.arg]]\nid = "v"\ntype = "bool"\n' > "$TMP/s10bad.toml"
check "derive duplicate use_shared errors" 1 - "lists 'common' twice" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\naction = "bogus"\n' > "$TMP/s10bad.toml"
check "derive unknown action errors" 1 - "unknown action" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\ncolor = "bogus"\n' > "$TMP/s10bad.toml"
check "derive unknown color errors" 1 - "unknown color" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\ntype = "i64"\ndefault = "abc"\n' > "$TMP/s10bad.toml"
check "derive numeric default parse errors" 1 - "does not parse as type i64" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nrequired = true\ndefault = "d"\n' > "$TMP/s10bad.toml"
check "derive required+default errors" 1 - "contradiction" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "a"\nno_long = true\n' > "$TMP/s10bad.toml"
check "derive long+no_long errors" 1 - "both set" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nshort = "ab"\n' > "$TMP/s10bad.toml"
check "derive short length errors" 1 - "exactly one character" "$DERIVE_TOOL" "$TMP/s10bad.toml"
printf 'name = "x"\n[[arg]]\nid = "a"\nnum_args_min = 3\nnum_args_max = 1\n' > "$TMP/s10bad.toml"
check "derive num_args range errors" 1 - "num_args_min is greater" "$DERIVE_TOOL" "$TMP/s10bad.toml"
# auto-long colliding with an explicit long is a duplicate
printf 'name = "x"\n[[arg]]\nid = "my_arg"\n[[arg]]\nid = "other"\nlong = "my-arg"\n' > "$TMP/s10bad.toml"
check "derive auto-long duplicate errors" 1 - "duplicate long '--my-arg'" "$DERIVE_TOOL" "$TMP/s10bad.toml"

# Positive: auto-long, positional, no_long, multi-value
# (num_args / range / delimiter), _present for optional
# numeric/bool/count (incl. env + chunk-straddle), shared
# args at root + subcommand, subcommand key parity
# (author/color/term_width/before_help), comma possible value.
cat > "$TMP/s10.toml" <<'EOF2'
name = "s10"
use_shared = ["common"]
[[shared]]
name = "common"
[[shared.arg]]
id = "verbose"
type = "count"
short = "v"
[[shared.arg]]
id = "config"
type = "path_buf"
[[arg]]
id = "my_arg"
[[arg]]
id = "pair"
num_args = 2
[[arg]]
id = "pick"
possible = ["a,b", "c"]
[[arg]]
id = "rest"
num_args_min = 1
num_args_max = 3
[[arg]]
id = "items"
value_delimiter = ","
[[arg]]
id = "level"
type = "i64"
env = "S10_LEVEL"
[[arg]]
id = "flag"
type = "bool"
[[arg]]
id = "xray"
type = "bool"
short = "x"
no_long = true
[[subcommand]]
name = "add"
author = "me"
color = "never"
term_width = 100
before_help = "before add"
use_shared = ["common"]
[[subcommand.arg]]
id = "file"
positional = true
required = true
[[subcommand.arg]]
id = "depth"
type = "i64"
EOF2
mkdir -p "$TMP/s10pkg"
if "$DERIVE_TOOL" "$TMP/s10.toml" -o "$TMP/s10pkg/generated.prr" >/dev/null 2>&1 \
   && grep -q 'long("my-arg")' "$TMP/s10pkg/generated.prr" \
   && grep -q 'num_args_range(1, 3)' "$TMP/s10pkg/generated.prr" \
   && grep -q 'possible_value("a,b")' "$TMP/s10pkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive step10 schema generates"
else fail=$((fail+1)); echo "FAIL derive step10 schema generates"; fi
cat > "$TMP/s10pkg/pirbaba.toml" <<EOF2
[package]
name = "s10pkg"
version = "0.1.0"
entry = "main.prr"
output = "s10pkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s10pkg/main.prr" <<'EOF2'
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
kaj print_vec(label: &lekha, v: &vektor<nijlekha>) -> songkhya {
  dhoro a: songkhya = chhapao(label);
  dhoro bodlano i: songkhya = 0;
  jotokkhon i < vektor_doirgho(v) {
    dhoro bodlano s: nijlekha = nijlekha_notun();
    dhoro ss: songkhya = nijlekha_shuru(&bodlano s);
    jodi clap_vec_str_copy(v, i, &bodlano s) {
      dhoro b: songkhya = chhapao(" ");
      dhoro c: songkhya = nijlekha_chhapao(&s);
    }
    dhoro r: songkhya = nijlekha_shuru(&bodlano s);
    i = i + 1;
  }
  dhoro d: songkhya = chhapao_line("");
  ferot 0;
}
kaj mul() -> songkhya {
  dhoro bodlano args: S10Args = s10_parse();
  dhoro bodlano pair: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro ps: songkhya = vektor_shuru(&bodlano pair);
  dhoro pn: songkhya = s10_args_pair(&args, &bodlano pair);
  dhoro p1: songkhya = print_vec("pair:", &pair);
  dhoro bodlano rest: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro rs: songkhya = vektor_shuru(&bodlano rest);
  dhoro rn: songkhya = s10_args_rest(&args, &bodlano rest);
  dhoro p2: songkhya = print_vec("rest:", &rest);
  dhoro bodlano items: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro is0: songkhya = vektor_shuru(&bodlano items);
  dhoro in0: songkhya = s10_args_items(&args, &bodlano items);
  dhoro p3: songkhya = print_vec("items:", &items);
  dhoro bodlano my: nijlekha = nijlekha_notun();
  dhoro ms: songkhya = nijlekha_shuru(&bodlano my);
  jodi s10_args_my_arg(&args, &bodlano my) {
    dhoro a: songkhya = chhapao("my-arg: ");
    dhoro b: songkhya = nijlekha_chhapao_line(&my);
  }
  dhoro bodlano pick: nijlekha = nijlekha_notun();
  dhoro pks: songkhya = nijlekha_shuru(&bodlano pick);
  jodi s10_args_pick(&args, &bodlano pick) {
    dhoro a: songkhya = chhapao("pick: ");
    dhoro b: songkhya = nijlekha_chhapao_line(&pick);
  }
  jodi s10_args_level_present(&args) {
    dhoro a: songkhya = chhapao("level-present: ");
    dhoro b: songkhya = songkhya_chhapao_line(s10_args_level(&args));
  } nahole {
    dhoro a: songkhya = chhapao_line("level-absent");
  }
  jodi s10_args_flag_present(&args) {
    dhoro a: songkhya = chhapao_line("flag-present");
  } nahole {
    dhoro a: songkhya = chhapao_line("flag-absent");
  }
  jodi s10_args_xray(&args) {
    dhoro a: songkhya = chhapao_line("xray-on");
  }
  jodi s10_args_verbose_present(&args) {
    dhoro a: songkhya = chhapao("verbose: ");
    dhoro b: songkhya = songkhya_chhapao_line(s10_args_verbose(&args));
  }
  jodi s10_args_add_present(&args) {
    dhoro bodlano file: nijlekha = nijlekha_notun();
    dhoro fs: songkhya = nijlekha_shuru(&bodlano file);
    dhoro gf: bul = s10_args_add_file(&args, &bodlano file);
    dhoro a: songkhya = chhapao("add-file: ");
    dhoro b: songkhya = nijlekha_chhapao_line(&file);
    jodi s10_args_add_verbose_present(&args) {
      dhoro c: songkhya = chhapao("add-verbose: ");
      dhoro d: songkhya = songkhya_chhapao_line(s10_args_add_verbose(&args));
    }
    jodi s10_args_add_depth_present(&args) {
      dhoro c: songkhya = chhapao("add-depth: ");
      dhoro d: songkhya = songkhya_chhapao_line(s10_args_add_depth(&args));
    } nahole {
      dhoro c: songkhya = chhapao_line("add-depth-absent");
    }
  }
  ferot 0;
}
EOF2
if (cd "$TMP/s10pkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step10 pkg builds"
  check "derive step10 multi+auto-long+present" 0 "pair: a b" - "$TMP/s10pkg/s10pkg" -vv --my-arg hello --pair a b --pick "a,b" --rest r1 r2 --items x,y,z --level 0 --flag -x
  check "derive step10 range values" 0 "rest: r1 r2" - "$TMP/s10pkg/s10pkg" --rest r1 r2
  check "derive step10 delimiter values" 0 "items: x y z" - "$TMP/s10pkg/s10pkg" --items x,y,z
  check "derive step10 auto-long value" 0 "my-arg: hello" - "$TMP/s10pkg/s10pkg" --my-arg hello
  check "derive step10 comma possible" 0 "pick: a,b" - "$TMP/s10pkg/s10pkg" --pick "a,b"
  check "derive step10 level present zero" 0 "level-present: 0" - "$TMP/s10pkg/s10pkg" --level 0
  check "derive step10 level absent" 0 "level-absent" - "$TMP/s10pkg/s10pkg"
  check "derive step10 level env present" 0 "level-present: 0" - env S10_LEVEL=0 "$TMP/s10pkg/s10pkg"
  check "derive step10 flag present" 0 "flag-present" - "$TMP/s10pkg/s10pkg" --flag
  check "derive step10 flag absent" 0 "flag-absent" - "$TMP/s10pkg/s10pkg"
  check "derive step10 no_long short only" 0 "xray-on" - "$TMP/s10pkg/s10pkg" -x
  check "derive step10 no_long rejects long" 2 - "unexpected argument '--xray'" "$TMP/s10pkg/s10pkg" --xray
  check "derive step10 shared root verbose" 0 "verbose: 2" - "$TMP/s10pkg/s10pkg" -vv
  check "derive step10 shared subcommand" 0 "add-verbose: 1" - "$TMP/s10pkg/s10pkg" add -v data.txt --depth 0
  check "derive step10 subcommand positional" 0 "add-file: data.txt" - "$TMP/s10pkg/s10pkg" add data.txt
  check "derive step10 subcommand depth absent" 0 "add-depth-absent" - "$TMP/s10pkg/s10pkg" add data.txt
else fail=$((fail+1)); echo "FAIL derive step10 pkg builds"; fi


# --- Step 14 remainder: external_subcommand / multicall /
# vec schema keys ---
printf 'name = "x"\nexternal_subcommand = "yes"\n' > "$TMP/s14bad.toml"
check "derive external_subcommand string errors" 1 - "key 'external_subcommand' must be a boolean" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nmulticall = "yes"\n[[subcommand]]\nname = "ls"\n' > "$TMP/s14bad.toml"
check "derive multicall string errors" 1 - "key 'multicall' must be a boolean" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\n[[arg]]\nid = "f"\nvec = "yes"\n' > "$TMP/s14bad.toml"
check "derive vec string errors" 1 - "key 'vec' must be a boolean" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\n[[arg]]\nid = "f"\nvec = true\naction = "set"\n' > "$TMP/s14bad.toml"
rm -f "$TMP/s14bad.prr"
check "derive vec+action set errors" 1 - "key 'vec'" "$DERIVE_TOOL" "$TMP/s14bad.toml" -o "$TMP/s14bad.prr"
if [ ! -e "$TMP/s14bad.prr" ]; then
  pass=$((pass+1)); echo "ok derive vec bad schema writes no file"
else fail=$((fail+1)); echo "FAIL derive vec bad schema writes no file"; fi
printf 'name = "x"\n[[arg]]\nid = "f"\nvec = true\ntype = "bool"\n' > "$TMP/s14bad.toml"
check "derive vec+bool errors" 1 - "key 'vec'" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nmulticall = true\n[[arg]]\nid = "v"\ntype = "bool"\n[[subcommand]]\nname = "ls"\n' > "$TMP/s14bad.toml"
check "derive multicall+args errors" 1 - "key 'multicall'" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nmulticall = true\n' > "$TMP/s14bad.toml"
check "derive multicall no subcommand errors" 1 - "key 'multicall'" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nmulticall = true\nsubcommand_required = false\n[[subcommand]]\nname = "ls"\n' > "$TMP/s14bad.toml"
check "derive multicall+subcommand_required false errors" 1 - "key 'multicall'" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nexternal_subcommand = true\n[[arg]]\nid = "external_args"\n' > "$TMP/s14bad.toml"
check "derive external_args collision errors" 1 - "key 'external_subcommand'" "$DERIVE_TOOL" "$TMP/s14bad.toml"
printf 'name = "x"\nexternal_subcommand = true\n[[arg]]\nid = "a"\nconflicts = "external_args"\n' > "$TMP/s14bad.toml"
check "derive external_args relation target errors" 1 - "unknown arg id 'external_args'" "$DERIVE_TOOL" "$TMP/s14bad.toml"

cat > "$TMP/s14.toml" <<'EOF2'
name = "git"
external_subcommand = true
[[arg]]
id = "tag"
long = "tag"
vec = true
[[subcommand]]
name = "add"
[[subcommand.arg]]
id = "files"
vec = true
EOF2
mkdir -p "$TMP/s14pkg"
if "$DERIVE_TOOL" "$TMP/s14.toml" -o "$TMP/s14pkg/generated.prr" >/dev/null 2>&1 \
   && grep -q 'allow_external_subcommands(sotto)' "$TMP/s14pkg/generated.prr" \
   && grep -q 'external_args: vektor<nijlekha>' "$TMP/s14pkg/generated.prr" \
   && grep -q 'num_args_min(1)' "$TMP/s14pkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive step14 external+vec schema generates"
else fail=$((fail+1)); echo "FAIL derive step14 external+vec schema generates"; fi
cat > "$TMP/s14pkg/pirbaba.toml" <<EOF2
[package]
name = "s14pkg"
version = "0.1.0"
entry = "main.prr"
output = "s14pkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s14pkg/main.prr" <<'EOF2'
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
kaj print_vec(label: &lekha, v: &vektor<nijlekha>) -> songkhya {
  dhoro a: songkhya = chhapao(label);
  dhoro bodlano i: songkhya = 0;
  jotokkhon i < vektor_doirgho(v) {
    dhoro bodlano s: nijlekha = nijlekha_notun();
    dhoro ss: songkhya = nijlekha_shuru(&bodlano s);
    jodi clap_vec_str_copy(v, i, &bodlano s) {
      dhoro b: songkhya = chhapao(" ");
      dhoro c: songkhya = nijlekha_chhapao(&s);
    }
    dhoro r: songkhya = nijlekha_shuru(&bodlano s);
    i = i + 1;
  }
  dhoro d: songkhya = chhapao_line("");
  ferot 0;
}
kaj mul() -> songkhya {
  dhoro bodlano args: GitArgs = git_parse();
  dhoro bodlano sub: nijlekha = nijlekha_notun();
  dhoro ss: songkhya = nijlekha_shuru(&bodlano sub);
  dhoro got: bul = git_args_subcommand(&args, &bodlano sub);
  dhoro a: songkhya = chhapao("sub:");
  dhoro b: songkhya = nijlekha_chhapao_line(&sub);
  dhoro bodlano ext: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro es: songkhya = vektor_shuru(&bodlano ext);
  dhoro n: songkhya = git_args_external_args(&args, &bodlano ext);
  dhoro p1: songkhya = print_vec("ext:", &ext);
  dhoro bodlano tag: vektor<nijlekha> = vektor_notun::<nijlekha>();
  dhoro ts: songkhya = vektor_shuru(&bodlano tag);
  dhoro n2: songkhya = git_args_tag(&args, &bodlano tag);
  dhoro p2: songkhya = print_vec("tag:", &tag);
  jodi git_args_add_present(&args) {
    dhoro bodlano files: vektor<nijlekha> = vektor_notun::<nijlekha>();
    dhoro fs: songkhya = vektor_shuru(&bodlano files);
    dhoro n3: songkhya = git_args_add_files(&args, &bodlano files);
    dhoro p3: songkhya = print_vec("files:", &files);
  }
  ferot 0;
}
EOF2
if (cd "$TMP/s14pkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step14 pkg builds"
  check "derive external capture" 0 "ext: --deep -x y" - "$TMP/s14pkg/s14pkg" frobnicate --deep -x y
  check "derive external name" 0 "sub:frobnicate" - "$TMP/s14pkg/s14pkg" frobnicate --deep
  check "derive vec positional subcommand" 0 "files: a b" - "$TMP/s14pkg/s14pkg" add a b
  check "derive vec option repeat" 0 "tag: x y" - "$TMP/s14pkg/s14pkg" --tag x --tag y add f
  check "derive external empty on real sub" 0 "ext:" - "$TMP/s14pkg/s14pkg" add f
else fail=$((fail+1)); echo "FAIL derive step14 pkg builds"; fi

cat > "$TMP/s14multi.toml" <<'EOF2'
name = "busybox"
multicall = true
[[subcommand]]
name = "ls"
[[subcommand.arg]]
id = "path"
positional = true
[[subcommand]]
name = "echo"
[[subcommand.arg]]
id = "args"
vec = true
EOF2
mkdir -p "$TMP/s14mpkg"
if "$DERIVE_TOOL" "$TMP/s14multi.toml" -o "$TMP/s14mpkg/generated.prr" >/dev/null 2>&1 \
   && grep -q 'multicall(sotto)' "$TMP/s14mpkg/generated.prr"; then
  pass=$((pass+1)); echo "ok derive step14 multicall schema generates"
else fail=$((fail+1)); echo "FAIL derive step14 multicall schema generates"; fi
cat > "$TMP/s14mpkg/pirbaba.toml" <<EOF2
[package]
name = "s14mpkg"
version = "0.1.0"
entry = "main.prr"
output = "s14mpkg"
[dependencies]
clap = { path = "$PWD" }
EOF2
cat > "$TMP/s14mpkg/main.prr" <<'EOF2'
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
  dhoro bodlano args: BusyboxArgs = busybox_parse();
  dhoro bodlano sub: nijlekha = nijlekha_notun();
  dhoro ss: songkhya = nijlekha_shuru(&bodlano sub);
  dhoro got: bul = busybox_args_subcommand(&args, &bodlano sub);
  dhoro a: songkhya = chhapao("sub:");
  dhoro b: songkhya = nijlekha_chhapao_line(&sub);
  jodi busybox_args_ls_present(&args) {
    dhoro bodlano p: nijlekha = nijlekha_notun();
    dhoro ps: songkhya = nijlekha_shuru(&bodlano p);
    jodi busybox_args_ls_path(&args, &bodlano p) {
      dhoro c: songkhya = chhapao("path:");
      dhoro d: songkhya = nijlekha_chhapao_line(&p);
    }
  }
  ferot 0;
}
EOF2
if (cd "$TMP/s14mpkg" && "$PIRBABA" fetch >/dev/null 2>&1 && "$PIRBABA" build >/dev/null 2>&1); then
  pass=$((pass+1)); echo "ok derive step14 multicall pkg builds"
  cp "$TMP/s14mpkg/s14mpkg" "$TMP/ls"
  check "derive multicall argv0 dispatch" 0 "path:/tmp" - "$TMP/ls" /tmp
  check "derive multicall unknown applet" 2 - "unrecognized subcommand" "$TMP/s14mpkg/s14mpkg" ls /tmp
else fail=$((fail+1)); echo "FAIL derive step14 multicall pkg builds"; fi

echo "pass=$pass fail=$fail"
[ "$fail" = 0 ]

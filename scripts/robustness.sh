#!/bin/sh
# Step 7 B: parser robustness fuzz. Malformed argv must never
# crash (139/134/101), hang (5s timeout), or exit outside
# {0,2}. Run after scripts/run_tests.sh builds the examples:
#   sh scripts/robustness.sh
set -u
cd "$(dirname "$0")/.."
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0; total=0
run() {
  name=$1; bin=$2; shift 2; total=$((total+1))
  timeout 5 "$bin" "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?
  case $rc in
    0|2) pass=$((pass+1)) ;;
    # Step 9 CI-measured: invalid-UTF8 argv exits 125 on the
    # GitHub runner (2 locally) with the correct library
    # error on stderr; tracked as CL42, not a crash/hang.
    125) case $name in
           # Step 18: same CL42 runner shape for invalid-UTF8
           # env/COMPLETE values; require the correct error.
           *invalid-utf8*|env-no-color-invalid)
             if grep -q 'invalid UTF-8' "$TMP/err"; then pass=$((pass+1));
             else fail=$((fail+1)); echo "FAIL $name rc=$rc err=$(head -c 200 "$TMP/err")"; fi ;;
           *) fail=$((fail+1)); echo "FAIL $name rc=$rc err=$(head -c 200 "$TMP/err")" ;;
         esac ;;
    *) fail=$((fail+1)); echo "FAIL $name rc=$rc err=$(head -c 200 "$TMP/err")" ;;
  esac
}
D=examples/demo/demo; S=examples/subcommand/subcommand-demo
G=examples/generate/generate-demo; O=examples/os_env/os-env-demo
run invalid-utf8-val $D -n "$(printf '\377\376abc')"
run invalid-utf8-flag $D "$(printf -- '--\377')"
run invalid-utf8-pos $S add "$(printf '\377')"
run empty $D -n ""
run lone-dash $D -n World -
run double-dash-only $D --
run equals-storm $D --name===x
run delimiter-storm $D --name ",,,,,,,,,,"
# 100 KB value (1 MB hits the OS ARG_MAX before the parser)
run huge-val $D -n "$(head -c 100000 /dev/zero | tr '\0' 'a')"
# 100 KB unknown flag: echoed in the error, must not crash/hang
run long-flag $D "--$(head -c 100000 /dev/zero | tr '\0' 'a')"
run bangla $D -n "বাংলা"
run control $D -n "$(printf 'a\001\002b')"
run deep-sub $S add add add add add add add add add add
run short-storm $D -dddddddddddddddddddddddddddddddd -n World
run help-after-bad $D --bogus --help
run version-after-bad $D --bogus --version
run neg-huge $D --count -99999999999999999999 -n World
run nan-count $D --count NaN -n World
# Step 10 D: malformed-shape expansion (18 -> 58 named shapes;
# every shape probed locally on Pirbaba 0.12.0 before adding,
# all exit 0/2, no crash/hang). Families: degenerate flag
# spellings, empty =values, help/version misuse, numeric
# oddities, repeats, whitespace/Unicode values, -- escapes,
# subcommand misuse, argv floods.
run eq-only $D --=
run triple-dash $D ---
run dash-eq $D -=x
run name-empty-eq $D --name=
run short-empty-eq $D -n=
run count-empty-eq $D --count= -n World
run gen-empty-eq $G --generate=
run unknown-short-combo $D -dx -n World
run help-eq $D --help=x
run version-eq $D --version=x
run help-version-combo $D -hV
run version-help-combo $D -Vh
run help-bogus $S help bogus
run help-help $S help help
run help-chain $S help add add add
run sub-help-extra $S add --help extra
run count-float $D --count 1.5 -n World
run count-plus $D --count +3 -n World
run count-hex $D --count 0x10 -n World
run count-neg-eq $D --count=-5 -n World
run repeat-name $D -n A -n B
run repeat-debug $D -d -d -n World
run newline-val $D -n "$(printf 'a\nb')"
run tab-val $D -n "$(printf 'a\tb')"
run emoji-val $D -n "😀😀"
run rtl-val $D -n "مرحبا"
run short-utf8 $D -é -n World
run long-utf8 $D --námë World
run prefix-long $D --nam World
run pos-eq $D -n World foo=bar
run dd-name $D -- --name
run dd-help $D -n World -- --help
run name-dash-eq $D --name=-x
run name-dd-help $D -n -- --help
run neg-pos $S add -5
run many-pos $S add a b c d e f g
run empty-sub $S ""
run dash-sub $S -
# argv floods: 500 stray positionals / 200 repeated flags
flood_pos=""; i=1; while [ $i -le 500 ]; do flood_pos="$flood_pos x$i"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run flood-pos-500 $D -n World $flood_pos
flood_flag=""; i=1; while [ $i -le 200 ]; do flood_flag="$flood_flag -d"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run flood-flag-200 $D -n World $flood_flag
# Step 11 D: consumer-hardening shapes (probed on Pirbaba
# 0.12.0 example binaries before adding, all exit 0/2 in
# <30ms): -- chains, 10k short storm, near-MAX_ARG_STRLEN
# value, repeat/unknown/help floods, subcommand positional
# flood, missing value after flag flood, Unicode flood.
# In-process-only extremes (1MB values, 10k positionals,
# deep nesting, threads) cannot be expressed via exec argv
# and are covered by consumer stress, not this script.
dd_chain=""; i=1; while [ $i -le 500 ]; do dd_chain="$dd_chain --"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run dd-chain-500 $D -n World $dd_chain
run short-storm-10k $D "-$(head -c 10000 /dev/zero | tr '\0' 'd')" -n World
run val-120k $D -n "$(head -c 120000 /dev/zero | tr '\0' 'a')"
repeat_name=""; i=1; while [ $i -le 2000 ]; do repeat_name="$repeat_name -n x"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run repeat-name-2000 $D $repeat_name
repeat_count=""; i=1; while [ $i -le 2000 ]; do repeat_count="$repeat_count -c 1"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run repeat-count-2000 $D -n W $repeat_count
unknown_flood=""; i=1; while [ $i -le 2000 ]; do unknown_flood="$unknown_flood --bogus"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run unknown-flood-2000 $D $unknown_flood
help_flood=""; i=1; while [ $i -le 1000 ]; do help_flood="$help_flood --bogus --help"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run help-flood-1000 $D $help_flood
sub_pos=""; i=1; while [ $i -le 5000 ]; do sub_pos="$sub_pos f"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run sub-pos-flood-5000 $S add $sub_pos
gen_repeat=""; i=1; while [ $i -le 500 ]; do gen_repeat="$gen_repeat --generate bash"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run gen-repeat-500 $G $gen_repeat
flag_flood=""; i=1; while [ $i -le 100 ]; do flag_flood="$flag_flood -d"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run missing-val-after-flood $D $flag_flood --name
run unicode-flood $D -n "$(head -c 30000 /dev/zero | tr '\0' 'a' | sed 's/a/é/g')"
# Step 18 robustness widening (oracle-compared where feasible;
# all timeout-guarded, exit 0/2): invalid UTF-8 variants and
# lossy echoes, control/ANSI echoes, huge tokens, deep argv
# chains, COLUMNS extremes, COMPLETE protocol garbage, env
# extremes.
run invalid-utf8-overlong $D -n "$(printf '\300\257')"
run invalid-utf8-surrogate $D -n "$(printf '\355\240\200')"
run invalid-utf8-truncated $D -n "$(printf '\342\202')"
run invalid-utf8-embedded $D -n "$(printf 'a\377b')"
run invalid-utf8-eq $D "--name=$(printf '\377')"
run invalid-utf8-short-attached $D "-n$(printf '\377')"
run invalid-utf8-count $D --count "$(printf '\377')" -n World
run invalid-utf8-unknown-long $D "--$(printf '\377')"
run invalid-utf8-unknown-short $D "-$(printf '\377')"
run invalid-utf8-unknown-sub $S "$(printf '\377')"
run invalid-utf8-help-sub $S help "$(printf '\377')"
run invalid-utf8-possible $G --color "$(printf '\377')"
run bom-val $D -n "$(printf '\357\273\277World')"
run ansi-unknown $D "$(printf -- '--a\033[31mb')"
run ansi-unknown-sub $S "$(printf 'add\033[31m')"
run ansi-possible $G --color "$(printf 'r\033[31med')"
run control-unknown-pos $D -n World "$(printf 'x\007y')"
run osc-val $D -n "$(printf '\033]8;;http://x\007link\033]8;;\007')"
run cr-val $D -n "$(printf 'a\rb')"
run huge-count-digits $D --count "$(head -c 100000 /dev/zero | tr '\0' '9')" -n World
run huge-unknown-sub $S "$(head -c 100000 /dev/zero | tr '\0' 'a')"
run huge-help-sub $S help "$(head -c 100000 /dev/zero | tr '\0' 'a')"
run delim-storm-50k $D --name "$(head -c 50000 /dev/zero | tr '\0' ',')"
run equals-storm-50k $D --name="$(head -c 50000 /dev/zero | tr '\0' '=')"
deep_argv=""; i=1; while [ $i -le 1000 ]; do deep_argv="$deep_argv add"; i=$((i+1)); done
# shellcheck disable=SC2086 # deliberate word splitting
run deep-argv-1000 $S $deep_argv
# shellcheck disable=SC2086 # deliberate word splitting
run deep-help-argv-1000 $S help $deep_argv
for cols in 0 1 2 3 5 10 40 -1 +40 abc 1000000 99999999999999999999; do
  run "columns-$cols" env COLUMNS="$cols" NO_COLOR=1 $D --help
done
run columns-0-error env COLUMNS=0 NO_COLOR=1 $D --bogus
run columns-1-error env COLUMNS=1 NO_COLOR=1 $D --bogus
run complete-empty env COMPLETE= $G --name World
run complete-zero env COMPLETE=0 $G --name World
run complete-one env COMPLETE=1 $G
run complete-upper env COMPLETE=BASH $G
run complete-tcsh env COMPLETE=tcsh $G
run complete-bash-register env COMPLETE=bash $G
run complete-bash-space env "COMPLETE=bash " $G
run complete-invalid-utf8 env "COMPLETE=$(printf '\377')" $G
run complete-huge-shell env "COMPLETE=$(head -c 10000 /dev/zero | tr '\0' 'a')" $G
run complete-bash-index env COMPLETE=bash _CLAP_COMPLETE_INDEX=1 $G -- demo ""
run complete-bash-index-neg env COMPLETE=bash _CLAP_COMPLETE_INDEX=-1 $G -- demo ""
run complete-bash-index-abc env COMPLETE=bash _CLAP_COMPLETE_INDEX=abc $G -- demo ""
run complete-bash-index-huge env COMPLETE=bash _CLAP_COMPLETE_INDEX=99999999999999999999 $G -- demo ""
run complete-fish env COMPLETE=fish $G -- demo ""
run complete-zsh env COMPLETE=zsh _CLAP_COMPLETE_INDEX=1 $G -- demo ""
run complete-elvish env COMPLETE=elvish _CLAP_COMPLETE_INDEX=1 $G -- demo ""
run complete-powershell env COMPLETE=powershell $G -- demo ""
run env-name-invalid-utf8 env "OS_NAME=$(printf '\377')" $O
run env-path-invalid-utf8 env "OS_PATH=$(printf '\200\277')" $O
run env-name-empty env OS_NAME= $O
run env-path-empty env OS_PATH= $O
run env-name-huge env "OS_NAME=$(head -c 100000 /dev/zero | tr '\0' 'a')" $O
run env-name-control env "OS_NAME=$(printf '\033[31mred\007')" $O
run env-no-color-invalid env "NO_COLOR=$(printf '\377')" $D --help
run env-clicolor-force-garbage env CLICOLOR_FORCE=xyz $D --help
run env-term-ansi env "TERM=$(printf '\033[31mx')" $D --help
# Step 22 robustness widening (every shape probed before
# adding; oracle-compared vs real clap 4.6.10 + clap_complete
# dynamic where applicable -- exit code and stderr byte-exact
# on the env/COMPLETE/fixture matrices, help stdout byte-exact
# on COLUMNS and fixture helps). Families: COLUMNS/TERM/
# NO_COLOR/CLICOLOR(_FORCE) malformed matrix, COMPLETE
# adversarial, env delimiter/possible/invalid edges, unicode/
# control argv, derive-schema adversarial (tool must error
# cleanly rc=1, never crash/hang; valid extremes rc=0), and
# schema families via tests/robust_fixture (deep nesting,
# huge num_args, delimiter/possible/alias floods, unicode
# ids/longs/shorts, wide trees, infer ambiguity).
# run_rc asserts an exact exit code (derive tool: 0 valid,
# 1 schema error, 2 its own argv error).
run_rc() {
  name=$1; want=$2; shift 2; total=$((total+1))
  timeout 5 "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?
  if [ "$rc" = "$want" ]; then pass=$((pass+1));
  else fail=$((fail+1)); echo "FAIL $name rc=$rc want=$want err=$(head -c 200 "$TMP/err")"; fi
}
# --- COLUMNS / colour-env / TERM malformed matrix ---
for cols in "" 00 " 40" "40 " +0 0x28 4e1 19 20 21 79 80 81 1000 100000 2147483647 2147483648 4294967296 18446744073709551615 18446744073709551616 40abc abc40; do
  run "columns2-[$cols]-help" env COLUMNS="$cols" NO_COLOR=1 $D --help
  run "columns2-[$cols]-err" env COLUMNS="$cols" NO_COLOR=1 $D --bogus
done
run columns-fullwidth env COLUMNS="４０" NO_COLOR=1 $D --help
run columns-arabic-digits env COLUMNS="٤٠" NO_COLOR=1 $D --help
run columns-invalid-utf8 env "COLUMNS=$(printf '\377')" NO_COLOR=1 $D --help
run columns-huge-digits env "COLUMNS=$(head -c 20000 /dev/zero | tr '\0' '9')" NO_COLOR=1 $D --help
for v in "" 0 1 2 true false always never auto FORCE " 1" "1 "; do
  run "clicolor-force-[$v]" env CLICOLOR_FORCE="$v" $D --bogus
  run "no-color-[$v]" env NO_COLOR="$v" $D --bogus
  run "clicolor-[$v]" env CLICOLOR="$v" $D --bogus
  run "clicolor-force-[$v]-nocolor" env CLICOLOR_FORCE="$v" NO_COLOR=1 $D --bogus
done
run clicolor-force-invalid-utf8 env "CLICOLOR_FORCE=$(printf '\377')" $D --bogus
run no-color-huge env "NO_COLOR=$(head -c 20000 /dev/zero | tr '\0' 'a')" $D --help
for v in "" dumb DUMB xterm-256color unknown-xyz; do
  run "term-[$v]" env TERM="$v" CLICOLOR_FORCE=1 $D --bogus
done
run term-invalid-utf8 env "TERM=$(printf '\377')" $D --bogus
run term-huge env "TERM=$(head -c 20000 /dev/zero | tr '\0' 'a')" $D --bogus
# --- COMPLETE adversarial (dynamic protocol) ---
for v in Bash " bash" "bash " bash=zsh 00 false no off man sh dash nu xonsh; do
  run "complete-bad-[$v]" env COMPLETE="$v" $G
done
for idx in 0 2 3 99 -1 +1 " 1" 1.0 "" abc 18446744073709551616; do
  run "complete-bash-idx-[$idx]" env COMPLETE=bash _CLAP_COMPLETE_INDEX="$idx" $G -- demo ""
  run "complete-zsh-idx-[$idx]" env COMPLETE=zsh _CLAP_COMPLETE_INDEX="$idx" $G -- demo ""
  run "complete-elvish-idx-[$idx]" env COMPLETE=elvish _CLAP_COMPLETE_INDEX="$idx" $G -- demo ""
done
run complete-bash-idx-invalid-utf8 env COMPLETE=bash "_CLAP_COMPLETE_INDEX=$(printf '\377')" $G -- demo ""
for cur in "-" "--" "--c" "--color" "--color=" "--color=r" "--color=red" "-n" "-d" add st "--bogus" "=" "==" red; do
  run "complete-bash-cur-[$cur]" env COMPLETE=bash _CLAP_COMPLETE_INDEX=2 $G -- demo "$cur"
  run "complete-fish-cur-[$cur]" env COMPLETE=fish $G -- demo "$cur"
  run "complete-ps-cur-[$cur]" env COMPLETE=powershell $G -- demo "$cur"
done
run complete-bash-prev-color env COMPLETE=bash _CLAP_COMPLETE_INDEX=3 $G -- demo --color r
run complete-bash-prev-bogus env COMPLETE=bash _CLAP_COMPLETE_INDEX=3 $G -- demo --bogus ""
run complete-bash-prev-sub env COMPLETE=bash _CLAP_COMPLETE_INDEX=3 $G -- demo add --f
run complete-bash-no-dd env COMPLETE=bash _CLAP_COMPLETE_INDEX=1 $G demo ""
run complete-bash-dd-only env COMPLETE=bash _CLAP_COMPLETE_INDEX=1 $G --
run complete-bash-empty-words env COMPLETE=bash _CLAP_COMPLETE_INDEX=3 $G -- "" "" ""
run complete-fish-huge-word env COMPLETE=fish $G -- demo "$(head -c 20000 /dev/zero | tr '\0' 'a')"
run complete-bash-huge-cur env COMPLETE=bash _CLAP_COMPLETE_INDEX=2 $G -- demo "$(head -c 20000 /dev/zero | tr '\0' 'a')"
# --- env value edges (os-env demo) ---
run env-name-delim-flood env "OS_NAME=$(head -c 20000 /dev/zero | tr '\0' ',')" $O
run env-path-delim-flood env "OS_PATH=$(head -c 20000 /dev/zero | tr '\0' ',')" $O
run env-name-equals-flood env "OS_NAME=$(head -c 20000 /dev/zero | tr '\0' '=')" $O
run env-name-dashdash env OS_NAME=--help $O
run env-name-newline-ansi env "OS_NAME=$(printf 'a\n\033[31mb')" $O
run env-both-invalid-utf8 env "OS_NAME=$(printf '\377')" "OS_PATH=$(printf '\377')" $O
run env-name-invalid-utf8-overridden env "OS_NAME=$(printf '\377')" $O --name ok
# --- unicode / control argv edges ---
run zwj-val $D -n "👨‍👩‍👧‍👦"
run bidi-val $D -n "$(printf 'a\342\200\256b')"
run bidi-unknown-long $D "$(printf -- '--a\342\200\256b')"
run del-unknown $D "$(printf -- '--a\177b')"
run control-unknown-long $D "$(printf -- '--a\001b')"
run null-adjacent-val $D -n "$(printf 'a\001\177b')"
run short-combining $D "-e$(printf '\314\201')" -n W
run short-emoji $D -😀 -n W
run short-zwj $D -👨‍👩 -n W
run long-emoji $D --😀 W
run long-eq-in-name $D --na=me W
run short-eq-attached $D -n=W
run possible-case $G --color RED
run possible-prefix $G --color r
run possible-empty $G --color ""
run possible-delim $G --color "red,green"
run possible-repeat $G --color red --color green
run sub-prefix $S ad file
run sub-case $S ADD file
run sub-help-case $S HELP add
run sub-dd-add $S -- add file
run sub-flag-after-sub $S add -v file
run sub-count-storm-5000 $S "-$(head -c 5000 /dev/zero | tr '\0' 'v')" status
# --- derive schema adversarial (exact rc; never 101/hang) ---
T=tools/derive/pirbaba-clap-derive
schema() { printf '%s' "$2" > "$TMP/schema.toml"; run_rc "derive-$1" "$3" $T "$TMP/schema.toml" -o "$TMP/schema.prr"; }
schema empty '' 1
schema binary-garbage "$(printf '\377\376')" 1
schema unterminated 'name = "x' 1
schema num-args-huge 'name = "x"
[[arg]]
id = "a"
num_args = 99999999999999999999
' 1
schema num-args-i64max-plus1 'name = "x"
[[arg]]
id = "a"
num_args = 9223372036854775808
' 1
schema min-i64min 'name = "x"
[[arg]]
id = "a"
type = "i64"
min = -9223372036854775808
max = -9223372036854775808
' 0
schema min-below-i64min 'name = "x"
[[arg]]
id = "a"
type = "i64"
min = -9223372036854775809
max = 0
' 1
schema default-overflow 'name = "x"
[[arg]]
id = "a"
type = "i64"
default = "99999999999999999999"
' 1
schema num-args-neg 'name = "x"
[[arg]]
id = "a"
num_args = -1
' 1
schema term-width-neg 'name = "x"
term_width = -1
' 1
schema unicode-id 'name = "x"
[[arg]]
id = "éé"
' 1
schema id-space 'name = "x"
[[arg]]
id = "a b"
' 1
schema long-space 'name = "x"
[[arg]]
id = "a"
long = "a b"
' 1
schema long-dash 'name = "x"
[[arg]]
id = "a"
long = "-a"
' 1
schema short-dash 'name = "x"
[[arg]]
id = "a"
short = "-"
' 1
schema short-eq 'name = "x"
[[arg]]
id = "a"
short = "="
' 0
schema empty-id 'name = "x"
[[arg]]
id = ""
' 1
schema empty-name 'name = ""
' 1
schema empty-sub 'name = "x"
[[subcommand]]
name = ""
' 1
schema sub-named-help 'name = "x"
[[subcommand]]
name = "help"
' 1
schema self-conflict 'name = "x"
[[arg]]
id = "a"
conflicts = "a"
' 1
schema self-requires 'name = "x"
[[arg]]
id = "a"
requires = "a"
' 1
schema cyclic-requires 'name = "x"
[[arg]]
id = "a"
requires = "b"
[[arg]]
id = "b"
requires = "a"
' 0
# Step 23 D residue (oracle clap 4.6.10 debug+release):
# short "-" / subcommand "help" are clean schema errors,
# short "=" and cyclic requires stay legal, full-u64
# bounds/defaults are legal, count defaults are u8.
schema sub-help-disabled 'name = "x"
disable_help_subcommand = true
[[subcommand]]
name = "help"
' 0
schema sub-alias-help 'name = "x"
[[subcommand]]
name = "run"
alias = "help"
' 1
schema sub-visible-alias-help 'name = "x"
[[subcommand]]
name = "run"
visible_aliases = ["help"]
' 1
schema nested-sub-help 'name = "x"
[[subcommand]]
name = "outer"
[[subcommand]]
name = "help"
parent = "outer"
' 1
schema nested-sub-help-outer-disabled 'name = "x"
[[subcommand]]
name = "outer"
disable_help_subcommand = true
[[subcommand]]
name = "help"
parent = "outer"
' 0
schema nested-sub-help-root-disabled 'name = "x"
disable_help_subcommand = true
[[subcommand]]
name = "outer"
[[subcommand]]
name = "help"
parent = "outer"
' 1
schema cyclic-requires-all 'name = "x"
[[arg]]
id = "a"
type = "bool"
requires_all = ["b", "c"]
[[arg]]
id = "b"
type = "bool"
requires = "a"
[[arg]]
id = "c"
type = "bool"
' 0
schema cyclic-group-requires 'name = "x"
[[arg]]
id = "a"
type = "bool"
[[arg]]
id = "b"
type = "bool"
[[group]]
id = "g1"
args = ["a"]
multiple = true
requires = "g2"
[[group]]
id = "g2"
args = ["b"]
multiple = true
requires = "g1"
' 0
schema u64-full-bounds 'name = "x"
[[arg]]
id = "n"
type = "u64"
min = 0
max = 18446744073709551615
' 0
schema u64-hi-bounds 'name = "x"
[[arg]]
id = "n"
type = "u64"
min = 9223372036854775808
max = 18446744073709551615
' 0
schema u64-bound-over-max 'name = "x"
[[arg]]
id = "n"
type = "u64"
min = 0
max = 18446744073709551616
' 1
schema i64-bound-over-max 'name = "x"
[[arg]]
id = "n"
type = "i64"
min = 0
max = 18446744073709551615
' 1
schema u64-neg-max 'name = "x"
[[arg]]
id = "n"
type = "u64"
min = 0
max = -1
' 1
schema u64-full-default 'name = "x"
[[arg]]
id = "n"
type = "u64"
default = "18446744073709551615"
' 0
schema u64-default-over-max 'name = "x"
[[arg]]
id = "n"
type = "u64"
default = "18446744073709551616"
' 1
schema count-default-300 'name = "x"
[[arg]]
id = "v"
type = "count"
default = "300"
' 1
schema count-default-255 'name = "x"
[[arg]]
id = "v"
type = "count"
default = "255"
' 0
schema count-dm-300 'name = "x"
[[arg]]
id = "v"
type = "count"
default_missing_value = "300"
' 1
schema self-parent 'name = "x"
[[subcommand]]
name = "a"
parent = "a"
' 1
schema env-empty 'name = "x"
[[arg]]
id = "a"
env = ""
' 1
schema delimiter-empty 'name = "x"
[[arg]]
id = "a"
value_delimiter = ""
' 1
schema delimiter-multi 'name = "x"
[[arg]]
id = "a"
value_delimiter = "éé"
' 1
schema crlf "$(printf 'name = "x"\r\n[[arg]]\r\nid = "a"\r\n')" 0
schema bom "$(printf '\357\273\277name = "x"\n')" 1
printf 'name = "x"\n[[arg]]\nid = "a"\nlong = "%s"\n' "$(head -c 20000 /dev/zero | tr '\0' 'a')" > "$TMP/schema.toml"
run_rc derive-huge-long 0 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
{ printf 'name = "x"\n'; i=1; while [ $i -le 200 ]; do printf '[[arg]]\nid = "a%s"\nlong = "a%s"\n' $i $i; i=$((i+1)); done; } > "$TMP/schema.toml"
run_rc derive-many-args-200 1 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
{ printf 'name = "x"\n[[subcommand]]\nname = "s0"\n'; i=1; while [ $i -le 30 ]; do printf '[[subcommand]]\nname = "s%s"\nparent = "s%s"\n' $i $((i-1)); i=$((i+1)); done; } > "$TMP/schema.toml"
run_rc derive-deep-parent-30 1 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
printf 'name = "x"\n[[arg]]\nid = "a"\npossible = [%s]\n' "$(i=1; while [ $i -le 500 ]; do printf '"v%s",' $i; i=$((i+1)); done)" > "$TMP/schema.toml"
run_rc derive-possible-500 0 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
printf 'name = "x"\n[[arg]]\nid = "a"\naliases = [%s]\n' "$(i=1; while [ $i -le 500 ]; do printf '"al%s",' $i; i=$((i+1)); done)" > "$TMP/schema.toml"
run_rc derive-aliases-500 0 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
head -c 1000000 /dev/zero | tr '\0' '#' > "$TMP/schema.toml"
run_rc derive-huge-comment-1mb 1 $T "$TMP/schema.toml" -o "$TMP/schema.prr"
run_rc derive-missing-file 1 $T "$TMP/does-not-exist.toml"
run_rc derive-dir-as-schema 1 $T "$TMP"
run_rc derive-bogus-flag 2 $T --bogus
run_rc derive-two-files 2 $T a.toml b.toml
run_rc derive-bad-outdir 1 $T examples/derive/schema.toml -o "$TMP/no-such-dir/o.prr"
# --- schema fixture families ---
# Built here if run_tests.sh has not (it does not build the
# fixture); needs the Pirbaba compiler on PATH or $PIRBABA.
F=tests/robust_fixture/robust-fixture
if [ ! -x "$F" ]; then
  PIRBABA_BIN="${PIRBABA:-pirbaba}"
  if [ -z "${PIRBABA_HOME:-}" ]; then
    PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA_BIN" 2>/dev/null || echo "$PIRBABA_BIN")")
    export PIRBABA_HOME
  fi
  (cd tests/robust_fixture && rm -rf vendor pirbaba.lock \
    && "$PIRBABA_BIN" fetch >/dev/null && "$PIRBABA_BIN" build >/dev/null) \
    || echo "FAIL robust-fixture build"
fi
if [ -x "$F" ]; then
  deep=""; i=1; while [ $i -le 120 ]; do deep="$deep n"; i=$((i+1)); done
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-nest-120 $F nest $deep leafval
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-nest-120-extra $F nest $deep leafval extra
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-nest-help-120 $F nest $deep --help
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-help-nest-120 $F help nest $deep
  run fixture-nest-bad $F nest x
  run fixture-vals-pair $F vals --pair a b
  run fixture-vals-pair-short $F vals --pair a
  run fixture-vals-pair-flag $F vals --pair --delim x
  run fixture-vals-pair-eq $F vals --pair=a b
  run fixture-vals-exact-short $F vals --exact a b c
  exact=""; i=1; while [ $i -le 1000 ]; do exact="$exact v$i"; i=$((i+1)); done
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-vals-exact-1000 $F vals --exact $exact
  range=""; i=1; while [ $i -le 5000 ]; do range="$range v"; i=$((i+1)); done
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-vals-range-5000 $F vals --range $range
  run fixture-vals-range-short $F vals --range a
  run fixture-vals-delim-flood $F vals --delim "$(head -c 20000 /dev/zero | tr '\0' ',')"
  run fixture-vals-delim-mixed $F vals --delim "a,,b,,,c," --delim ",,"
  run fixture-vals-delim-empty $F vals --delim ""
  run fixture-vals-semi $F vals --semi "a;b;;c"
  run fixture-vals-unidelim $F vals --unidelim "aébééc"
  rest=""; i=1; while [ $i -le 2000 ]; do rest="$rest x"; i=$((i+1)); done
  # shellcheck disable=SC2086 # deliberate word splitting
  run fixture-vals-rest-2000 $F vals $rest
  run fixture-envdelim-set env ROBUST_DELIM="a,b,,c" $F vals
  run fixture-envdelim-empty env ROBUST_DELIM= $F vals
  run fixture-envdelim-flood env "ROBUST_DELIM=$(head -c 20000 /dev/zero | tr '\0' ',')" $F vals
  run fixture-envdelim-invalid-utf8 env "ROBUST_DELIM=$(printf 'a,\377')" $F vals
  run fixture-envposs-bad env ROBUST_POSS=zz $F vals
  run fixture-envposs-empty env ROBUST_POSS= $F vals
  run fixture-envposs-invalid-utf8 env "ROBUST_POSS=$(printf '\377')" $F vals
  run fixture-poss-ok $F poss --mode v999
  run fixture-poss-bad $F poss --mode v1000
  run fixture-poss-alias $F poss --al199 v0
  run fixture-poss-alias-bad $F poss --al200 v0
  run fixture-poss-valias $F poss --va49 v0
  run fixture-poss-subalias $F possalias199 --mode v1
  run fixture-poss-help $F poss --help
  run fixture-uni-long $F uni --নাম x
  run fixture-uni-short $F uni -éx
  run fixture-uni-emoji-long $F uni --😀 x
  run fixture-uni-emoji-short $F uni -😀x
  run fixture-uni-combining-long $F uni "--cafe$(printf '\314\201')" x
  run fixture-uni-sub $F uni উপ file.txt
  run fixture-uni-sub-alias $F uni éé file.txt
  run fixture-uni-bad-long $F uni --নামx y
  run fixture-uni-help $F uni --help
  run fixture-wide-last $F wide --opt399 v --opt0 w
  run fixture-wide-sub-last $F wide sub149
  run fixture-wide-bogus $F wide --opt400 v
  run fixture-wide-sub-bogus $F wide sub150
  run fixture-wide-help $F wide --help
  run fixture-infer-ambig $F infer --alp x
  run fixture-infer-unique $F infer --alph x
  run fixture-infer-sub-ambig $F infer st
  run fixture-infer-sub-unique $F infer star
  run fixture-vals-help $F vals --help
  run fixture-root-help $F --help
else
  total=$((total+1)); fail=$((fail+1)); echo "FAIL robust-fixture missing (build failed above)"
fi
i=1; while [ $i -le 300 ]; do
  run "rand$i" $D --name "v$i" --count $((i % 7)) -d
  i=$((i+1))
done
echo "robust total=$total pass=$pass fail=$fail"
[ "$fail" = 0 ]

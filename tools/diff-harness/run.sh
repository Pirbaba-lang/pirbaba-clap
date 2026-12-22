#!/bin/sh
# Diff harness: real clap 4.6.10 vs pirbaba-clap, byte compare.
# Needs ~/workspace/clap-upstream (path deps) + cargo + pirbaba.
# Usage: sh tools/diff-harness/run.sh [tree ...] [dynamic]
#   trees: demo headings groups override styled (static outputs)
#   dynamic: clap_complete unstable-dynamic protocol cases
#            (registration x5, callbacks x5 shells, errors,
#            entry fallthrough, path fixture, dyn edge tree)
#   no arguments: all static trees + dynamic
set -u
cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:$PATH"
PIRBABA="${PIRBABA:-$HOME/.local/share/pirbaba/0.13.0/pirbaba}"
export PIRBABA_HOME="${PIRBABA_HOME:-$(dirname "$PIRBABA")}"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
# Step 15 residue B: build both sides outside the repo tree.
# pirbaba fetch walks the whole path-dependency tree and
# fails ("cannot read dependency files: clap", bare on
# 0.12.0) once a nested cargo target/debug/build/<crate>/
# <hash>/out tree (rel depth 8) or in-repo vendor/ copies
# exist under the repo root, so the old cargo-then-fetch
# order broke on a clean tree and on any tree with a stale
# target/. Minimal library copy + TMP target, as in
# tools/fuzz-r4/run.sh.
REF="$TMP/target/debug/clap-diff-ref"
PR="$TMP/prbuild/clap-diff-pr"
(cd tools/diff-harness && CARGO_TARGET_DIR="$TMP/target" CARGO_PROFILE_DEV_DEBUG=0 cargo build --offline -q) || exit 1
mkdir -p "$TMP/lib/src" "$TMP/prbuild"
cp src/lib.prr "$TMP/lib/src/lib.prr"
cp -r src/clap "$TMP/lib/src/clap"
cp pirbaba.toml "$TMP/lib/pirbaba.toml"
cp tools/diff-harness/pirbaba/main.prr "$TMP/prbuild/main.prr"
cat > "$TMP/prbuild/pirbaba.toml" <<EOF
[package]
name = "clap-diff-pr"
version = "0.1.0"
entry = "main.prr"
output = "clap-diff-pr"
[dependencies]
clap = { path = "../lib" }
EOF
(cd "$TMP/prbuild" && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null) || exit 1
trees=""
dynamic=0
if [ $# = 0 ]; then
  trees="demo headings groups override styled step6"
  dynamic=1
else
  for a in "$@"; do
    if [ "$a" = dynamic ]; then dynamic=1; else trees="$trees $a"; fi
  done
fi
outs="help longhelp man version err bash zsh fish elvish powershell bash-after zsh-after fish-after elvish-after powershell-after"
grand=0; pairs=0; exact=0
for t in $trees; do
  for o in $outs; do
    env -u COMPLETE -u _CLAP_COMPLETE_INDEX -u _CLAP_IFS \
      -u CLAP_DIFF_TREE -u CLAP_DIFF_BIN -u CLAP_DIFF_COMPLETER \
      "$REF" "$t" "$o" >"$TMP/ref" 2>/dev/null; rrc=$?
    env -u COMPLETE -u _CLAP_COMPLETE_INDEX -u _CLAP_IFS \
      -u CLAP_DIFF_TREE -u CLAP_DIFF_BIN -u CLAP_DIFF_COMPLETER \
      "$PR" "$t" "$o" >"$TMP/prout" 2>/dev/null; prc=$?
    d=$(diff "$TMP/ref" "$TMP/prout" | grep -c '^[<>]' || true)
    pairs=$((pairs+1)); grand=$((grand+d))
    if [ "$d" = 0 ] && [ "$rrc" = "$prc" ]; then exact=$((exact+1)); fi
    echo "$t $o diff=$d exit_ref=$rrc exit_pr=$prc"
  done
done
echo "TOTAL pairs=$pairs exact=$exact grand_diff=$grand"

# ---------------- dynamic completion protocol ----------------
dyn_pairs=0; dyn_exact=0; dyn_grand=0
if [ "$dynamic" = 1 ]; then
  REF_ABS="$REF"
  PR_ABS="$PR"
  FIX="$TMP/fixture"
  mkdir -p "$FIX/beta"
  : >"$FIX/alpha.txt"; : >"$FIX/alpine.md"
  : >"$FIX/beta/inner.txt"; : >"$FIX/.hidden"; : >"$FIX/source.prr"
  VT=$(printf '\013')
  NL=$(printf '\nX'); NL=${NL%X}

  # dyn_run <name> <tree> <complete> <index|-> <ifs|-> -- [args...]
  #   complete/index/ifs of "-" leave the variable unset.
  #   DYN_BIN / DYN_COMP globals override bin/completer.
  #   Runs both binaries in the path fixture with HOME=fixture,
  #   compares stdout + stderr + exit code byte for byte.
  dyn_run() {
    name=$1; tree=$2; complete=$3; index=$4; ifs=$5; shift 5
    [ $# -gt 0 ] && [ "$1" = -- ] && shift
    for side in ref pr; do
      if [ "$side" = ref ]; then bin=$REF_ABS; else bin=$PR_ABS; fi
      (
        cd "$FIX" || exit 99
        export HOME="$FIX" CLAP_DIFF_TREE="$tree"
        unset COMPLETE _CLAP_COMPLETE_INDEX _CLAP_IFS \
          CLAP_DIFF_BIN CLAP_DIFF_COMPLETER
        [ "$complete" != - ] && COMPLETE=$complete && export COMPLETE
        [ "$index" != - ] && _CLAP_COMPLETE_INDEX=$index && export _CLAP_COMPLETE_INDEX
        [ "$ifs" != - ] && _CLAP_IFS=$ifs && export _CLAP_IFS
        [ -n "${DYN_BIN:-}" ] && CLAP_DIFF_BIN=$DYN_BIN && export CLAP_DIFF_BIN
        [ -n "${DYN_COMP:-}" ] && CLAP_DIFF_COMPLETER=$DYN_COMP && export CLAP_DIFF_COMPLETER
        "$bin" "$@"
      ) >"$TMP/$side.out" 2>"$TMP/$side.err"
      eval "${side}_rc=$?"
    done
    d=0
    cmp -s "$TMP/ref.out" "$TMP/pr.out" || d=$((d+1))
    cmp -s "$TMP/ref.err" "$TMP/pr.err" || d=$((d+1))
    [ "$ref_rc" = "$pr_rc" ] || d=$((d+1))
    dyn_pairs=$((dyn_pairs+1))
    if [ "$d" = 0 ]; then
      dyn_exact=$((dyn_exact+1))
      echo "dyn $name exact"
    else
      lines=$(diff "$TMP/ref.out" "$TMP/pr.out" | grep -c '^[<>]' || true)
      dyn_grand=$((dyn_grand+lines+1))
      echo "dyn $name DIFF exit_ref=$ref_rc exit_pr=$pr_rc"
      echo "-- stdout ref/pr diff:"; diff "$TMP/ref.out" "$TMP/pr.out" | head -n 30
      echo "-- stderr ref:"; cat -A "$TMP/ref.err"; echo
      echo "-- stderr pr:"; cat -A "$TMP/pr.err"; echo
    fi
  }

  # dyn_cb <name> <tree> <index> [words...]
  #   one callback context in all five shells, with the env
  #   each shell's registration script would set
  dyn_cb() {
    cb_name=$1; cb_tree=$2; cb_index=$3; shift 3
    dyn_run "$cb_name/bash"       "$cb_tree" bash       "$cb_index" "$VT" -- -- "$@"
    dyn_run "$cb_name/zsh"        "$cb_tree" zsh        "$cb_index" "$NL" -- -- "$@"
    dyn_run "$cb_name/fish"       "$cb_tree" fish       0           -     -- -- "$@"
    dyn_run "$cb_name/elvish"     "$cb_tree" elvish     "$cb_index" '\n'  -- -- "$@"
    dyn_run "$cb_name/powershell" "$cb_tree" powershell 0           -     -- -- "$@"
  }

  # registration scripts, fixed bin/completer, quoting, bin forms
  for s in bash zsh fish elvish powershell; do
    dyn_run "reg/$s" demo "$s" - - --
    DYN_COMP="/opt/my demo/demo's bin"
    dyn_run "reg-quote/$s" demo "$s" - - --
    DYN_COMP=""
    DYN_BIN="my-demo"
    dyn_run "reg-bin-dash/$s" demo "$s" - - --
    DYN_BIN="my demo"
    dyn_run "reg-bin-space/$s" demo "$s" - - --
    DYN_BIN=""

  done

  # demo tree callback contexts x5 shells
  dyn_cb demo/root-empty    demo 1 demo ""
  dyn_cb demo/root-dash     demo 1 demo -
  dyn_cb demo/root-dashdash demo 1 demo --
  dyn_cb demo/root-long     demo 1 demo --c
  dyn_cb demo/root-a        demo 1 demo a
  dyn_cb demo/cluster       demo 1 demo -v
  dyn_cb demo/negative      demo 1 demo -1
  dyn_cb demo/color-empty   demo 2 demo --color ""
  dyn_cb demo/color-eq      demo 1 demo --color=a
  dyn_cb demo/color-hidden  demo 2 demo --color s
  dyn_cb demo/add-empty     demo 2 demo add ""
  dyn_cb demo/add-dash      demo 2 demo add -
  dyn_cb demo/remote-empty  demo 2 demo remote ""
  dyn_cb demo/help-empty    demo 2 demo help ""
  dyn_cb demo/help-remote   demo 3 demo help remote ""
  dyn_cb demo/help-escaped  demo 4 demo help -- add ""
  dyn_cb demo/help-terminal demo 3 demo help add ""
  dyn_cb demo/delimiter     demo 2 demo --tags red,g
  dyn_cb demo/delimiter-eq  demo 1 demo --tags=red,
  dyn_cb demo/path-config   demo 2 demo --config ""
  dyn_cb demo/path-output   demo 2 demo --output ""
  dyn_cb demo/path-dotfile  demo 2 demo --config .h
  dyn_cb demo/path-subdir   demo 2 demo --config beta/
  dyn_cb demo/path-tilde    demo 2 demo --config "~/"
  dyn_cb demo/escaped       demo 2 demo -- ""
  dyn_cb demo/unknown       demo 2 demo --unknown ""
  dyn_cb demo/positional    demo 2 demo xyz ""

  # other trees: tag/display_order sorting at the root
  dyn_cb styled/root-empty   styled   1 demo ""
  dyn_cb styled/root-dash    styled   1 demo -
  dyn_cb styled/root-dashdash styled  1 demo --
  dyn_cb headings/root-empty headings 1 demo ""
  dyn_cb groups/root-empty   groups   1 demo ""
  dyn_cb groups/root-dash    groups   1 demo -
  dyn_cb override/root-empty override 1 demo ""

  # dyn edge tree contexts x5 shells
  dyn_cb dyn/root-empty  dyn 1 demo ""
  dyn_cb dyn/root-dash   dyn 1 demo -
  dyn_cb dyn/multi-empty dyn 2 demo --multi ""
  dyn_cb dyn/multi-one   dyn 3 demo --multi aa ""
  dyn_cb dyn/multi-prefix dyn 3 demo --multi aa b
  dyn_cb dyn/short-value dyn 1 demo -o
  dyn_cb dyn/hyphen      dyn 2 demo --hyphen -
  dyn_cb dyn/pos-choice  dyn 2 demo red ""
  dyn_cb dyn/pos-rest    dyn 3 demo red one ""
  dyn_cb dyn/plain       dyn 2 demo plain ""
  dyn_cb dyn/hidden-opt  dyn 1 demo --hidden
  dyn_cb dyn/hidden-sub  dyn 1 demo s
  dyn_cb dyn/exe         dyn 2 demo --exe ""
  dyn_cb dyn/dir         dyn 2 demo --dir ""
  dyn_cb dyn/eq          dyn 1 demo --eq=
  dyn_cb dyn/help        dyn 2 demo help ""

  # step6 tree: short aliases, custom/static/path completers,
  # external candidates, display_order 0/ties
  dyn_cb step6/root-empty   step6 1 demo ""
  dyn_cb step6/root-dash    step6 1 demo -
  dyn_cb step6/root-ext     step6 1 demo ext
  dyn_cb step6/root-r       step6 1 demo r
  dyn_cb step6/cluster-v    step6 1 demo -v
  dyn_cb step6/cluster-W    step6 1 demo -W
  dyn_cb step6/mode-empty   step6 2 demo --mode ""
  dyn_cb step6/mode-s       step6 2 demo --mode s
  dyn_cb step6/mode-eq      step6 1 demo --mode=f
  dyn_cb step6/pick-empty   step6 2 demo --pick ""
  dyn_cb step6/pick-second  step6 3 demo --pick first-value ""
  dyn_cb step6/pick-attached step6 1 demo --pick=first-value
  dyn_cb step6/file-empty   step6 2 demo --file ""
  dyn_cb step6/file-s       step6 2 demo --file s
  dyn_cb step6/alias-value  step6 2 demo -O ""
  dyn_cb step6/hidden-alias step6 2 demo -p ""
  dyn_cb step6/help-empty   step6 2 demo help ""

  # entry protocol: shell resolution, errors, fallthrough
  dyn_run entry/unknown-shell   demo tcsh          - - --
  dyn_run entry/unknown-stem    demo /usr/bin/tcsh - - --
  dyn_run entry/stem-zsh        demo /usr/bin/zsh  - - --
  dyn_run entry/powershell-exe  demo powershell.exe - - --
  dyn_run entry/pwsh            demo pwsh          - - --
  dyn_run entry/no-dashdash     demo bash          - - -- demo ""
  dyn_run entry/dashdash-only   demo bash          - - -- --
  dyn_run entry/unset           demo -             - - -- demo help
  dyn_run entry/empty           demo ""            - - -- demo help
  dyn_run entry/zero            demo 0             - - -- demo help
  dyn_run entry/bash-no-index   demo bash          - "$VT" -- -- demo ""
  dyn_run entry/bash-index-0    demo bash          0 "$VT" -- -- demo ""
  dyn_run entry/bash-index-over demo bash          5 "$VT" -- -- demo ""
  dyn_run entry/elvish-no-index demo elvish        - '\n'  -- -- demo ""
  dyn_run entry/fish-bin-only   demo fish          - -     -- -- demo
  dyn_run entry/zsh-append      demo zsh           2 "$NL" -- -- demo add
  dyn_run entry/bash-no-append  demo bash          2 "$VT" -- -- demo add

  echo "DYNAMIC pairs=$dyn_pairs exact=$dyn_exact grand_diff=$dyn_grand"
fi

if [ "$exact" != "$pairs" ]; then exit 1; fi
if [ "$dynamic" = 1 ] && [ "$dyn_exact" != "$dyn_pairs" ]; then exit 1; fi
exit 0

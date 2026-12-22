# Diff fuzz round 8 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 19 worker D). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4/5/6/7:

- `flagalias` — subcommand flag aliases (visible/hidden long
  and short) x styled/colour matrix (Always/Auto/Never +
  NO_COLOR/CLICOLOR(_FORCE)/TERM) x `infer_subcommands`,
  global args, required arg inside a flag-invoked
  subcommand. English byte-compared; Bangla/Banglish locale
  sanity in `locale` mode.
- `negargterm` — per-arg `allow_negative_numbers` (no
  command-level setting; one arg explicitly off) x
  `value_terminator` x delimiter `num_args` ranges x
  `require_equals`, negative positional runs before `--`,
  subcommand with its own mix.
- `reqcycle` — requires cycles (arg<->arg, in a subcommand
  with and without a required `multiple(false)` group) x
  group requires/conflicts x `requires_all` x
  `required_unless_present_any/all` x `conflicts_with_all`.
- `derive8` — derive-schema widen: root
  `subcommand_required` + `arg_required_else_help`,
  two-level flatten (env + default), `Option<Vec>` +
  `require_equals` Option, SCREAMING ValueEnum +
  `ignore_case`, group conflicts inside a struct, count +
  ranged default. Each subcommand carries its implicit
  PascalCase group (`multiple=true`, direct args) exactly as
  clap_derive emits.
- `envdefconf` — env x `overrides_with` x
  `default_value_ifs` (two rules) x `conflicts_with_all` x
  `hide_env_values` x exclusive env x required-unless + env,
  env matrix (valid/empty/invalid per var).
- `multiextflag` — multicall x external subcommands x flag
  aliases (applet-level and nested), globals (incl. one
  declared in a nested subcommand), argv[0] basename
  dispatch incl. paths/unknown/empty/upper-case.
- `narrowtmpl` — narrow COLUMNS focus (this tree draws
  mostly 0–60 incl. 0, plus malformed/wide) x help
  templates (root and subcommand) x styled/colour matrix x
  headings / `next_line_help` / env+default suffixes / long
  help wrapping. English byte-compared; locale sanity in
  `locale` mode.

All other trees also draw COLUMNS values (40–200, narrow
<40 incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 600 =
4200, widened from round 7's 3500), `locale` (flagalias +
narrowtmpl sanity, Pirbaba-only extension, not
byte-compared, 2 trees x 300 = 600).

```sh
sh tools/fuzz-r8/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (release profile: the debug oracle panics on
deep-global debug asserts; path deps
`../../../clap-upstream` + its `clap_complete`, features
wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local
stub, same convention as fuzz-r4/r5/r6/r7). The Pirbaba
side is built by run.sh from a minimal library copy
(`src/lib.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261226.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 19 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261226 run 4200/4200 exact, dyn 4200/4200,
locale 600/600; seed 777005 run 4200/4200, dyn
4200/4200, locale 600/600. Round-7 regression
(seed 20261225) unchanged: run 4200/4200, dyn 3500/3500,
locale 300/300. Round-6 regression (seed 20261224,
run only) unchanged: 4186/4200 (14 oracle-quirk only).
In-binary cases 742/743 in a temp-dir build (729/730
before, same single local path-completer failure;
13 new assertions).

Library fixes this round: `overrides_with` is an implicit
conflict upstream, so env-sourced presence (added after
react-time removal) conflicts cli+env and env+env override
pairs; a requires-derived missing arg conflicting with a
present arg is excused (`is_missing_required_ok`, incl.
shared `multiple(false)` group and overrides), an absent
missing arg's group requires still lists the group, the
missing list follows gather order, and missing-required
usage follows upstream unrolled-required order; a
positional `value_terminator` no longer surfaces a pending
invalid-value error (a later unknown argument wins); a
global declared in a nested subcommand propagates to
every ancestor incl. a multicall root, and external
matches append globals ancestor-defined first.

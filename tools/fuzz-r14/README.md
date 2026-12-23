# Diff fuzz round 14 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 25 worker C). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4-13 (checked against their READMEs):
round 14 takes the Step 24 new API surface
(`override_help`/`display_name`/`subcommand_negates_reqs`/
`defer`/`value_names`/`default_values_if`/bulk aliases/
`mut_subcommand(s)`/command `next_line_help` +
`hide_possible_values`/`dont_collapse_args_in_usage`/
`external_subcommand_value_parser`/ValueParser constructors/
`Arg::raw`/`number_of_values`/`Arg::group(s)`) under fuzz
for the first time. `help_expected` is deliberately
excluded: it asserts exit 101 with library framing that
differs from the upstream panic by design (documented
deviation).

- `overdisp` — `override_help` (custom text, empty `""`) +
  `display_name` (root/sub) x styled colour matrix x
  `propagate_version` x help template
  `{name} {bin} {version}` x global env/default host.
  English byte-compared; locale sanity in `locale` mode.
- `negreqs` — `subcommand_negates_reqs` at root and nested,
  required env arg, required `multiple(false)` group,
  global env/default, sub flag conflicting a global,
  nested required arg.
- `mutsub14` — `mut_subcommand`/`mut_subcommands` x
  `infer_subcommands` x display order x global env count:
  nested mut, added arg, bulk visible-alias/hide/replace,
  then singular mut disabling the help flag (move-to-end,
  display order kept).
- `defer14` — `defer` on root and two subs (placeholder
  abouts; deferred required positional, possible-values
  env/default, nested subcommand, ranged env/default,
  deferred global count) x `propagate_version` x global
  env/default.
- `valnames` — `value_names` (exact/overflow/single +
  delimiter) + `default_values_if(s)` chains +
  `default_value_if(s)` + bulk aliases (arg and
  subcommand) + `Arg::group(s)` materialisation with a
  group conflict + leaf `raw(true)` positional +
  `number_of_values(2)` + `infer_long_args`.
- `extvp` — `external_subcommand_value_parser` ranged i64
  at root and PossibleValuesParser nested, x global
  conflicts (global-global, sub-flag, external token) +
  env globals + known subcommands.
- `globshape` — command-level `next_line_help` +
  `hide_possible_values` (propagating globals; a plain sub
  sets both false) + `dont_collapse_args_in_usage` +
  ValueParser constructors (bool/string/path_buf/
  os_string/possible_values) x styled colour matrix x
  env/default/possible-value suffixes. English
  byte-compared; locale sanity in `locale` mode.

All trees also draw COLUMNS values (40-200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 1200 =
8400, widened from round 13's 7700), `locale` (overdisp +
globshape sanity, Pirbaba-only extension, not
byte-compared, 2 trees x 300 = 600).

    sh tools/fuzz-r14/run.sh [seed] [per-tree]
    # env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
    #      MODES="run dyn locale" (default all)

Measured trees/seeds only — not universal parity.

Measured (Step 25 worker C, Pirbaba 0.13.1, scratch tree):
seeds 20270101 and 777011 both run 4200/4200 exact
(7 x 600); dyn seed 20270101 8400/8400, seed 777011
8399/8400 (one upstream clap_complete unreachable panic,
complete.rs:701, completing `--x` after `--` behind a
pending multi-value option — pirbaba returns no candidates
rc 0, panic not replicated, itemised residue); locale
600/600 both seeds. Regression: fuzz-regress s12
4200/4200 (seed 20261221) + s13dyn 923/923 = 5123/5123;
fuzz r13 seed 20261231 run re-measured on this tree (see
docs/PARITY.md Step 25 worker C section for the count).

Divergences found and fixed in-library: negates-reqs
usage (prefix suppression, two-line full usage with
forced-optional positionals, help usage line, flat help
prefix); defer expansion in the help-subcommand walk, in
the unknown-long tip search, and in completion prepare
(dynamic + static); command `next_line_help` reaching
`help help` and flat help sections; external
possible-values parser validation (invalid/empty,
precedence over conflicts, `...` empty-value name);
pending occurrence below its num_args minimum leaving
smart usage; template `{name}`/`{bin}`/`{version}`
wrapping at term width; narrow next-line boundary for
no-suffix args.

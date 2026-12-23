# Diff fuzz round 13 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 24 worker B). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4-12 (checked against their READMEs;
`flatten_help`/`required_if`/multicall alone were round 12,
so round 13 takes the Step 23 deferred API and its combos):

- `mutrebuild` — `mut_arg`/`mut_args`/`mut_group` rebuilt
  trees: mut_arg move-to-end registration order, mut_args
  renames + default rewrite preserving order, mut_group
  required toggle + move-to-end, subcommand mut_arg/mut_args.
  Pirbaba callback shape (`fn(songkhya) -> songkhya`, CL5)
  vs upstream closures; final tree byte-compared.
- `osdefaults` — the `_os` family combined: `env_os`,
  `default_value_os`/`default_values_os`,
  `default_missing_value_os`/`_values_os` last-setter-wins
  in both orders, `default_value_if_os`/`_ifs_os`, an
  OsString-parser arg, env matrix + invalid-UTF-8 argv/env
  bytes from the generator.
- `styleget` — `get_styles` round-trips: attached styles
  read back with slots rewritten (root), `Styles::plain`
  (plain sub), fresh-default `get_styles` mutated and
  discarded (fresh sub), partial styled defaults (partial
  sub); colour matrix (Always/Auto/Never +
  NO_COLOR/CLICOLOR(_FORCE)/TERM) + env/default/possible-
  value suffixes. English byte-compared; Bangla/Banglish
  locale sanity in `locale` mode.
- `flatmulti` — `flatten_help` x `multicall` (PARITY.md
  Step 23: not measured): flatten_help on the multicall
  root and on two applets, globals/env/flag aliases/hidden
  subcommand inside applets, argv[0] basename dispatch
  incl. paths/unknown/empty/upper-case.
- `flatinfer` — `flatten_help` x `infer_subcommands` /
  `infer_long_args` x visible aliases + flag aliases x
  hidden subcommand x global conflicts x help template
  `{all-args}` + `{subcommands}` x styles/colour matrix.
  English byte-compared; locale sanity in `locale` mode.
- `derive13` — Step 23 singular derive-schema keys rebuilt
  as builder trees: `required_if_eq` with `=` inside the
  value (`mode=fa=st`), `requires_if` with `=` inside the
  value (`x=1=token`), `env_os`/`default_os`/`defaults_os`/
  `default_missing_value_os` keys, command `flatten_help`
  key, implicit PascalCase groups (`multiple=true`, direct
  args) per command exactly as clap_derive emits.
- `countcap` — `ArgAction::Count` caps: stored-u8
  saturation at 255 from CLI clusters, env/default/
  default-missing count validation (0..=255, >255 errors),
  `default_values` first-value read, count x conflicts,
  leaf count with default 255.

All trees also draw COLUMNS values (40-200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 1100 =
7700, widened from round 12's 7000), `locale` (styleget +
flatinfer sanity, Pirbaba-only extension, not
byte-compared, 2 trees x 300 = 600).

    sh tools/fuzz-r13/run.sh [seed] [per-tree]
    # env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
    #      MODES="run dyn locale" (default all)

Measured trees/seeds only — not universal parity.

Measured (Step 24, Pirbaba 0.13.1): seeds 20261231 and
777010 both run 4200/4200 exact (7 x 600), dyn 7700/7700,
locale 600/600. Divergences found and fixed in-library:
Count + explicit num_args(0..=1) + require_equals value
spec / implicit [default: 0] / equals-value store /
dynamic cluster gate; flatten_help x multicall error
usage, help-applet sections, empty-bin leading space.

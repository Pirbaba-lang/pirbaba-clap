# Diff fuzz round 4 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 15 worker C). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default:

- `extsub` — derive `external_subcommand` shape
  (`allow_external_subcommands` root + nested), globals,
  env/default, hidden sub.
- `multicall` — derive `multicall` shape; argv[0] basename
  dispatch incl. paths, unknown/empty/upper-case applets.
- `vecpos` — derive `Vec<T>` shapes: vec positional
  (`num_args 1..` + append), vec option, pair/delimiter/
  `num_args` ranges, `last` vec, `trailing_var_arg`.
  Required-vec spelling is worker A's known residue and is
  deliberately not exercised; vec-positional occurrence
  recording splits are classified `known-A`.
- `styled2` — styled/colour combos: all `Styles` slots,
  Always/Auto/Never, NO_COLOR/CLICOLOR(_FORCE)/TERM matrix,
  possible-values-with-help long suffix, hidden values,
  `hide_possible_values`, `next_line_help`.
- `tmplloc` — help-template edge tags (`{long_about}`
  underscore, `{about-section}`/`{author-section}`,
  unterminated brace, unknown tags, `{{name}}`) in English
  byte-compared; Bangla/Banglish locale is a Pirbaba-only
  extension, sanity-checked in `locale` mode (no crash,
  tags substituted, exit 0/2), not byte-compared.
- `deep4` — 4-level nesting, globals at every level,
  propagate-version, infer long/subcommand,
  `args_conflicts_with_subcommands` mid-tree.
- `order999` — `display_order` edges (0/999/1000/1500/2000,
  subcommand orders) vs help/version position.

All trees also draw COLUMNS values (40–200, narrow <40
incl. the documented `COLUMNS=0` deviation, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, 4 trees), `robust`
(malformed argv/env/unicode/terminal sizes, both sides
compared), `locale` (above).

```sh
sh tools/fuzz-r4/run.sh [seed] [per-tree]
```

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies root token/depth dump-line differences
as oracle-quirk, not library divergence. Measured
trees/seeds only — not universal parity.

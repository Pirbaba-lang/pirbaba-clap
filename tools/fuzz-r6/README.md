# Diff fuzz round 6 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 17 worker D). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default:

- `negterm` — negative numbers x value terminator x `--` x
  last/trailing/hyphen shapes: ranged i64/f64, delimiter +
  terminator vec, required positional + `last(true)` tail,
  subcommand with negatives explicitly off, `hyph`
  allow-hyphen positional (unknown flag tokens become the
  pending option's value upstream), last-positional shape.
  Upstream command-level `allow_negative_numbers` is spelled
  per-arg in Pirbaba (root args only).
- `helpact` — help/version action precedence vs required,
  unknown, clusters, `help` subcommand nesting, custom
  Help/Version actions, long_about/long_version, disabled
  help flag / help subcommand, `subcommand_required` +
  `arg_required_else_help` nesting.
- `envlocsty` — env x styled x template combos: all `Styles`
  slots, Always/Auto/Never + NO_COLOR/CLICOLOR(_FORCE)/TERM
  matrix, help templates (root + subcommands), env/default/
  possible-value (alias + hidden) suffixes, `hide_env(_values)`,
  env flag/count/delimiter-vec/positional. English
  byte-compared; Bangla/Banglish locale is a Pirbaba-only
  extension, sanity-checked in `locale` mode (no crash, tags
  substituted, exit 0/2), not byte-compared.
- `deriveschema` — derive-schema widen: nested flatten
  groups, Option<Vec>/Vec shapes (`num_args(0..)` Append),
  bool/count fields, ValueEnum aliases, env +
  default_missing, global derive arg,
  `args_conflicts_with_subcommands` with required group +
  leaf subcommand. Each subcommand carries its implicit
  PascalCase group (`multiple=true`, direct args) exactly as
  clap_derive emits.
- `cluster` — short clusters, attached/equals values,
  `infer_long_args` ambiguity, `infer_subcommands`, arg and
  subcommand aliases (visible + hidden).
- `delimnum` — `num_args` ranges x delimiters x defaults x
  `require_equals` x value-terminator subcommand shapes.
- `conflicorder` — conflicts/requires/exclusive/overrides/
  `default_value_if` ordering and error precedence.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 400 =
2800, widened from round 5's 2100), `locale` (above).

```sh
sh tools/fuzz-r6/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --offline` in this directory
(path deps `../../../clap-upstream` + its `clap_complete`,
features wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local stub,
same convention as fuzz-r4/r5/diff-harness). The Pirbaba side
is built by run.sh from a minimal library copy
(`src/lib.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261224.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 17 result (seed 20261224, Pirbaba compiler 0.13.1):
run 4186/4200 exact — negterm/helpact/envlocsty/cluster/
delimnum/conflicorder 600/600, deriveschema 586/600 (14
oracle-quirk only); dyn 2800/2800; locale 300/300. Second
seed 777003: run 4186/4200 (14 oracle-quirk only; one
nested missing-subcommand chain-name divergence found and
fixed in this round), dyn 2800/2800. Round-5 regression
(seed 20261223) unchanged: 4009/4200, 191 oracle-quirk only.

Library fixes this round: args_conflicts_with_subcommands
negates the parent required set and suppresses its required
spelling in subcommand usage; zero-value occurrences
(`num_args(0..)`) create group entries, satisfy required
groups, conflict and spell in smart usage; unknown flag
tokens become the pending option's value when the current
positional allows hyphen/negative values (known flags still
win); dynamic completion prior-word walk recognises primary
long + visible aliases only (hidden alias is not a value
taker); nested missing-subcommand error names the plain
chain ("demo nested").

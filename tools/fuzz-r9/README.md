# Diff fuzz round 9 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 20 worker C). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4/5/6/7/8 (checked against their READMEs;
the Step-20 suggestions hidden-subcommands/flag-alias/
requires-cycles/derive/styled-narrow were already round 8,
so round 9 takes the untouched surface instead):

- `idxempty` — explicit positional `index()` declared out of
  order (complete set; gaps/duplicates are upstream
  debug-assert misuse and the Pirbaba side asserts too), one
  implicit index among explicit ones, required first/second,
  `last(true)` tail, empty-long forms (`--=x`, `--=`, `-=`),
  empty values, non-empty-string parser, empty possible
  value (help list, spec list, missing-value tip).
- `hidesub` — hidden subcommands (incl. nested, all-hidden
  parent) x hidden and visible aliases on a hidden
  subcommand x `infer_subcommands` x flag aliases on a
  hidden subcommand x suggestions x `subcommand_value_name`
  x author. English byte-compared; Bangla/Banglish locale
  sanity in `locale` mode.
- `envterm` — env x `value_terminator` / delimiter /
  `num_args` ranges (terminator and delimiter tokens inside
  env values), env on `last(true)` and `trailing_var_arg`
  positionals, `hide_env`, env flag, env matrix
  (valid/empty/invalid per var).
- `hintpath` — every `ValueHint` variant x PathBuf / OsString
  parsers x `hide_possible_values`; hints bite in dynamic
  completion, run mode byte-compares help/parse.
- `derive9` — derive-schema keys not in rounds 5–8: SetFalse
  field with default true, `Option<bool>` (`num_args 0..=1` +
  default_missing + require_equals), required Vec with
  delimiter + `num_args` range, SCREAMING_SNAKE_CASE rename
  (long `--OUTPUT_DIR`) + env + default, PathBuf field with
  default, flatten global env arg in a subcommand. Each
  subcommand carries its implicit PascalCase group
  (`multiple=true`, direct args) exactly as clap_derive emits.
- `ignerr` — `ignore_errors(true)` root (global setting,
  propagates into subcommands, root true wins over a
  subcommand false) x unknown / invalid / missing-required /
  conflicts, help+version under it, subcommand inheriting it.
- `customparse` — custom value validators with a custom
  message (Pirbaba `value_parser_custom_msg` fn(ptr,len)
  spelling, CL13) x env / invalid default / delimiter
  append / positional / subcommand positional.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 700 =
4900, widened from round 8's 4200), `locale` (hidesub +
idxempty sanity, Pirbaba-only extension, not
byte-compared, 2 trees x 300 = 600).

```sh
sh tools/fuzz-r9/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (release profile: the debug oracle panics on
deep-global debug asserts; path deps
`../../../clap-upstream` + its `clap_complete`, features
wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local
stub, same convention as fuzz-r4/r5/r6/r7/r8). The Pirbaba
side is built by run.sh from a minimal library copy
(`src/lib.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261227.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 20 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261227 run 4197/4200 exact, dyn 4900/4900,
locale 600/600; seed 777006 run 4199/4200, dyn 4900/4900,
locale 600/600. The remaining divergences are all
`ignerr` partial-parsing shapes (library residue, not
oracle quirk): an invalid-value pending keeps its stored
value in the Pirbaba matches where upstream leaves the
entry empty (`--port nv leaf --bogus`, `--port ov --opt
65536`), and a repeated missing-value option keeps its
empty entry where upstream drops it (`--req --req
--force firstval`, `strict --need --need`). Round-8
regression (seed 20261226) unchanged: run 4200/4200,
dyn 4200/4200, locale 600/600. In-binary cases 839/840
in a temp-dir build (830/830 in CI before, same single
local path-completer failure; 9 new assertions).

Library fixes this round: a command whose subcommands are
all hidden earns no `[COMMAND]` usage slot and no Commands
help section (`has_visible_subcommands`); `trailing_var_arg`
no longer implies `allow_hyphen_values` (a flag-like first
token is an unknown argument, capture starts at the first
positional value); `ignore_errors` propagates into
subcommands and an error inside one returns the collected
matches with the subcommand linked, env/defaults still
applied on the error path, and a missing-value pending no
longer beats help/version under it; `[default: ...]` is
only rendered for takes-value args (SetTrue/SetFalse/Count
defaults are implicit); the long-help possible-values list
renders the raw name (empty value = empty, padded; the
quoted `""` form is only spec/error lists) and a missing
value suggests `''` when an empty possible value exists;
the unknown-argument to-pass tip precedes the
subcommand-exists tip (similar-arg tip first); the
next-line-help boundary is strict (inline at exactly
taken + help width).

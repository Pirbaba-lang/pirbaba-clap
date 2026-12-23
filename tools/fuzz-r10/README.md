# Diff fuzz round 10 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 21 worker B). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4/5/6/7/8/9 (checked against their
READMEs):

- `misspos` — `allow_missing_positional` x variadic
  positional x required tail x flags/options interleaved
  x `--`, a setting-off required-variadic contrast
  subcommand and a required-variadic allow-missing one.
  Not exercised by rounds 4–9 (in-binary cases only).
- `multienv` — multicall x env: applet env flag/count/
  typed values, global env args, an env flag conflicting
  with a name arg, nested external host with a global env
  token, `propagate_version`, argv[0] basename dispatch
  incl. paths/unknown/empty/upper-case. Rounds 4/5/8
  multicall trees carried no env matrix.
- `derive10` — derive-schema widen past rounds 5–9: field
  aliases (visible/hidden long and short), hidden field,
  `hide_default_value` + `hide_env_values`, typed
  `num_args(0..=1)` + `require_equals` + default_missing
  with a default, `Vec<PathBuf>` `;` delimiter, ValueEnum
  `ignore_case` + alias, flatten global env arg with a
  default. Each subcommand carries its implicit PascalCase
  group (`multiple=true`, direct args) exactly as
  clap_derive emits.
- `tmplloccol` — help template (`{options}`/`{positionals}`/
  `{subcommands}` sections, subcommand template) x
  styled/colour matrix (Always/Auto/Never +
  NO_COLOR/CLICOLOR(_FORCE)/TERM) x `display_order` x
  help headings x `next_line_help` x env/default/
  possible-value suffixes. English byte-compared;
  Bangla/Banglish locale sanity in `locale` mode.
- `extglobconf` — external subcommands x global args x
  conflicts/requires (global vs global, subcommand arg vs
  global, nested external host whose global conflicts with
  a root global, `requires` on a global). Rounds 4/5
  external trees had globals but no conflict/requires web.
- `rangdelim` — `num_args` ranges x delimiters x
  `require_equals` x `default_values`/`default_missing`
  x typed and possible-value (`ignore_case`) delimiter
  lists x env on a ranged delimiter arg x append
  occurrences.
- `flagdyn` — subcommand flag aliases (visible/hidden long
  and short) x arg aliases x `infer_subcommands` /
  `infer_long_args` x styled/colour matrix x env global;
  dynamic mode aims completion words at the alias surface.
  English byte-compared; locale sanity in `locale` mode.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 800 =
5600, widened from round 9's 4900), `locale` (tmplloccol +
flagdyn sanity, Pirbaba-only extension, not byte-compared,
2 trees x 300 = 600).

```sh
sh tools/fuzz-r10/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (release profile: the debug oracle panics on
deep-global debug asserts; path deps
`../../../clap-upstream` + its `clap_complete`, features
wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local
stub, same convention as fuzz-r4–r9). The Pirbaba side is
built by run.sh from a minimal library copy (`src/lib.prr`
+ `src/clap/*.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261228.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 21 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261228 run 4200/4200 exact, dyn 5600/5600, locale
600/600; seed 777007 run 4200/4200, dyn 5600/5600, locale
600/600. No oracle-quirk or library residue in this round.
Regression 5123 re-run post-fix via `tools/fuzz-regress`
(release-profile reference): s12 static 4200/4200 (seed
20261221) + s13 dynamic 923/923 = 5123/5123. Round-9
regression (seed 20261227, run mode) unchanged at
4197/4200 (the known `ignerr` partial-parsing residue).
In-binary cases 860/861 in a temp-dir build (same single
local path-completer failure as round 9; 6 new assertions).

Library fixes this round (both `misspos`, found at
4195/4200 before the fix): `--` under
`allow_missing_positional` jumps straight to the last
positional upstream (the trailing-values branch), unless
the low-index-multiple reservation peek governs at the
second-to-last slot — the Pirbaba side assigned the
second-to-last positional instead (`pair -- y` filled
MID, TAIL missing; upstream fills TAIL, MID skipped);
and an excess post-`--` token under
`allow_missing_positional` is `cannot be used multiple
times` naming the last positional (upstream re-points at
it for every trailing token), ahead of the
subcommand-tip/unexpected-argument shapes. Two initially
drawn tree shapes were upstream debug-assert misuse and
were reshaped, not library-fixed: an optional variadic
positional before an optional/required last without
allow-missing, and a global arg conflicting with a
non-global arg (asserts in subcommands where the target
does not exist; the Pirbaba side asserts in all builds,
same convention as round 9).

# Diff fuzz round 7 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 18 worker C). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4/5/6:

- `helpsl` — HelpShort/HelpLong custom actions (punctuation
  shorts `-?`/`-!`) x styled/colour matrix
  (Always/Auto/Never + NO_COLOR/CLICOLOR(_FORCE)/TERM) x
  required/clusters/`=x`, auto help at root, disabled help
  flag/version in a subcommand. English byte-compared;
  Bangla/Banglish locale sanity in `locale` mode.
- `negdelim` — command-level `allow_negative_numbers` x
  delimiter `num_args` raw-token counting x typed values:
  arg-level false overridden by the command setting,
  subcommands explicitly on/off (no inheritance), negative
  positional runs before `--` (reservation peek).
- `termclear` — `value_terminator` cleared (`None` /
  `value_terminator_clear()`), replaced, and empty-string,
  x delimiter/`num_args`/interruption, positional terminator
  + required tail.
- `aliasvis` — visible/hidden long and short arg aliases,
  possible-value aliases (upstream `PossibleValue` has no
  visible form; Pirbaba `possible_value_visible_alias` is
  measured against upstream `alias`), visible/hidden
  subcommand aliases, styled alias spec, `infer_long_args`.
- `envgroup` — env x required/multiple(false)/conflicting/
  requiring groups, exclusive + env, `default_value_if` on
  an env flag, env matrix (valid/empty/invalid per var).
- `grpover` — groups x `overrides_with` x command-level
  `args_override_self` (propagates to subcommand) x repeat
  Set / exclusive / group conflicts.
- `derive7` — derive-schema shapes not in round 6:
  `#[group(required, multiple=false)]` inside a struct,
  `Option<Option<T>>`, `Vec<ValueEnum>` kebab + alias,
  flatten global + env, `arg_required_else_help` with
  subcommands, rename-all kebab fields. Each subcommand
  carries its implicit PascalCase group (`multiple=true`,
  direct args) exactly as clap_derive emits.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 500 =
3500, widened from round 6's 2800), `locale` (helpsl
sanity, Pirbaba-only extension, not byte-compared).

```sh
sh tools/fuzz-r7/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (release profile: the debug oracle panics on
deep-global debug asserts; path deps
`../../../clap-upstream` + its `clap_complete`, features
wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local
stub, same convention as fuzz-r4/r5/r6). The Pirbaba side
is built by run.sh from a minimal library copy
(`src/lib.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261225.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 18 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261225 run 4200/4200 exact, dyn 3500/3500,
locale 300/300; seed 777004 run 4200/4200, dyn
3500/3500, locale 300/300. Round-6 regression
(seed 20261224) unchanged: run 4186/4200 (14
oracle-quirk only), dyn 2800/2800. In-binary cases
664/664 (649 kept + 15 new).

Library fixes this round: reservation peek does not
treat `--` as a new argument when the multiple
positional allows negative numbers; dynamic completion
attached `--opt=val`/`-oval` never enters the
collecting state (option/subcommand candidates offered
even when num_min > 1 unmet); known digit short
(primary or alias) wins over negative-number
classification; overrides are applied before
env/defaults so an overridden flag re-gains its
implicit default entry.

# Diff fuzz round 11 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 22 worker A). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4–10 (checked against their READMEs):

- `deepglob` — 4-level nesting (root>alpha>beta>gamma>leaf)
  x a global declared at every level x global-global
  conflicts x leaf args conflicting/requiring globals from
  several levels x `propagate_version` x `infer_long_args`.
  Round 4 `deep4` had globals per level, no conflict web.
- `envchain` — env x conflict/requires web across levels:
  env flag vs env name (both global), `requires_all` over
  env args, `conflicts_with_all`, `required_unless_present_any`
  over env args, exclusive env, overrides env,
  `default_value_if` triggered by an env flag, required env
  arg in a subcommand, leaf env arg conflicting a global.
- `derive11` — derive-schema shapes past derive10:
  `num_args(2)` pair field, f64 env+default field, boolish
  field, Vec enum delimiter `ignore_case` + alias, required
  `multiple(false)` group with an env member plus
  `required_unless_present`/`requires` on the group,
  required Vec positional + `value_terminator` vec. Each
  subcommand carries its implicit PascalCase group
  (`multiple=true`, direct args) exactly as clap_derive emits.
- `loccol` — locale+colour combined rendering: help
  template sections x styled/colour matrix (Always/Auto/
  Never + NO_COLOR/CLICOLOR(_FORCE)/TERM) x headings (incl
  `next_help_heading`, positionals under a custom heading)
  x `display_order` x `next_line_help` x env/default/
  possible-value (hidden+alias) suffixes. English
  byte-compared; Bangla/Banglish + forced colour sanity in
  `locale` mode.
- `dynctx` — dynamic-completion context surface:
  subcommand flag aliases + arg aliases + infer + hidden
  arg/subcommand + value hints + possible values + env
  globals + external host. Dynamic mode aims mid-token,
  after-`--`, flag-alias and env-set cursors at it; run
  mode byte-compares parse.
- `uniwidth` — Unicode display width x narrow COLUMNS x
  styled x template: CJK/emoji/combining help text, unicode
  possible values + aliases, unicode value names, long
  unicode about wrapping. Not covered by rounds 4–10
  (robust unicode was argv/env malformation only).
- `grpchain` — groups x deep nesting x env: required
  `multiple(false)` group at root requiring an outside arg,
  arg conflicting a group, arg requiring a group, exclusive
  member, env members, nested subcommand groups with
  `required_unless_present` on a group.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 900 =
6300, widened from round 10's 5600; mid-token cursors,
words after the cursor index, `--` inside the completion
words, flag-alias cursors, tree env vars set during
completion), `locale` (loccol + dynctx sanity, Pirbaba-only
extension, not byte-compared, 2 trees x 300 = 600, colour
forced on half the cases).

```sh
sh tools/fuzz-r11/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (release profile: the debug oracle panics on
deep-global debug asserts; path deps
`../../../clap-upstream` + its `clap_complete`, features
wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local
stub, same convention as fuzz-r4–r10). The Pirbaba side is
built by run.sh from a minimal library copy (`src/lib.prr`
+ `src/clap/*.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor/target copies. Default seed 20261229.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 22 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261229 run 4200/4200 exact, dyn 6300/6300, locale
600/600; seed 777008 run 4200/4200, dyn 6300/6300, locale
600/600. No oracle-quirk or library residue in this round.
Regression re-run post-fix on the modified tree:
fuzz-regress s12 4200/4200 (seed 20261221) + s13dyn
923/923 = 5123/5123; round 10 seed 20261228 run
4200/4200, dyn 5600/5600, locale 600/600; in-binary cases
922/922 (+7 assertions this round); scripts/run_tests.sh
pass=186 fail=0; scripts/robustness.sh total=435
pass=435 fail=0.

Library fixes this round (found at 3981/4200 + 4199/4200 +
dyn 6299/6300 before the fixes):

- `grpchain`: an arg a required group requires spells in
  the ancestor usage prefix, smart usage and `help help`
  usage, not only root help usage (`demo --out <OUT>
  <--aa|--bb <B>> mid ...`); root usage already had it
  since round 5.
- `loccol`: a custom-heading help section interleaves its
  positionals with its options by `option_sort_key`
  upstream, not options-then-positionals-by-slot.
- `dynctx`: short flag-alias dispatch resolves a pending
  error first upstream (`--config -k hv` is the
  missing-value error); long flag-alias/bare dispatch
  defers it, so subcommand errors win there
  (`--config --compile hv` is build's unexpected `hv`).
- `envchain`: upstream `start_custom_arg` reacts the
  suggested arg into the matcher, so an `overrides_with`
  pair (either direction) drops the used arg from
  unknown-argument smart usage (`--force --other` usage is
  just `--over`; `--over --forc` is just `--force`).
- `dynctx` dynamic: upstream `find_subcommand` runs before
  the `is_escaped` check, so a subcommand word after `--`
  still descends in completion (escaped stays set: cursor
  completes subcommands/positionals, no options).

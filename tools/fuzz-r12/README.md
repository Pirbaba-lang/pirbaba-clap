# Diff fuzz round 12 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 23 worker C). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default. Families are combinations not
covered by rounds 4–11 (checked against their READMEs):

- `reqifchain` — value-conditional requirement web:
  `required_if_eq` (default value must not trigger),
  `required_if_eq_any`/`required_if_eq_all` over the same
  pairs, `requires_if(value)`, `requires_if(IsPresent)`,
  `requires_ifs` (incl. a `y=1` value), `required_if_eq`
  on an env `SetTrue` flag, a group target, globals with
  env, and a leaf `required_if_eq` on a global.
- `flatglob` — derive flatten shape x globals: a flattened
  Common struct (ranged env jobs, env label, `SetTrue` dry,
  `help_heading`) repeated at root/run/pack/leaf, implicit
  multiple groups per level, global count/config/format,
  a global declared in a subcommand, conflicts against
  globals at three levels.
- `delimeq` — `dont_delimit_trailing_values` x
  `require_equals` + `num_args(0..=2)` + delimiter +
  `Append` + possible values `ignore_case` +
  `default_missing_values` + env; ranged delimiter nums;
  `num_args(2)` delimiter pair; `num_args(0..)` delimiter
  with value terminator + `default_missing_value`;
  `use_value_delimiter` on/off; `last(true)` rest
  positional; delimiter positional in a subcommand.
- `multidyn` — `multicall` + `propagate_version` x
  dynamic completion: applets git (infer subcommands/long
  args, env globals, flag aliases, value hints), ls
  (env flag, possible values `ignore_case`, hidden arg),
  demo; argv0 pool incl. paths, `help`, empty, `git.exe`.
- `stylenarrow` — styles (all slots) + colour matrix x
  narrow widths: root `term_width(64)`, subcommand
  `max_term_width(44)` / `term_width(38)`,
  `next_help_heading`, `display_order`, `next_line_help`,
  hidden possible value, env/default hiding.
- `envbytes` — invalid-UTF-8 argv tokens and env values
  (lone/truncated/surrogate sequences, bad bytes inside
  `--opt=`/`-n`/delimiter values, control bytes) against
  name/mode/count/flag/ratio/tags/hyphen/positional/leaf
  required env token. The driver carries env values as
  bytes; run mode byte-compares the error paths.
- `flathelp12` — `flatten_help(true)` at root and nested
  (alpha), styles + colour, global with env/default/
  long_help, implicit groups, `display_order` sections,
  hidden subcommand. This family found `flatten_help`
  missing entirely on 0.27.0; Step 23 A implemented it
  (library API, not a compiler problem).

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 1000 =
7000, widened from round 11's 6300; multicall applet as
first word/argv0, invalid-UTF-8 cursors/words/env in
envbytes), `locale` (stylenarrow + flathelp12 sanity,
Pirbaba-only extension, not byte-compared, 2 trees x 300
= 600, colour forced on half the cases).

```sh
sh tools/fuzz-r12/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.13.1),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --release --offline` in this
directory (path deps `../../../clap-upstream` + its
`clap_complete`, features wrap_help/env/unicode/cargo/
color/derive + unstable-dynamic; `is_executable` patched
to the local stub, same convention as fuzz-r4–r11). The
Pirbaba side is built by run.sh from a minimal library
copy (`src/lib.prr` + `src/clap/*.prr` + `pirbaba.toml`)
in a temp dir. Default seed 20261230.

Step 23 result (Pirbaba compiler 0.13.1, release oracle):
seed 20261230 run 4200/4200 exact, dyn 7000/7000, locale
600/600; seed 777009 run 4200/4200, dyn 7000/7000, locale
600/600 — re-verified on the integrated Step 23 tree
(A's flatten_help, not this round's duplicate; one
narrow-COLUMNS flat-help section divergence at
integration fixed). No residue in this round.
Regression re-run on the integrated tree: fuzz-regress
5123/5123; round 11 re-run exact; in-binary cases
1115/1115 (+12 assertions this round); api-docs
names=752 missing=0. Measured trees/seeds only — not
universal parity.

Library fixes this round (found at run 391/420 + dyn
6993/7000 on the first small run, then 4194/4200 +
4199/4200 on the full seeds before the last fixes):

- `Command::flatten_help` was missing entirely
  (`.flatten_help(sotto)` = unknown name on 0.27.0).
  Step 23 A implemented it trilingually with
  `is_flatten_help_set` (full render slice); this round's
  duplicate implementation was dropped at integration in
  favour of A's, keeping only the unknown-long dots flag
  (ext 125) adapted to A's renderer.
- `reqifchain`: a propagated global's `requires_if`
  target is only validated at the declaring command;
  the debug-assert relation check panicked (rc 101) in
  a leaf where the target does not exist. Foreign
  (owner != current) args now skip relation asserts.
- `stylenarrow`: parent `term_width`/`max_term_width`
  wins over a subcommand's own at build/propagation
  (was fill-if-unset). Styles/colour/globals also
  propagate to undispatched subcommands at build, which
  flatten_help rendering reads.
- `envbytes` dynamic: invalid-UTF-8 bytes in a short
  cluster cursor are dropped from the candidate prefix
  (`-\xff` completes `-n`, not `-\u{fffd}n`); `--` while
  collecting an `allow_hyphen_values` arg still escapes
  in completion (clap_complete checks `is_escape` before
  `opt_allows_hyphen`, unlike the real parser).
- `envbytes`: an invalid-UTF-8 env value for a bool
  flag is lossy-converted upstream (`invalid value
  '<lossy>' for '--flag'` + possible values), not
  InvalidUtf8; other env parsers stay InvalidUtf8.
- `delimeq`: a bare token whose positional slot is
  `last(true)` (no `--` yet) is an unexpected argument,
  never an unrecognized subcommand, however similar to
  a subcommand name.
- `multidyn`: the subcommand-arg tip search includes
  `--help`/`--version` pseudo longs (incl.
  `propagate_version`), so `tip: 'git --version' exists`
  beats the similar real `--verbose`.

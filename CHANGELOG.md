# Changelog

## 0.30.0 — Step 25 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor). Signed
source-only in the hosted registry; prebuilt still
blocked (CL51). 1.0 verdict unchanged NOT_READY
(user's ruling). Output-byte changes below are
exactness fixes toward measured upstream clap 4.6.10
(minor per docs/RELEASE_1_0_GATES.md), each named.

- MISSING-21 API (A): the 21 shapes the Step 24 audit
  counted MISSING are implemented. ArgMatches
  `try_clear_id`/`try_get_occurrences`/`try_get_raw`/
  `try_get_raw_occurrences`/`try_remove_one`/
  `try_remove_many`/`try_remove_occurrences` in the
  tri-state try_* spelling (typed
  `try_remove_one_i64/u64/f64/bool/os` with -2
  downcast code, values kept on mismatch); Error
  `raw`/`format`/`with_cmd`/`apply` (formatter word,
  not generic `apply::<EF>` — custom formatters
  unspellable) + ordered context map (`context_count/
  at`, `get`, `insert_*`, `remove`, `CLAP_CTX_*`/
  `CLAP_CTXVAL_*` words) rendering byte-exact vs
  upstream Rich/Kind formatters on probed shapes for
  user-built errors; `PossibleValue` handle
  (new/help/hide/alias/aliases/get_name/get_help/
  is_hide_set/get_name_and_aliases/matches) with
  `Arg::possible_value_handle` attach and
  `Arg::get_possible_value_handle` read-back.
  Deviations named: unknown-id error kept in
  release-shaped builds where upstream returns
  Ok(None/false) (debug-only upstream); parse errors
  start with empty context (upstream populates it
  during parsing — insert/remove/apply on a parse
  error re-render lacks the parse-time entries);
  context rendering is plain text (no Styles/colour
  carried); Bangla vec-param forms absent (CL55).
  Audit: 378 = 289 DONE / 89 PARTIAL / 0 MISSING.
  api-docs names 936 -> 1055, missing=0. New
  compiler candidate CL55 (Bangla/English std type
  split blocks trilingual vec forms).
- Derive keys + residue (B): 28 new schema keys for
  the Step 24 builder additions (command
  `override_help`, `display_name`,
  `subcommand_negates_reqs`, `help_expected`,
  `next_line_help`, `hide_possible_values`,
  `dont_collapse_args_in_usage`,
  `allow_hyphen_values`, `trailing_var_arg`,
  `external_subcommand_value_parser` +
  `external_subcommand_possible_values`; arg
  `value_names`, `default_values_if(s)`,
  `short_alias`/`visible_short_alias` + bulk forms,
  `group`/`groups`, `raw`, `number_of_values`;
  group `arg`, `conflicts_with_all`,
  `requires_all`; `value_parser` spellings
  `string_parser`/`bool_parser`/`possible_values`).
  `defer`, `mut_subcommand(s)` (callbacks) and the
  `is_*_set` getters have no TOML form. Old schemas
  generate byte-identical output. Residue byte
  fixes: large-man section order (auto
  help/version/help-subcommand interleave at
  display_order 999 in synopsis/OPTIONS/
  SUBCOMMANDS); fish `-d` follows Option presence
  (bare subcommands lose `-d ''`, explicit
  `about("")`/`help("")` keep it; elvish empty
  descriptions likewise, PowerShell fallback kept);
  styled flatten+multicall applet lead space inside
  the literal span, subcommand_required applet's
  first child line takes no lead. Oracle probe:
  static 54/54 sections exact + helpsub 9/9,
  styled dynamic completion 120/120 exact.
- Fuzz round 14 (C): `tools/fuzz-r14`, 7 new
  families over the Step 24 API surface (overdisp/
  negreqs/mutsub14/defer14/valnames/extvp/
  globshape), run 4200/4200 exact on seeds
  20270101 and 777011, dynamic widened to 8400
  (8400/8400 seed 20270101; 8399/8400 seed 777011 —
  one upstream clap_complete unreachable panic
  itemised, not replicated), locale 600/600 both
  seeds. Regression 5123/5123 (s12 4200 + s13dyn
  923) and r13 4200/4200 hold. Library fixes:
  `subcommand_negates_reqs` usage shapes (prefix
  suppression, two-line usage, help usage line);
  `defer` expansion in help-subcommand walk,
  unknown-long tip search and completion prepare;
  command `next_line_help` reaching `help help`;
  external possible-values parser validation incl.
  empty-value `...` name and precedence over
  conflicts; pending below-minimum occurrence
  leaving smart usage; template
  `{name}`/`{bin}`/`{version}` term-width wrap;
  narrow next-line boundary for no-suffix args.
- Perf (D): large-man quadratic prefix/slot rescans
  removed (parent global scan + required-spelling
  once per parent; positional slot loops gated on a
  direct-word predicate), Arg extension zeroing
  loop removed (bump/mmap proof), `value_name`
  writes its one-element list directly, man
  bold/italic entries escape segment-wise without
  temp strings, `cl_ptr_cmp2` direct byte reads.
  Callgrind Ir: medium build -38.1%, parse -14.1%,
  error -26.8%, help -13.8%, bash -18.6%, man
  -44.0%; large man -89.6%, parse -13.3%, error
  -25.8%; few parse -14.0%. Dumps byte-identical
  24/24 vs pre-change; bench binary size delta 0 B.
- Integrated verification: in-binary 1282/1282
  (1198 kept, 0 changed, +58 A +11 B +15 C),
  run_tests pass=218 fail=0, robustness 781/781,
  api-docs 1055/0, zero tracked Python, package
  0.30.0 on Pirbaba 0.13.1. CL55 new;
  CL50-CL54 unchanged.

## 0.29.0 — Step 24 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY (user's
ruling).

- Residue (A): `mut_subcommand`/`mut_subcommands`
  trilingual in the Step 23 callback shape (exact-name
  lookup, singular moves to end keeping display order,
  replacement dispatches under the new name only,
  unknown name no-op vs upstream panic — documented
  deviation); derive `short`/`value_delimiter` now
  validate exactly one Unicode scalar (was byte
  length); flatten_help x multicall/man/completions
  measured vs clap 4.6.10 oracle, 64/64 probe
  sections byte-exact, zsh phantom help entry fixed.
- Fuzz round 13 (B): 7 new families, 4200/4200 exact
  both seeds, dynamic 7700/7700, locale 600/600;
  Count + explicit `num_args(0..=1)` +
  `require_equals` value-spec rendering/parsing and
  flatten x multicall error/help usage fixed.
  Regression 5123/5123 holds.
- Perf (C): sanitize ASCII fast path, jaro best-floor
  pruning, word compare/skip, roff plain-run memcpy.
  Callgrind Ir medium error -16.3%, help -17.7%,
  bash -9.2%, man -9.0%; few-opt parse +0.09%
  (predicate inlining tradeoff, documented).
  Dumps byte-identical 16/16 vs pre-change.
- API audit (D): upstream public surface counted
  378 = 277 DONE / 80 PARTIAL / 21 MISSING
  (docs/PARITY.md Step 24); library-fixable gaps
  closed (override_help, display_name,
  subcommand_negates_reqs, help_expected, defer,
  value_names, default_values_if(s), bulk aliases,
  is_*_set batches, ValueParser constructors, ...).
  api-docs names 752 -> 936, missing=0.
- Verification (integrated tree): in-binary
  1198/1198 (1115 kept + 83 new: A 25 + B 13 + D 45,
  0 changed), run_tests pass=197 fail=0, robustness
  781/781, fuzz r13 seed 20261231 run 4200/4200 +
  dyn 7700/7700 re-run integrated, zero tracked
  Python. Largest module entry.prr 158,404 B.
- New compiler problem CL54: `bool`/`string` reserved
  words block exact `ValueParser::bool`/`::string`
  names (workaround `_parser` suffix).
  CL50/CL51/CL52/CL53 unchanged.

## 0.28.0 — Step 23 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY (user's
ruling).

NAMED BREAKS (behaviour/output is API):
- `mut_arg(id)` now moves the arg to the end of the
  registration list (upstream remove+push); help
  order / declaration-order effects follow the move.
  `mut_group` (new) likewise moves the group to the
  end.
- `get_count` semantics: stored u8 count of a Count
  arg only — first stored value, CLI occurrences
  saturate at 255, default/env/default-missing
  validate `0..=255`; non-Count/group/unknown id
  returns the `-1` misuse sentinel (upstream
  panics). It is no longer a stored-values count;
  use `get_many_count` for that.
- `short('-')` and short aliases `'-'` (arg and
  subcommand) now debug-assert with upstream
  wording (exit 101); primary subcommand
  `short_flag('-')` and `short('=')` stay legal.
  With `debug_asserts(false)` the release shape is
  unchanged.
- Derive schema: `short = "-"` and a subcommand
  named/aliased `help` (unless the parent sets
  `disable_help_subcommand = true`) are now clean
  key-named schema errors instead of generating
  code that asserts/panics upstream-style.
Exactness breaks (toward measured upstream):
propagated-global relations assert only at the
declaring command; parent term_width/max_term_width
and Styles overwrite subcommand settings at build;
dynamic completion drops invalid-UTF8 short-cluster
bytes from the candidate prefix and `--` escapes
even under allow_hyphen_values; invalid-UTF8 env
value for a bool flag is lossy invalid-value, not
InvalidUtf8; bare token at a `last(true)` positional
is unexpected-argument, never unrecognized
subcommand; subcommand tip search includes
`--help`/`--version`; flatten_help error usage
nested `[COMMAND]...` only after unknown-long
suggestion search.

- **Deferred API (A)**: `flatten_help` full render
  slice (multiline usage declaration-order +
  recursive, per-subcommand sections display-order,
  globals excluded, custom headings, template
  `{all-args}`/`{subcommands}`, subcommand_required
  own-line drop, bin_name/propagate_version;
  byte-exact short+long vs clap 4.6.10 probe tree;
  not measured: flatten+multicall, real subcommand
  named `help`, man/completions effect), `_os`
  family completed (`env_os`,
  `default_missing_value_os`/`_values_os`,
  `default_value_if_os`/`_ifs_os`), `mut_args`/
  `mut_group` in Pirbaba callback shape
  `fn(songkhya) -> songkhya` (CL5 blocks upstream
  `FnMut(Arg) -> Arg`; unknown group id no-op vs
  upstream panic, documented), singular derive keys
  `required_if_eq`/`requires_if` + `flatten_help`/
  `env_os`/`default_missing_*_os` schema keys,
  `get_styles` + `Styles::plain`/`styled` + nine
  slot getters. Trilingual forms throughout.
  `mut_subcommand` still absent.
- **Perf (B)**: `cl_debug_assert_hash` safe cut
  (winning-dup recording instead of next-occurrence
  chains, relation checks gated, shared id/long
  table); callgrind Ir medium parse -15.26%,
  medium error -13.30%, large parse -15.54%;
  output dumps 10/10 identical.
- **Fuzz round 12 (C)** (`tools/fuzz-r12`, 7
  families: reqifchain/flatglob/delimeq/multidyn/
  stylenarrow/envbytes/flathelp12): 4200/4200
  exact both seeds, dynamic 7000/7000, locale
  600/600 on the integrated tree (A's flatten_help
  kept; C's duplicate dropped, its unknown-long
  dots flag adapted to A's renderer; one narrow-
  COLUMNS flat-help section divergence found at
  integration and fixed). Library fixes: global
  requires_if assert scope, parent
  term_width/styles propagation, dynamic
  invalid-UTF8 prefix + `--` escape, invalid-UTF8
  env bool lossy, last-positional bare token, tip
  search `--help`/`--version`. Regression
  5123/5123 and round 11 re-run exact (below).
- **Robustness (D)**: 763 -> 781 shapes;
  short('-') asserts, help-subcommand derive
  errors, cyclic requires oracle-measured legal,
  get_count rework, full-u64 derive bounds
  (bit-pattern emission, count defaults
  `0..=255`).
- Verification (integrated tree): in-binary
  1115/1115 (1002 kept + 113 new: A 44 + C 12 +
  D 57, 0 changed), run_tests pass=189 fail=0,
  robustness 781/781, api-docs 752/0, zero tracked
  Python. Largest module parse.prr 139,468 B.
- No new compiler problems (the missing
  `flatten_help` was a library API gap, now
  implemented — not a compiler problem).
  CL50/CL51/CL52/CL53 unchanged compiler-side.

## 0.27.0 — Step 22 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY.
Exactness breaks (output bytes are API): custom
help-heading sections interleave positionals by
option_sort_key; required-group requires target
spells in ancestor prefix/smart/help usage; short
flag-alias dispatch resolves a pending missing
value first (long flag-alias defers it); suggested
arg overrides drop the used arg from smart usage;
subcommand word after `--` still descends in
dynamic completion; plain-required conflicts/
overrides excuse no longer applies to
required_unless_*/required_if_eq* needs.

- **Fuzz round 11 (A)** (`tools/fuzz-r11`, 7 new
  families: deepglob/envchain/derive11/loccol/
  dynctx/uniwidth/grpchain): 4200/4200 exact,
  dynamic 6300/6300 (widened from 5600), locale
  600/600 on the integrated tree; regression
  5123/5123 + derive 759/759 + round 3 4200/4200
  re-run exact.
- **API gaps (B)**: hide_short_help/hide_long_help
  (+is_*_set), default_missing_values,
  use_value_delimiter, dont_delimit_trailing_values,
  required_if_eq/_any/_all, requires_if/
  requires_if_present/requires_ifs,
  overrides_with_all, subcommand_precedence_over_arg,
  disable_colored_help, ArgMatches args_present/
  is_valid_subcommand/remove_subcommand/
  remove_occurrences, introspection getters
  (before/after/long help, long_version,
  overridden_usage, subcommand_value_name,
  next_help_heading, color, default values,
  group is_required_set) with trilingual forms;
  derive schema keys for the above; list-key
  codegen undefined-helper bug fixed. Measured
  vs clap 4.6.10 + tested. get_styles still
  absent (shape undecided); design gates
  CL20/CL28/CL35/CL5/CL10 not faked.
- **Perf (C)**: declaration scans, direct word
  access, length gates, any_need early return;
  callgrind Ir medium parse -9.4% / error -17.7%,
  large parse -4.3% / error -20.2%; same-session
  best-of-3 vs real clap medium build 1.42x /
  parse 1.63x / error 1.27x / help 0.78x /
  fish 0.72x, large parse 1.25x / error 0.89x
  (VM-load noisy; Ir is the stable number).
  Bench binary 1,175,552 -> 1,216,512 B
  (integrated tree incl. new API surface).
- **Robustness (D)**: 435 -> 763 shapes
  (COLUMNS/colour-env matrix, COMPLETE
  adversarial, env/Unicode edges, derive-schema
  adversarial, tests/robust_fixture deep/wide
  trees); oracle 135/135 env/argv byte-exact,
  COMPLETE 114/116 (2 app-level only). Derive
  integer-overflow silent wrong codegen + trap
  fixed (out-of-i64 schema integers are now a
  clean key-named schema error; i64::MIN exact).
- Verification (integrated tree): in-binary
  1002/1002 (915 kept + 87 new, 0 changed),
  run_tests pass=186 fail=0, robustness 763/763,
  api-docs 687/0, zero tracked Python. Largest
  module parse.prr 136,651 B.
- Registry note: hosted-registry docs extraction
  reports symbols=0 for split packages (it scans
  only src/lib.prr) — registry-tooling residue,
  package itself verified by consumer smoke.
- No new compiler problems. CL50/CL51/CL52/CL53
  unchanged compiler-side.

## 0.26.0 — Step 21 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY.
Exactness breaks (output bytes are API): ignore_errors
partial-parsing now upstream-exact (invalid/repeat
entries removed or emptied as upstream react does);
empty-help trailing padding/indent upstream-exact;
`--` under allow_missing_positional jumps to the
last positional, excess post-`--` token is
cannot-be-used-multiple-times.

- **Residue (A)**: ignerr partial-parsing closed
  (fuzz r9 now 4200/4200 both seeds); empty-help
  padding/presence upstream-exact (28 probe shapes);
  Debug quoting full Rust escape table (917 ranges).
- **Fuzz round 10 (B)** (`tools/fuzz-r10`, 7 new
  families): 4200/4200 both seeds, dynamic
  5600/5600, locale 600/600; regression 5123/5123
  re-run. Fixes: allow_missing `--` jump + excess
  error shape.
- **Perf (C)**: inline 3-param push/set forms,
  handle-buf id copy (one alloc), ptr-eq/hash/jaro
  hot spots; callgrind Ir medium build -27.2%,
  parse -14.2%, error -12.3%; vs real clap medium
  build 1.77x / parse 2.00x / error 1.50x /
  help 0.65x / fish 0.64x, large error 0.96x;
  dumps byte-identical 10/10. Bench binary larger
  (inline growth).
- Verification (integrated tree): in-binary
  915/915 (855 kept + 60 new), run_tests
  pass=186 fail=0, robustness 435/435,
  api-docs 592/0, zero tracked Python.
- Registry note: hosted-registry docs extraction
  reports symbols=0 for split packages (it scans
  only src/lib.prr) — registry-tooling residue,
  package itself verified by consumer smoke.
- No new compiler problems. CL50/CL51/CL52/CL53
  unchanged compiler-side.

## 0.25.0 — Step 20 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY.

- **CL52 structural split (A)**: single 991,197 B
  `src/lib.prr` split into `src/clap/*.prr` modules
  (core/builder/render/matches/parse/asserts/entry/
  man/completions/dynamic/macros; largest parse.prr
  122,453 B, ~926 KB headroom to the ~1 MiB cap)
  spliced by a 3,088 B `src/lib.prr` in original
  source order. Consumer-transparent: `byabohar
  clap;` unchanged, rebuilt demo/cases binaries
  byte-identical to pre-split. Named widening:
  handle structs' `st` field is no longer `gopon`
  (Pirbaba field privacy is per-file with no
  pub(crate) form, CL53) — additive only, treat
  `st` as internal.
- **Residue (B)**: all-subcommands-hidden root no
  longer shows `[COMMAND]` usage slot or Commands
  section (template `{subcommands}` ungated,
  upstream-style); args_conflicts error usage and
  missing-subcommand list upstream-exact;
  ordering-assert Debug quoting widened.
- **Fuzz round 9 (C)** (`tools/fuzz-r9`, 7 new
  families): 4197/4200 + 4199/4200 two seeds
  (remaining ignerr partial-parsing residue,
  itemised), dynamic 4900/4900, locale 600/600.
  Fixes: trailing_var_arg hyphen, ignore_errors
  propagation, flag-action default display,
  empty possible-value rendering, tip order,
  next-line-help boundary.
- **Perf (D)**: assert/finish/jaro/hash hot spots;
  callgrind Ir medium parse -15.3%, error -10.1%;
  same-session A/B parse -11..-21%, error
  -4..-22% vs before; dumps byte-identical.
- **Named breaks** (upstream-exact): hidden-only
  usage/section, missing-subcommand list contents,
  trailing_var_arg flag-like first token is unknown
  arg, ignore_errors subcommand propagation,
  `[default: …]` hidden for flag actions, `st`
  field visibility widening (above).
- In-binary 855/855 (830 kept + 25 new),
  run_tests pass=186 fail=0, robustness 435/435,
  api-docs names=592 missing=0, zero tracked
  Python.

## 0.24.0 — Step 19 (2026-12-23)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). 1.0 verdict unchanged NOT_READY.

- **Partials (A)**: dynamic flag-alias candidates
  probed byte-exact 281/281 (no lib change needed);
  man pages use plain name chains.
- **Residue (B)**: requires-cycle usage order, empty
  long, `=`/space locked, multi-char short/delimiter
  (new trilingual `value_delimiter_akkhor`,
  `get_value_delimiter`, `get_index`), `index(0)`,
  fish depth truncation.
- **Perf (C)**: inline alloc fast path etc; medium
  build 2.36x -> 1.94x, parse 2.73x -> 2.37x, error
  1.87x -> 1.70x, help 0.73x -> 0.69x (same-session
  A/B vs real clap); dumps byte-identical.
- **Fuzz round 8 (D)** (`tools/fuzz-r8`, 7 families):
  4200/4200, dynamic 4200/4200, locale 600/600.
- **Named breaks** (upstream-exact, behaviour/output
  change vs 0.23.0): man title/NAME/synopsis/filename
  no longer leak usage braces; `Man` source is
  `{name} {version}`; `build()`/`Man::new` assign
  bin/display name chains; `get_bin_name`/
  `get_display_name` return plain chains; empty
  `long("")` is set-but-empty (help ` -- <x>`, parse
  `--=v`), empty `long_flag("")` dispatches;
  `index(0)` explicit-zero asserts/help; short and
  value_delimiter string spellings take the first
  char / full UTF-8 sequence; env-present overrides
  conflict instead of removing; missing-required
  excuse/order follow upstream unrolled sequence;
  `--` terminator precedence; nested globals.
- In-binary 830/830 (730 kept + 100 new: A 25, B 62,
  D 13), run_tests pass=186 fail=0, robustness
  435/435, api-docs names=592 missing=0, zero
  tracked Python. New compiler problem CL52
  (1 MB module source cap; see PIRBABA_PROBLEMS).
## 0.23.0 — Step 18 remainder (2026-12-22)

Requires Pirbaba >= 0.13.1 (unchanged floor; v0.13.1
still latest at release check). Signed source-only
in the hosted registry; prebuilt still blocked
(CL51). Deviation closure shipped. 1.0 verdict
unchanged NOT_READY.

- **Deviation closure**: allow_negative propagation
  is a once-per-command build mark (upstream-exact
  build entries; new trilingual `Command::build`),
  debug assert bodies are upstream-verbatim
  (prefix/FORMAT/101 shape retained), subcommand
  short/long flag aliases implemented trilingually
  (help left column, alias spec order,
  `{name|--long|-short}` usage, dispatch, duplicate
  asserts), Commands-section about falls back to
  long_about.
- **Named breaks** (upstream-exact, behaviour/output
  change vs 0.22.0): enabling allow_negative or
  adding an arg after a build gains no propagation;
  switching the command off after propagation leaves
  args on; assert message bodies changed to upstream
  wording; required+default, exclusive+required and
  long alias starting with `-` no longer assert;
  help/usage/dispatch now honour subcommand flag
  aliases; Commands about falls back to long_about.
- In-binary 730/730 (682 kept + 5 changed + 43 new),
  api-docs 583/0. No new compiler problem
  (CL52+: none).

## 0.22.0 — Step 18 (2026-12-22)

Requires Pirbaba >= 0.13.1 (unchanged floor). Signed
source-only in the hosted registry; prebuilt still
blocked (CL51). Deviation-closure slice flag-blocked,
no diff. 1.0 verdict unchanged NOT_READY.

- **Perf** (Step 18 bench shape, vs real clap): mmap
  bump/arena chunks (no boraddo zeroing), hash
  finalizer, entries-sized presence table, finish
  phase gates, inlined ext fast path, id/long dup
  sharing. Medium build 4.84x -> 2.88x, parse 5.53x ->
  2.46x, error 2.91x -> 1.79x, help 0.88x -> 0.63x;
  large build 1.67x -> 0.92x, parse 3.52x -> 1.46x,
  error 2.45x -> 1.38x, help 0.81x -> 0.61x.
  Byte-identical dumps.
- **Fuzz round 7** (`tools/fuzz-r7`): 4200/4200 exact
  both seeds, dynamic 3500/3500, locale 300/300;
  round 6 4186/4200 unchanged. Fixes: reservation
  peek `--` with negative positionals, dynamic
  attached-value collecting, known digit shorts,
  overrides before defaults.
- **Robustness widened** 369 -> 435 cases, oracle
  51/51 byte-exact: deep-subcommand exponential
  global propagation fixed (depth 10000 completes),
  group-requires cycles, group self-conflict, builder
  assert widening, template empty/unterminated,
  lossy UTF-8 echo, ANSI/control stripping, empty
  possible-value display, derive schema lookup
  quadratic fixed. Named exactness breaks: empty
  arg id now parses (upstream), empty/unterminated
  help template renders `"\n"`, control chars stripped
  from rendered text when colour off.
- In-binary 687/687 (649 kept + 15 fuzz + 23
  robustness), run_tests pass=186, api-docs 508/0,
  zero Python. No new compiler problem (CL52+: none).

## 0.21.0 — Step 17 (2026-12-22)

**Named break: requires Pirbaba >= 0.13.1.** 0.20.0 is
the last 0.13.0-compatible release; 0.13.0 miscompiles
inline `shorashori` accessors (CL49, fixed in 0.13.1,
inline restored). Signed source-only in the hosted
registry; prebuilt still blocked (CL40 partial, CL51).
1.0 verdict unchanged NOT_READY.

- **API gaps closed** (trilingual, oracle-verified):
  HelpShort/HelpLong actions, command-level
  `allow_negative_numbers`, subcommand alias segment
  styling, delimiter raw-token `num_args` counts,
  `value_terminator_clear()`, required-positional
  ordering assert.
- **Fuzz round 6** (`tools/fuzz-r6`): 4186/4200 exact
  (14 dump-oracle), dynamic 2800/2800. Fixes:
  args_conflicts_with_subcommands required negation,
  zero-value occurrences, hyphen-positional unknown-flag
  values, dynamic hidden-alias walk, nested
  missing-subcommand naming.
- **CL verify on 0.13.1**: CL49/CL30/CL44/CL45/CL48
  fixed; CL32 still broken (f64 vec truncation, CL50
  workaround now uncompilable); CL38/CL47 partial;
  CL20/CL28/CL35/CL5/CL10 design gates unchanged.
- **Perf**: inline restore measured 0.71–0.84× of
  workaround cost (build/parse/error/help/fish).

## 0.20.0 — Pirbaba 0.13 re-pin (2026-12-22)

**Named break: requires Pirbaba >= 0.13.** 0.19.0 is
the last 0.12-compatible release. Pirbaba 0.13.0
interim release (checksum-verified tarball) adopted;
CI floor 0.12 -> 0.13. Signed in the hosted registry
with the project Ed25519 key. No public name
removed/renamed, no signature change, no new impl
methods (415 = 415). 1.0 verdict unchanged NOT_READY.

- **CL49 (new, 0.13.0 regression)**: `shorashori`
  (inline) word accessors miscompile on released
  0.13.0 — pristine 0.19.0 lost required/action
  builder writes and read garbage ranged bounds.
  Workaround: nine accessors non-inline + local
  parameter copies in `cl_aw/cl_cw/cl_awset/cl_cwset`.
  Byte-identical behaviour restored (below). Logged
  in docs/PIRBABA_PROBLEMS.md for the creator chat;
  restore inline only on a released compiler that
  passes the repro. Perf cost not yet measured.
- **Adopted public APIs**: `cl_exit` ->
  `prokriya_ber_hao` (process_exit, CL42);
  `cl_env_nao` -> `poribesh_nao_thikana`,
  `cl_overlay_achhe` ->
  `poribesh_stor_obostha_thikana` (CL16/CL39).
- **Verified fixed on 0.13.0 by repro**: CL36 method
  cap 512 -> 4096 (consumer headroom ~3627 lean),
  CL39 env cache (200 lookups: 200 environ opens ->
  1), CL42, CL43 vendor auto-refresh, CL46 gettid
  (9000 -> 1). CL41/CL37 partial (see
  docs/REPIN_0_13.md).
- **Not verified** (execution-risk flag stopped the
  repro workers; go-ahead returned, not routed
  around): CL30/CL32/CL38/CL44/CL45/CL47/CL48,
  CL40 prebuilt publish retry, CL20/CL28/CL35/CL5/
  CL10 design gates. Defensive zeroing stays;
  source-only publish as before; no native derive /
  literal `arg!` / zero-arg `command!()` faked.
- **Verification on Pirbaba 0.13.0**: in-binary
  568/568 (kept 568, changed 0, new 0), run_tests
  pass=186 fail=0, robustness 369/369, API-docs
  names=482 missing=0, zero tracked Python, fuzz
  regression 5123/5123 (s12 4200 + s13dyn 923),
  derive 759/759, fuzz round 5 4009/4200 (191
  dump-oracle, same as 0.12.0), dynamic 2100/2100,
  locale 300/300, fuzz round 4 4177/4200 (23
  dump-oracle, same as 0.12.0), r4 dynamic
  1200/1200. Measured trees/seeds only.
- Derive tool version tracks the package (0.20.0).

## 0.19.0 — Step 16 (2026-12-22)

**0.19.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start and before push — unreleased; nothing built on
unreleased main). Requires Pirbaba >= 0.12. Signed in
the hosted registry with the project Ed25519 key.
All Step 16 directions landed: A residue, B fuzz
round 5, C fish perf, D segment-wrap follow-up.
No public name removed/renamed, no signature change,
no new impl methods (415 = 415, CL36 headroom
unchanged); new surface is free functions only
(API names 470 -> 482). 1.0 verdict unchanged
NOT_READY (docs/RELEASE_1_0_GATES.md). No new
compiler/std problems (CL49+: none).

- **Added (free functions, trilingual aliases)**:
  `clap_command_allow_missing_positional`,
  `clap_arg_value_terminator`,
  `clap_command_args_override_self` (+ getters) —
  upstream Command/Arg surface with no method form
  while CL36 stands.
- **BREAKING (named, exactness)**: behaviour moves
  toward measured upstream clap 4.6.10. (1)
  Two-positional reservation (`low_index_mults`): a
  multiple positional before the last reserves the
  last slot; `cl_pos_advance` no longer advances past
  a multiple positional (num_args(2) multi + last
  excess is WrongNumberOfValues). (2) Interrupted
  positional runs are num_args-verified when another
  arg reacts; variadic Set resumed after interruption
  conflicts; an open allow_hyphen run captures known
  flags/help/`--` as values. (3) Env/default values
  for flag actions use the implicit parser (Count
  ranged 0..=255, SetTrue/SetFalse strict bool — raw
  values were accepted); Count error name
  `--verbose...`; [OPTIONS] tag and error footer
  honour custom help/version flags; a required
  group's `requires` arg is required in usage +
  missing list; args_override_self wins over an
  overrides list; missing-list order is
  requires-derived first. (4) Colour-off help suffix
  segment wrapping is upstream-exact (trailing
  spaces, blank segment lines at COLUMNS=0,
  long-help spec blocks wrap as one string).
- **Perf**: fish completion generation fish-only
  collect + prefix reuse + presize: medium 1.02x ->
  0.80x, large 1.56x -> 0.84x vs real clap; every
  shell <1x on both bench trees; output
  byte-identical (15/15 dump cmp). Memory: fish
  presize retains caller `out` capacity (documented).
- **Fuzz**: round 5 persisted (`tools/fuzz-r5`, 7
  families x 600 incl. rebuilt lost Step-14 derive
  shapes) seed 20261223 **4009/4200 exact**
  (remaining 191 dump-oracle quirk), seed 777002
  4029/4200, dynamic **2100/2100**, locale 300/300;
  round 4 4177/4200 unchanged; regression
  5123/5123, derive 759/759, round 3 4200/4200.
  Measured trees/seeds only.
- **Merged verification**: in-binary **568/568**
  (+33 A, +10 B, +8 D over 0.18.0's 517, 0 changed),
  run_tests pass=186 fail=0, robustness 369/369,
  api-docs names=482 missing=0, zero tracked Python.
- **Residue (itemised)**: dump-oracle quirk;
  delimiter interrupted-run count; value-terminator
  clearing; required-positional ordering assert;
  subcommand alias spec segment styling; per-arg-only
  allow_negative_numbers, no HelpLong/HelpShort
  actions. Compiler gates (CL36 hard, CL40, CL30,
  CL20/CL28/CL35, CL39, CL41-CL48) and user gates
  (scope fork + ruling, seed backup, PC
  hosted-fetch, real-machine verdict) remain.
- Derive tool version tracks the package (0.19.0).

## 0.18.0 — Step 15 residue (2026-12-22)

**0.18.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start and before push — unreleased; nothing built on
unreleased main). Requires Pirbaba >= 0.12. Signed in
the hosted registry with the project Ed25519 key.
Worker A residue (flag-blocked at Step 15) landed on
the user's go-ahead, plus adjacent slice B. No public
name removed/renamed, no signature change, no new
impl methods (415 = 415, CL36 headroom unchanged).
1.0 verdict unchanged NOT_READY
(docs/RELEASE_1_0_GATES.md). No new compiler/std
problems (CL49+: none).

- **BREAKING (named, exactness)**: output/behaviour
  moves toward measured upstream clap 4.6.10; snapshot
  consumers will see diffs. (1) Usage / smart-usage /
  missing-required positional spelling is upstream
  `render_arg_val`: num_args(2) spells `<REQ> <REQ>`
  (was `<REQ>...`), a required Vec spells `<REQ>...`
  in the missing list, `last(true)` num_args 0..=2
  spells `[-- [REQ]...]`, help-usage lines include
  required positionals (`Usage: demo <FILE> help
  [COMMAND]...`). (2) An Append positional with
  num_args(1) now accepts excess values, reacting per
  value (was unknown-argument); num_args(2) excess is
  WrongNumberOfValues with per-occurrence validation.
  (3) Implicit-group / derive-Vec positional runs
  record one occurrence + group entry per run (was
  per value), per upstream `is_multiple_values_set`.
  (4) `COLUMNS=0` is a real width (word per line; was
  a documented no-wrap deviation); explicit
  `term_width(0)` still means no wrap. Narrow-terminal
  help wrapping is upstream-exact in the measured
  family: commands-section next-line wrap, auto-version
  / long-suffix / template about/author/before/after
  texts wrap, `help help` (tmpl3) wraps, styled
  segments wrap without breaking style spans.
- **Fuzz**: round 4 **4177/4200 exact** (was 4119;
  remaining 23 are the upstream dump-oracle quirk —
  subcommand-defined globals unreadable at ancestors
  via public API — including the 5 still classified
  narrow), dynamic **1200/1200**, locale **300/300**.
  Persisted regression runners `tools/fuzz-regress`
  (Steps 12/13/14, previously scratch-only): s12
  4200/4200 + s13 dynamic 923/923 = **5123/5123**,
  derive **759/759** (stale d2 fixture aligned to the
  Step 14 derive rule vec+last = num_args_min(1);
  B's usage spelling had exposed it), round 3
  4200/4200 on fresh seed 777001 and on runner-default
  seed 333332 (tmpl3 divergence fixed). Static diff
  harness 90/90 grand diff 0, dynamic 372/372; the
  harness now builds outside the repo tree (in-repo
  cargo `target/` broke `pirbaba fetch`).
- **Merged verification**: in-binary **517/517**
  (+11 A1, +10 A2, +22 B over 0.17.0's
  474), run_tests pass=186 fail=0, robustness
  369/369, api-docs names=470 missing=0, zero tracked
  Python.
- **Residue (itemised, not hidden)**: fuzz-r4
  dump-oracle 23 (oracle limit, not a library diff);
  two-positional reservation (`low_index_mults`)
  shape; interrupted-react verification incomplete.
  Compiler gates (CL36 hard, CL40, CL30, CL20/CL28/
  CL35, CL39, CL41–CL48) and user gates (scope fork +
  ruling, seed backup, PC hosted-fetch, real-machine
  verdict) remain.
- Derive tool version tracks the package (0.18.0).

## 0.17.0 — Step 15 (2026-12-22)

**0.17.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start and before push — unreleased; nothing built on
unreleased main). Three slices landed (B buf shrink,
C fuzz round 4, D elvish/powershell/help perf); worker
A exactness residue was flag-blocked and did not land
(see docs/PARITY.md Step 15 movement).

- **BREAKING (named)**: help-template tag algorithm is
  now upstream-exact. `{long_about}` is NOT an upstream
  tag and stays literal (was expanded); `{{` segments
  and unterminated-brace tails follow upstream (a part
  with no `}` is dropped whole); `{about-section}` /
  `{author-section}` now expand; a trailing newline is
  ensured. Migration: use `{about}` / `{about-with-newline}`
  (long-aware) or `{about-section}` instead of
  `{long_about}`. No other breaking change in 0.17.0:
  no public name removed/renamed, no signature change,
  no new impl methods (415 = 415, CL36 headroom
  unchanged).
- **Builder-cost perf (B)**: Arg/Command buffers shrunk
  from a flat 112 words (896 B) to an 80-word core
  (640 B) plus a lazily allocated extension for rare
  fields; a typical Arg/Command never allocates the
  extension. Bench (rebuild-per-iteration, CPU best-of-5,
  same-session interleaved vs real clap 4.6.10): medium
  build 2.48x -> 2.00x, parse 3.38x -> 2.92x, help
  2.21x -> 2.04x; large build 2.39x -> 2.00x, parse
  2.84x -> 2.57x, help 1.84x -> 1.77x; error flat.
  Output byte-identical; debug asserts still fire.
  Memory: typical handle 640 B resident (was 896 B);
  rare-field handles pay core + extension (Arg
  640+264 B, Command 640+248 B); extensions are
  permanent bump allocations (survive arena reset;
  epoch-built rare-field handles leak theirs across
  resets).
- **Fuzz round 4 exactness (C)**: new seeded harness
  `tools/fuzz-r4` (7 trees: external_subcommand /
  multicall / vec-positional derive shapes, styled/colour,
  template+locale, 4-level nesting, display_order >=999).
  4119/4200 exact (remainder: narrow COLUMNS<40 56,
  known-A vec occurrence 7, dump-oracle quirk 18),
  dynamic 1200/1200, robustness widening 1357/1400
  byte-exact with no crash/hang, locale sanity 300/300.
  Fixes: possible-value names literal-styled,
  args_conflicts two-line usage + conflict precedence,
  display_order 999 help/version/help-sub interleaving,
  section-global next_line_help, external-subcommand
  name UTF-8 validation. +11 in-binary assertions
  (474/474).
- **Elvish/PowerShell/help perf (D)**: byte-identical
  output (help-large pre-existing ordering hash diff
  preserved); vs real clap elvish large 1.79x -> 0.66x,
  powershell large 1.50x -> 0.70x, help medium
  1.63x -> 0.59x, help large 1.64x -> 0.44x.
- Merged verification: run_tests pass=186 fail=0,
  robustness 369/369, api-docs names=470 missing=0,
  static diff harness 90/90 grand diff 0, zero tracked
  Python. Step 12 regression runners not persisted, not
  re-run (5123/5123 stands from Step 14).
- Derive tool version tracks the package (0.17.0).
- 1.0 verdict unchanged NOT_READY
  (docs/RELEASE_1_0_GATES.md).

## 0.16.0 — Step 14 remainder (2026-12-22)

User go-ahead in plain words for the three
flag-blocked Step 14 slices (builder / fish / schema
scratch clones, build/test/bench/git-diff).
**0.16.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start and before push — unreleased; nothing built on
unreleased main). Requires Pirbaba >= 0.12. Signed in
the hosted registry with the project Ed25519 key.
1.0 verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md). No new compiler/std
problems (CL49+ none).

- **Builder-cost perf**: fresh-page faults from the
  leak bump allocator were dominant. MADV_POPULATE_WRITE
  pre-faulting on fresh bump/arena chunks (best-effort,
  failure ignored), conditional debug-assert scratch,
  short byte tables only when byte-range shorts exist,
  index-from-assert transform without re-hashing,
  bump chunk growth 64→256 KiB ceiling. Bench
  (rebuild-per-iteration, CPU best-of-5, medium =
  60 opts + 10 subs, large = 1000 opts + 300 subs):
  medium build 3.39x→1.92x, parse 5.50x→2.78x,
  error 3.09x→1.82x, help 2.30x→2.07x vs real clap;
  large build 4.00x→2.25x, parse 4.60x→2.53x,
  error 3.35x→2.15x, help 1.87x→1.63x. Output
  byte-identical; debug asserts still fire. Memory:
  pre-faulted chunk tail resident (≤256 KiB).
  Arg/Command buffer shrink measured as the next
  bound, not done (own slice).
- **Fish completion perf**: per-node prefix cache
  (was recomputed per line), zsh path raw-buffer join,
  dead canon collect dropped for fish, per-node
  positional scan hoisted, escape plain-run memcpy.
  Generation-only bench (medium 50 opts/30 subs,
  large 200 opts/300 subs): fish large
  11.86→2.56 ms/it (7.30x→1.58x real clap), fish
  medium 4.05x→1.16x; every shell faster both trees
  (large bash 0.74x→0.51x, zsh 1.00x→0.59x,
  elvish 2.70x→1.85x, powershell 2.21x→1.57x).
  All-shell output byte-identical before/after.
  Fish is no longer the worst shell.
- **Schema completeness**: `external_subcommand`
  and `multicall` keys (root + subcommand, validation
  errors line+key, no output on bad schema;
  external capture via synthetic `external_args`
  field), `vec = true` implies append (bare vec is
  positional, `num_args_min(1)`; explicit
  `action = "append"` still accepted). Old schemas
  generate byte-identical output (verified, example
  drift green). Derive fuzz: regression 800/800,
  new shapes 2113/2400 — all 287 non-exact traced
  to three pre-existing library divergences
  (implicit-group per-value vs per-occurrence
  recording, required-vec `<REQ>` vs `<REQ>...`,
  help-usage omits required positional), reproduced
  with old explicit schemas, not schema-introduced.
- Derive tool version tracks the package (0.16.0).

Breaking: none for existing schemas or builder API
(byte-identical output proven on bench/example
trees). New-key-only: `external_args` is a reserved
id inside external commands; multicall combination
validation errors.

## 0.15.0 — Step 14 (2026-12-22)

User ordered "Step 14 sob chalao" (all directions).
**0.15.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start, mid-step and before push — unreleased; nothing
built on unreleased main). Requires Pirbaba >= 0.12.
Signed in the hosted registry with the project Ed25519
key. 1.0 verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md).

Three slices were execution-risk flag-blocked on their
scratch clones before any edit/bench and did **not**
land; they were not routed around. Exact go-aheads
that would unblock them:

> Step 14A builder scratch clone ~/workspace/s14-scratch/a-builder niye kaj chalao — repo/scratch build, test, bench, git diff sob chalao.
> Step 14 B fish: scratch clone ~/workspace/s14-scratch/b-fish build, test, bench chalao — flag holeo go ahead.
> Step 14 worker C scratch clone ~/workspace/s14-scratch/c-schema te build, test, run ar git command chalate paro, external_subcommand/multicall schema ar Vec positional inference implement koro.

Breaking (named, pre-1.0 minor; exactness fixes toward
upstream clap 4.6.10 — output bytes change toward
upstream):
- help_template: full tag semantics — `{usage}` is the
  bare usage (was `Usage: ...`; use `{usage-heading}`
  for the heading), `{about}`/`{about-with-newline}`
  long-aware, `{author-with-newline}`,
  `{before-help}`/`{after-help}` with long variants and
  exact blank lines, bare `{options}`/`{positionals}`/
  `{subcommands}` (options incl. custom-heading args),
  `{all-args}` includes Commands, `{name}`/`{bin}`
  hyphenated chains, `{tab}`, unknown tags literal,
  `{{bin}}` -> `demo}` brace rules.
- Colour Auto env rules: non-empty `NO_COLOR` disables
  and beats force; else non-empty `CLICOLOR_FORCE`
  (even `"0"`) forces when piped; else tty unless
  `CLICOLOR=0`/`TERM=dumb`.
- Styles: partial `Styles` keeps styled defaults for
  unset slots; new `context`/`context_value` slots
  (methods + `CLAP_STYLE_CONTEXT`/
  `CLAP_STYLE_CONTEXT_VALUE` constants) style
  help-suffix labels/values (`[env:`, `[default:`,
  `[alias:`, `[possible values:`). Method additions
  are breaking-adjacent while CL36 stands.
- Help: ANSI-aware width/wrap, Commands-section help
  entry wraps, narrow-terminal next-line help switch
  (help_col > 40% width and longest help overflows),
  help-subcommand usage as one literal span +
  placeholder-styled `[COMMAND]...`.
- Global merge order: subcommand-declared globals
  propagate before the parent's own in matches ids.
- Derive tool version now tracks the package (0.15.0).

- **A builder perf**: BLOCKED (flag, above). Step 13
  ratios stand: medium error 5.00x, large error 3.84x
  vs real clap, builder-bound.
- **B fish perf**: BLOCKED (flag, above). Fish large
  10.70 vs Rust 2.40 ms/it stands; read-only hypothesis
  in PARITY Step 14 movement.
- **C schema**: BLOCKED (flag, above).
  external_subcommand/multicall keys and Vec positional
  append inference still missing.
- **D fuzz widening round 3**: new shapes 3352/3600
  baseline -> **4200/4200 exact** (help_template webs,
  styles+colour, env+infer+alias, deep globals),
  derive nested+flatten **600/600**, fresh seed same;
  merged regression Step 12 **4200/4200** + dynamic
  **923/923** + derive **759/759**. Measured
  trees/seeds only.
- **E gates/docs**: evidence updated, NOT_READY.
- **F release**: in-binary 448 -> **463/463** (+15 new,
  1 changed expectation `{usage}`), shell pass=164
  local, robustness 369/369, API-docs names=470, zero
  Python. New problem candidate CL48 (out-param deref
  assignment segfault, observed in-library).

## 0.14.0 — Step 13 (2026-12-21/22)

User ordered "Step 13 sob chalao" (all directions).
**0.14.0 is the clap package version; the Pirbaba
compiler is still 0.12.0** (compiler 0.13 checked at
start, mid-step and before push — unreleased; nothing
built on unreleased main). Requires Pirbaba >= 0.12.
Signed in the hosted registry with the project Ed25519
key. 1.0 verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md). Also finished: clap 0.13.0
publish (staged in Step 12 remainder) is now live.

Breaking (named, pre-1.0 minor; exactness fixes toward
upstream clap 4.6.10 — output bytes change toward
upstream):
- Derive: `value_name` defaults to the uppercased id;
  implicit per-struct/subcommand/shared ArgGroups
  (upstream derive semantics, empty when flatten
  present); `last = true` is multi-value with
  `num_args 0..` default. Generated example
  regenerated; one stale test expectation updated
  (`<file>` -> `<FILE>`).
- Dynamic/AOT completions: PathCompleter ordering,
  explicit empty bin name used as-is, hidden
  args/subcommands included in all 5 shells, multicall
  root has no help/version flags in shells/man,
  bool/boolish possible values in bash/zsh/fish/man,
  bash positional possible values + hyphen
  `__subcmd__` segments, zsh optional-value `::`,
  conflict exclusion lists, positional cardinality,
  elvish/powershell context order, zsh option spec
  without explicit `value_name` spells `: :_default`
  (was `:<id>:_default`).
- Parse/render: `arg_required_else_help` counts
  explicit cli/env values (bare `--` does not defeat
  help); usage `[-- <NAME>...]` last form;
  `render_version` always `"{name} {ver}\n"` with
  long/short fallback; group `value_source` max-rank;
  count repeats add group entries; `render_long_help`
  forces long format; multicall render usage spells
  the command name.
- Thread state: colour/Styles/width/long-help and
  parse/completion scratch state no longer leak between
  Commands or threads (13 of 18 process globals
  removed). Stale state from a previous parse/render of
  a different Command no longer carries over;
  `arg_required_else_help` always short help,
  `render_version` always short.
- New free functions (additive): `clap_candidate_add_prefix`,
  `clap_arg_path_stdio`, `clap_arg_path_current_dir`.
- Derive tool version now tracks the package (0.14.0).

- **A publish**: clap 0.13.0 live (registry commit
  9673328, static check green, signature verified,
  consumer smoke); 0.14.0 signed + live the same way.
- **B f64**: correctly-rounded typed parse, 0 ULP on
  2442-case corpus vs Rust (before: exact 469/2442,
  median 3 ULP, max 19 ULP) + 234 adversarial exact.
- **C performance**: medium help 2.68x -> 1.58x, bash
  2.72x -> 1.32x, error 6.02x -> 5.00x, parse 1.85x ->
  1.55x; large help 2.38x -> 1.68x, bash 3.96x ->
  0.80x, error 4.07x -> 3.84x, parse 0.51x vs real
  clap (rebuild-per-iteration). Binary 802,816 B vs
  Rust 1,301,440 B.
- **D globals**: 13/18 removed; thread probe wrong
  help/error ~15% -> 0/10800. Arena + env/tty cache
  remain process-wide, documented.
- **E fuzz**: dynamic 923/923, derive trees 759/759,
  styled+locale sane 1134/1134; merged regression
  Step 12 harness 4200/4200 + dynamic 923/923.
- **F release**: in-binary 430 -> **448/448** (+18 f64,
  0 changed), shell pass=164, robustness 369/369,
  API-docs names=468, zero Python. No new compiler
  problems.

## 0.13.0 — Step 12 remainder (2026-12-21)

The three flag-blocked Step 12 slices, run on the user's
plain-words go-ahead naming exactly this work
(required-group usage, group-conflict, help suggestion,
multicall argv0, styled possible-value, f64 literal,
allow-hyphen, large-tree performance). **0.13.0 is the
clap package version; the Pirbaba compiler is still
0.12.0** (checked at start and before push; nothing built
on unreleased main). Requires Pirbaba >= 0.12. Signed in
the hosted registry with the project Ed25519 key. 1.0
verdict still NOT_READY (docs/RELEASE_1_0_GATES.md).

Breaking (named, pre-1.0 minor; exactness fixes toward
upstream clap 4.6.10 — output bytes change toward
upstream):
- Multicall: applet name is the argv0 path file stem
  (any extension stripped, `ls.foo`/`ls.`/`./ls/.` -> `ls`,
  `ls.tar.gz` -> `ls.tar`); stem parses as first root
  token under an empty bin name; no-stem argv0 (`""`, `/`,
  `.`, `..`) drops argv0 and the next token becomes the
  bin name; multicall root has no --help/--version flag
  or suggestion candidates; used Append positional spells
  `<PATH>...` in smart usage.
- Usage: `[OPTIONS]` only for a visible option neither
  required nor covered by a required group; too-many-
  values smart usage spells a resolved arg's non-required
  group as `<--name <NAME>>`.
- Group conflicts: group->group conflicts now error
  (subject = declaring-group member, before missing-
  required); conflict list ordering follows upstream.
- Suggestions: `help` is a suggestion candidate (except
  multicall root; empty-argv0 fallback root keeps it);
  remove-the-`--` tip names the typed token (alias /
  inferred prefix / `help`); `infer_subcommands` infers
  the help subcommand and treats excess bare tokens as
  unrecognized subcommands.
- Help: multiple defaults join with space
  (`[default: a b]`, was `[default: a, b]`); `help help`
  page styles `bin help` as one literal span and the
  `Arguments:` header.
- Styles: parent Styles propagate to subcommands;
  unexpected-value arg is literal-styled; double-dash tip
  slots (subcommand valid, `--` invalid); conflict list
  invalid-styled; values-required counts styled;
  placeholder segmentation in usage/help.
- f64: Rust literal semantics — case-insensitive
  `inf`/`infinity`/`nan` with sign, correct NaN sign bits,
  exponent saturation (`1e10001` -> inf), `-0` sign bit.
  `allow_negative_numbers` captures only upstream's
  negative-number shape (`-.5`, `-5x`, `-5e+3` no longer
  captured as values).
- Derive tool version now tracks the package (0.13.0).

- **A Fuzz burn-down**: same harness/seeds 3838/4200 ->
  **4200/4200 exact** (all 9 trees full); expansion seed
  4200/4200; fresh seed at double size **8400/8400**.
  The >=98% widened bar is met on measured trees/seeds
  (100% measured; not a universal parity claim —
  unmeasured shapes remain unmeasured, and typed f64
  getter rounding is a few ULP off for some long
  decimals, raw string stored verbatim).
- **B Performance**: presence + command-lookup hash
  indexes, hash debug-assert pass, early exits, explicit
  buffer zeroing (CL45). Rebuild-per-iteration bench vs
  real clap: large parse 122ms -> **16.7ms (0.51x, faster
  than real clap whose finalize is quadratic here)**,
  large error 16.3x -> 4.6x, medium parse 3.4x -> 2.2x;
  help/bash ~flat (zeroing cost). Bench binary 778,240 B
  vs Rust 1,105,136 B.
- **C Release**: 0.13.0 signed registry publish + live
  verify + consumer smoke, zero Python, API-docs green
  (names=465). In-binary 419 -> **430/430** (+11 f64/
  allow-negative, 0 changed), shell pass=162 local,
  robustness 369/369.

## 0.12.0 — Step 12 (2026-12-21)

Step 12 directions on **Pirbaba 0.12.0** (0.13 not
released at ship time; checked at start, mid-step and
before push — latest is still 0.12.0; nothing built on
unreleased main). Requires Pirbaba >= 0.12. Signed in
the hosted registry with the project Ed25519 key. 1.0
verdict still NOT_READY (docs/RELEASE_1_0_GATES.md);
version stays 0.x until the user rules 1.0.

Honest scope: two of five worker slices landed
(external/dump fuzz cluster, locale hardening). Three
slices — required-group usage/group-conflict/suggestion
pool, multicall argv0/styled values/f64 literals/
allow-hyphen, and large-tree performance — were stopped
by execution-risk flags before any edit and were not
routed around; they await the user's plain-words
go-ahead naming that work.

Breaking (named, pre-1.0 minor; exactness fixes toward
upstream clap 4.6.10):
- External-subcommand matches now carry propagated
  globals (declaration order, parent seq/source) after
  the `""` entry; `""`, group ids and valueless
  occurrences have no index (`index_of` returns -1;
  new `clap_indices_of_count/at` free functions).
- External capture works with zero registered
  subcommands (`help` is then an external name); usage
  shows `[COMMAND]` when external subcommands are
  allowed even with no subcommands.
- Global propagation follows upstream winner semantics
  (higher source wins, subcommand wins ties, parent
  validation runs before merge — a global conflict
  given only in a subcommand is no longer an error).
- Group ids are created only for explicit (CLI/env)
  sources, not defaults. Count repeat moves the id to
  the end of `ids()`. `default_value_if` resolves in
  declaration order. Append positionals record one
  occurrence per value; placeholder occurrences are
  skipped by `get_one/get_many*` and counted by
  `get_occurrences_count`.
- Locale: subcommand help now inherits the root locale
  (previously always English under a Bangla/Banglish
  root — doc-vs-code gap); explicit English on a
  subcommand overrides; `clap_set_locale(&mut sub, -1)`
  re-inherits; `clap_get_locale` returns the effective
  (inherited) locale. Default English byte-identical.

- **A Fuzz burn-down (partial)**: harness rebuilt
  (9 trees, seeded, byte-exact stdout/stderr/exit +
  matches dump; pools harsher than Step 11, numbers
  not directly comparable): 3428/4200 -> **3838/4200
  exact**, external+global 411/540 -> **540/540**,
  simple external 94/210 -> **210/210**, confirmed on
  a second seed. Remaining 362 itemised in PARITY.md
  (multicall 125, styled 86, groups 68, envdefault
  help-default display 44, validators f64 `nan` 20,
  inferalias 19). The >=98% widened bar is not met.
- **B Performance**: flag-blocked, not done. Large-tree
  quadratic and Step 11 ratios stand as last measured.
- **C Locale/thread hardening**: global locale state
  deleted; locale resolved per-Command with ancestor
  inheritance. 9-thread probe wrong-locale
  942/5400 (17.4%) -> **0/5400** (x3 runs + in suite,
  `tests/thread_locale`). Other render/parse globals
  remain (colour mode, long-help, styles, jaro scratch,
  arena) — library still not generally thread-safe;
  shared-Command rules documented in API.md/GUIDE.md.
- **D 1.0 gates**: evidence updated; verdict
  NOT_READY (compiler CL36/CL40/CL30/CL20/CL28/CL35/
  CL39, widened-fuzz + perf bars, user rulings/checks).
- **E Release**: 0.12.0, signed registry publish +
  live verify + consumer smoke, zero Python, API-docs
  green (names=465). In-binary 391 -> **419/419**
  (+13 locale, +15 external/indices, 0 changed),
  shell pass=162 local, robustness 369/369.

## 0.11.0 — Step 11 (2026-12-21)

All Step 11 directions A–E on **Pirbaba 0.12.0** (0.13 not
released at ship time; checked at start, mid-step and
before push — latest is still 0.12.0). Requires Pirbaba
>= 0.12. Signed in the hosted registry with the project
Ed25519 key. 1.0 verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md); version stays 0.x until the
user rules 1.0.

Breaking (named, pre-1.0 minor):
- Derive diagnostics only: duplicate same-level
  subcommand names now error early with line (was a
  generated-field collision); the
  `[[subcommand.subcommand]]` error now points at
  `parent = "<name>"`. No schema-format break; schemas
  without `parent` generate byte-identical output.
- No library API/output break: arena is opt-in and
  default behaviour is unchanged.

- **A Leak fix**: opt-in arena epoch
  (`clap_arena_begin/reset/end/used` + Banglish/Bangla
  aliases, free functions only). Flat peak RSS measured
  to 50k re-parses with reset per iteration (reuse
  ~11.5 MB flat vs 179 MB without on that tree;
  rebuild/subcommand/error/help loops likewise flat).
  Use-after-reset documented as contract violation.
- **B Derive nested subcommands**: `parent = "<name>"`
  on `[[subcommand]]` (forward refs, depth max 16,
  path-flattened fields/accessors, unknown/ambiguous/
  cyclic parent validation). Example gains
  `add remote <url>`.
- **C Fuzz/perf bars evidence**: 7 new trees (styled
  colour, env/default, infer/alias, external+global,
  multicall, custom validators, ArgGroup webs)
  **3757/4200 exact (89.5%)**, expansion 1883/2100 —
  Step 10's 3000/3000 does not generalise to these
  shapes; residue families itemised in
  RELEASE_1_0_GATES.md/PARITY.md. Fix worker stopped by
  an execution-risk flag before any edit; fixes await
  the user's plain-words go-ahead. Perf evidence
  (rebuild-per-iteration): medium parse 5.37x / help
  2.96x / error 3.73x / bash 3.37x, large 9.24x / 4.73x
  / 5.84x / 2.41x vs real clap.
- **D Consumer hardening**: thread proof (separate
  Commands usually work, unsupported; locale bleeds
  ~10-20% wrong-locale at 9 threads; shared Command
  not type-prevented), 1000-arg/300-subcommand stress,
  deep nesting (main thread 5000 OK; thread recursion
  segfaults/hangs ~depth 550 — new problem CL44),
  pathological argv bounded. Robustness 358 -> 369.
- **E Release**: 0.11.0, signed registry publish + live
  verify + consumer smoke, zero Python in repo,
  API-docs check green (names=463). In-binary 313 ->
  391 (78 arena checks, 0 changed).

## 0.10.0 — Step 10 (2026-12-21)

All Step 10 directions A–E on **Pirbaba 0.12.0** (0.13 not
released at ship time; checked at start, mid-step and
before push — latest is still 0.12.0). Requires Pirbaba
>= 0.12. Signed in the hosted registry with the project
Ed25519 key. 1.0 verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md); version stays 0.x until the
user rules 1.0.

Breaking (named, pre-1.0 minor):
- Derive schema: wrong-typed values (`required = "yes"`,
  `num_args = "two"`), duplicate keys, unknown relation
  targets, empty lists, `required`+default and
  `exclusive`+`required` now error at codegen instead of
  silently generating wrong/uncompilable code.
- Derive auto-long: `long` defaults to kebab-case id;
  implicit positionals become options (opt out with
  `positional = true` / `no_long = true`).
- Derive multi-value args (`num_args > 1`, delimiter,
  trailing_var_arg) change field type scalar -> `vektor`,
  getter -> `get_many`. Optional fields gain `_present`
  (struct layout/chunking may change). `set_false` absent
  now reads `true` (was `false`). Unused `[[shared]]`
  definitions error.
- `index_of` now returns upstream-style argv indices
  (flag token and each value advance the counter), not
  0-based insertion order.
- Exactness fixes change help/error bytes toward measured
  upstream clap 4.6.10; output is API per semver policy.

- **A Performance depth 3**: scratch buffers sized by
  tree (fixed 512/256-word sites gone), overlay-aware
  env/tty process cache (COLUMNS overlay honoured;
  terminal resize/redirection after first render is
  stale, documented), help call-count cuts. Inline entry
  records prototyped — no reproducible win, dropped.
  Bench vs real clap (merged tree): parse 2.85x,
  parse-reuse 2.89x, help 1.87x, bash-gen 2.25x,
  error 1.41x; demo binary 737,280 B vs Rust 1,270,816 B.
  Large-tree test added (600 args, 300 subcommands).
- **B Derive validation + completeness**: typed schema
  validation with line/key errors pointing at new
  docs/SCHEMA.md; `[[shared]]` flatten; `_present`
  accessors; subcommand key parity with root. Nested
  subcommands give a clear schema error (documented
  limit, builder API only).
- **C Fuzz residue tail 2**: PendingArg precedence model
  and measured families (attached values, variadic
  swallowing, negative numbers, global index_of,
  help-path, tips, usage order, overrides). Same seeds
  **2884 -> 3000/3000 exact**; expansion + fresh seeds
  **3000/3000**; dynamic **52/52**. Measured trees/seeds
  only — not universal parity.
- **D 1.0 gates burn-down**: robustness 318 -> 358
  (58 named shapes) in CI; CI fails loudly below
  Pirbaba 0.12 (no upper pin); allocation leak measured
  and documented (~24 KB/parse reusing one Command,
  linear — fork/restart per batch); fresh-directory
  consume proven except hosted HTTPS (PC check owed).
- **E Release**: 0.10.0, signed registry publish + live
  verify + consumer smoke, zero Python in repo,
  API-docs check green. In-binary 304 -> 313 (9 new
  large-tree checks, 0 changed); shell pass=156 local.
  New problem CL43 (build does not refresh vendor/ on
  path-dep content change).

## 0.9.0 — Step 9 (2026-12-21)

All Step 9 directions A–E on **Pirbaba 0.12.0** (0.13 not
released at ship time; checked at start, mid-step and
before push — latest is still 0.12.0). Requires Pirbaba
>= 0.12. Signed in the hosted registry with the project
Ed25519 key. **0.9.0 is the API-freeze candidate**;
1.0 verdict NOT_READY (docs/RELEASE_1_0_GATES.md).

Breaking (named, pre-1.0 minor):
- `ValueParser::from_name` / `from_name_range` with an
  unknown parser name now print a debug-assertion error
  and exit 101 instead of silently falling back to the
  string parser.
- Exactness fixes change help/error/completion bytes
  toward measured upstream clap 4.6.10 (listed below);
  output is API per the adopted semver policy.

- **A Fuzz tail**: harder rebuilt trees (multicall
  argv[0], visible-alias suffixes, variadic positionals,
  required groups weighted), seeds 20261221+424242:
  **2239/3000 exact (74.6%) -> 2884/3000 (96.1%)**;
  expansion seeds 777001+31337: **2868/3000 (95.6%)**;
  dynamic completion **44/52 -> 52/52**. Not comparable
  to Step 8 numbers (trees deliberately harder).
  Fixes: help suffix order env->default->alias->possible,
  multicall root/applet/help dispatch + usage, `--help=x`
  unexpected-value, `help help` page, missing-value vs
  unknown precedence, hidden suggested arg not spelled
  in usage, trailing_var_arg capture from hyphen values,
  bare-word unrecognized-vs-unexpected by similarity,
  tip-to-pass suppressed after `--`, env entries before
  defaults in ids/index order, pending invalid/multiple
  precedence, count-flag `--verbose...` spelling,
  similar-argument threshold >= 0.700, negative-token
  naming. Residue (~4%): global-arg index_of ordering
  in subcommands, remaining precedence singletons.
  Measured trees/seeds only — not universal parity.
- **B Performance depth 2** (same bench tree, CPU
  best-of-3): parse-reuse 86.5 -> 60.2 us/it (ratio vs
  real clap 8.0x -> 5.7x), help 150.5 -> 136.0 us
  (3.6x -> 3.3x), error 22.7 -> 18.8 us (2.3x -> 1.9x),
  bash-gen flat ~3.2x. Binary 733,184 B vs Rust
  1,270,816 B. Changes: display-order finalize +
  debug-assert caching (invalidated on arg
  registration), entry-id/token borrowing, presized
  entries/tokens, bulk copy on array grow. Fuzz +
  tests re-run after perf edits.
- **C 1.0-candidate audit**: docs/RELEASE_1_0_GATES.md
  (NOT_READY verdict, scope fork for the user, adopted
  semver policy, permanent-shape decisions); trap fixes
  above; robustness suite wired into CI; docs pass
  (README/API/GUIDE/MIGRATION current, registry consume
  instructions, thread-safety/handle-safety notes).
- **D Derive depth**: generated completions/man/
  dynamic-completion helpers (`<prefix>_generate_
  completions`, `_generate_man`, `_complete_env`);
  new schema keys `conflicts_with_all`, `requires_all`,
  `required_unless_present_any/all` (vektor emit),
  `value_parser = "<name>"`, `default_value_t`.
  Native derive still blocked (CL20, 0.13 not landed).
- **E Release**: 0.9.0, signed registry publish + live
  verify + consumer smoke, zero Python in repo,
  API-docs check green. In-binary assertions 299 -> 304
  (5 new, 0 changed). New problem CL41 (fetch
  no-diagnostic on recursive vendor copy).


## 0.8.0 — Step 8 (2026-12-21)

All Step 8 directions A–E on **Pirbaba 0.12.0** (0.13 not
released at ship time; checked at start, mid-step and
before push — latest is still 0.12.0). Requires Pirbaba
>= 0.12. Signed in the hosted registry with the project
Ed25519 key.

- **A Fuzz residue burn-down**: differential harness vs
  real clap 4.6.10 rebuilt with a stricter matches dump
  (implicit-default presence, group ids, occurrence
  grouping), 4 trees (alpha/beta/gamma/delta), seeds
  20261221+424242: **1372/3000 exact -> 2806/3000
  (93.5%, divergence 6.5% < 10% target)**; dynamic
  completion 200/200. Expansion seeds 777001+31337:
  **2820/3000 (94.0%)**, same residue families, no
  crashes. Fixes: count storage model (one accumulated
  entry, implicit default 0, CLI replaces default),
  group-id entries in ids()/occurrences, parent required
  spelling in subcommand usage prefix (plain chain, no
  grandparent carry), ANSI literal styling in usage,
  subcommand version display name (`demo-add`),
  env-before-default help annotation order, occurrence
  coalescing for variadic/trailing/external values,
  external-subcommand precedence, bare-word unrecognized
  subcommand, negative-token rules, multiple-occurrences
  check ordering, pending invalid-value vs unknown
  long/short ordering, require_equals error naming,
  tip-to-pass for unknown shorts. Remaining measured
  residue (~6%): error-kind precedence permutations
  (unexpected vs unrecognized, invalid vs unexpected),
  tip-pass/usage-ordering singletons — logged in
  docs/PARITY.md, not hidden. Not a universal parity
  claim: measured trees/seeds only.
- **B Performance**: profiled (strace + variant
  decomposition); measured fixes only: `shorashori`
  inline on word/byte access helpers, drop double-zeroing
  in buffer alloc (boraddo zero contract), reusable jaro
  scratch (was 2x128-word alloc+leak per candidate),
  printable-ASCII width fast path, tty-check before
  NO_COLOR env lookup (piped use skips the
  /proc/self/environ open). Same medium tree, CPU
  best-of-3, checksums + dump byte-identical vs real
  clap: parse 20000x 1478 ms vs Rust 365 ms (**4.0x**,
  was 7.5x), parse-reuse 6.6x (was 15.6x), help 5000x
  2.4x (was 3.9x), bash-gen 2000x 2.9x (was 4.3x),
  error 20000x 2.6x (was 11.6x), error-reuse 2.6x
  (was 19.4x), build 4.3x (was 7.5x). Binary 720,896 B
  vs Rust 1,300,544 B (0.55x; inlining costs +15% size).
- **C Native derive / literal arg! / zero-arg
  command!()**: re-verified BLOCKED on released 0.12.0
  by repro — CL20 (only Clone/PartialEq/Debug derives,
  no field attributes/reflection), CL28 (no macro
  repetition/literal-token args), CL30 (macro body
  `let` + `use std;` still **segfaults the compiler,
  exit 139**), CL35 (no env!/crate_name!). Not faked;
  codegen derive remains the path. CL24 is FIXED in
  0.12 (`nijlekha_lekha`, `fail_lekho_bait` in std).
- **D Prebuilt .prlib**: retried on 0.12.0 — still
  fails, and undiagnosably: `pirbaba publish --prebuilt`
  prints only `error: source published but prebuilt
  build failed`, exit 1, no reason (new problem CL40).
  Controls (tiny lib, clap-like features alone) publish
  fine. Published source-only signed, as before.
- **E Release**: 0.8.0, docs current, signed registry
  publish + live verify + consumer smoke. Tests:
  shell pass=110 local (CI count in release notes),
  in-binary 299/299 (2 expectations updated to upstream
  behaviour: parent required spelled in subcommand
  usage; `-n -5` is unexpected-argument upstream),
  robustness 318/318, API-docs 452 names missing=0,
  zero Python.

## 0.7.0 — Step 7 (2026-12-21)

All Step 7 directions A–H. **Pirbaba 0.12.0 landed
mid-step** (2026-12-21T07:38:48Z); re-pin executed per
`docs/REPIN_0_12.md`. **Breaking: requires Pirbaba >= 0.12**
(0.6.0 is the last 0.11-compatible release). Signed in the
hosted registry with the project Ed25519 key.

- **0.12 re-pin**: `.arg()`/`jukti` restored (CL11 fixed,
  repro-verified on released 0.12.0; `add_arg`/`arg_new`
  kept). Stricter `&`/`&mut` checking absorbed
  (`&bodlano` call sites). `vektor_nao_dhar` now moves the
  element out and needs `&bodlano vektor`: library, derive
  tool and derive-generated code switched to copy helpers
  `clap_vec_str_copy` / `clap_vec_word_copy` (new public
  free functions) so `&vektor` parameters keep working.
  CL28–CL37 fixes are not in 0.12 (queued 0.13 per release
  notes): CL36 method cap, literal `arg!`, zero-arg
  `command!()`, native derive remain blocked/documented.
- **A Differential fuzz** vs real clap 4.6.10: 4 rich
  trees, seeded, byte-exact + matches dump. Baseline
  3000 cases 1606 exact / 1394 divergent → **2208 exact /
  792 divergent; dynamic completion 400/400 exact**.
  Fixes: negative-i64 crash (exit 101), repeated
  SetTrue/SetFalse now errors, help-path extra tokens,
  external subcommand after `--`, global propagation into
  subcommand matches, overrides_with/args_override_self
  removal, possible-value raw storage (builder values are
  NOT canonicalised upstream; `get_value_enum` /
  `get_value_enum_string` canonicalise), `--help` == `-h`
  without long content, bool possible-values help suffix +
  dynamic candidates, disable-help tail (`try 'help'`) +
  propagation to subcommands, error styling
  (tip/possible-values/subcommands/required list/usage
  literals), required-group smart usage + missing list
  spelling, missing-value deferral (unknown argument
  wins), invalid-value naming (`--jobs <N>`), last
  positional usage `[-- [REST]...]`, external `""` id in
  `ids()`. Residue logged in `docs/PARITY.md` Step 7.
- **B Robustness**: `scripts/robustness.sh` — 318
  malformed-argv cases, no crash/hang, exits {0,2}.
- **C Performance/size**: memcpy string append, ASCII
  width fast path (was initialising a 255-entry table per
  char), render/parse-scoped env cache (std env lookup
  opens /proc/self/environ per call; ~6 opens/help render
  strace-measured). Help render ~53× slower than real
  clap → ~6×; parse ~5–6×, generation ~4×, error ~9×
  (shared-VM numbers, see PARITY). Binary 1,310,720 B →
  618,496 B (lean imports), vs Rust clap 1,123,080 B.
- **D Headroom (CL36)**: lean std imports
  (alloc/io/vec/string/unicode/file/fs/env/process) in
  library, examples, tests, derive tool + generated code.
  Consumer headroom: full `std` = 0 methods, lean =
  **45+ methods** (probe-measured). Caveat: std symbols
  no longer arrive transitively through clap — import
  net/thread/http/json/map/regex/box/safety yourself.
- **E Consumer proof**: `examples/realworld`
  (ripgrep-style flags + git-style subcommands) +
  `docs/MIGRATION.md` (Rust clap → pirbaba-clap).
- **F Docs**: `docs/API.md` (complete public surface,
  coverage checked by `scripts/check_api_docs.sh` in the
  suite), `docs/GUIDE.md`, README current.
- **G Localization (opt-in, upstream has no i18n)**:
  `clap_set_locale(&mut cmd, CLAP_LOCALE_BANGLA |
  CLAP_LOCALE_BANGLISH | CLAP_LOCALE_ENGLISH)`,
  `clap_get_locale`, `clap_bhasha_bosao`. Help headings +
  error templates translated; subcommands inherit;
  default English byte-identical. Caveat: user text
  containing a template phrase verbatim is translated too;
  colour prefixes style the English forms.
- **H Release**: 0.7.0, zero Python, `.gitattributes`
  checked, fresh-directory consume, signed registry
  publish + live verification + consumer smoke.

## 0.6.0 — Step 6 (2026-12-21)

All Step 6 directions A–E, on released Pirbaba 0.11.0
(0.12 not released at ship — latest release still v0.11.0,
2026-12-20; re-pin checklist in `docs/REPIN_0_12.md`;
`.arg()` still blocked by CL11). Published to the hosted
registry **signed** with the project Ed25519 key (owner
ruling: the GUI signing key is the project/org key;
`keys/clap-signing.pub` in the registry records it).

- **A Custom completers / short aliases / external
  candidates**: `clap_arg_value_completer` (lazy fn with
  `arg_index` = position within the current occurrence),
  `clap_arg_add_candidate` (static list, prefix-filtered,
  order preserved), `clap_arg_path_completer` +
  `clap_arg_path_extension`, `clap_command_add_sub_candidate`
  / `clap_command_subcommand_completer` (external candidates,
  gated by `allow_external_subcommands`), candidate
  help/id/tag/display_order/hide. Upstream strict-exclusive
  priority: custom > static > possible values > value-hint
  path; lazy output not prefix-filtered; no-id candidates
  never dedup; unset candidate order sorts before explicit
  0; external names equal to a real subcommand are offered
  twice and form their own tag group (measured upstream).
  Short aliases `clap_arg_short_alias` /
  `clap_arg_visible_short_alias`: parse like primary incl.
  hidden, help suffix visible-short then visible-long
  (short + long help), man ignores, dynamic recognises
  visible only when a primary short exists, AOT per-shell
  ordering measured byte-exact. All Step 6 API is free
  functions: the library is exactly at released Pirbaba's
  ~512 impl-method cap (CL36 update — one more method
  breaks the build).
- **B Native derive / literal `arg!` / zero-arg
  `command!()`**: re-verified blocked on 0.11.0
  (CL20/CL28/CL30 segfault/CL35); documented, not faked.
- **C PARTIAL residue**: full unicode-width 0.2.3 per-char
  table (chunked literals, CL38; exhaustively verified 0
  differing codepoints, corpus tests in-repo, VS16 emoji
  upgrade in sequence mode); derive `rename_all` (exact
  CasingStyle set, heck segmentation, per-variant overlay,
  defaults canonicalised; absent = verbatim, documented
  deviation from upstream kebab default);
  `clap_get_matches_mut` / `clap_try_get_matches_from_mut`
  honest aliases + re-parse state tests; ErrorKind all 17
  upstream kinds (typed/custom/ranged/boolish =
  ValueValidation, possible-values/strict-bool/empty =
  InvalidValue, num-args WrongNumberOfValues/TooFewValues/
  TooManyValues split, legacy constants kept as aliases,
  value-name repetition in invocation rendering,
  MissingSubcommand split from arg_required_else_help);
  display_order upstream-exact (explicit 0 ≠ unset, shared
  counter, explicit consumes slot, positionals neither get
  nor consume, alphabetical tie-break,
  `clap_next_display_order`); COLUMNS/term_width upstream
  semantics (explicit 0 = no wrap and ignores max,
  terminal > COLUMNS strict parse > 100, max caps
  terminal/COLUMNS/default) + shell tests; dynamic corners
  measured bug-compatible on the harness.
- **D Signing + publish**: signed clap 0.6.0 in the hosted
  registry (source-only; prebuilt `.prlib` still blocked by
  compiler caps, tested only in a throwaway registry copy).
  Consumer verification: correct pinned key passes,
  wrong key and tampered tree rejected (local clone; hosted
  client fetch from this VM is proxy-blocked, PC check owed).
- **E Hygiene**: version 0.6.0, docs current, zero `.py`
  and no `python3` heredocs in `scripts/run_tests.sh`
  (rewritten in shell), `.gitattributes` linguist marks
  verified, fresh-directory consume check.
- **Exactness**: diff harness expanded with a `step6` tree
  (short aliases, display_order 0/ties/next_display_order,
  num_args invocation, static/lazy/path completers,
  external candidates): static **90/90 byte-identical**
  (6 trees × 15 outputs, grand diff 0; step6 tree alone
  went 40 → 0), dynamic **372/372 byte-exact**
  (287 Step 5 + 85 step6 contexts). Measured trees only,
  not a universal snapshot-parity claim.
- New problem **CL38** (array literals capped at 256
  elements with a misleading diagnostic; no static arrays;
  arrays not function parameters) + CL36 worsening update.

## 0.5.0 — Step 5 (2026-12-21)

All six Step 5 directions, on released Pirbaba 0.11.0
(0.12 not released at ship — latest release still v0.11.0,
2026-12-20; re-pin checklist in `docs/REPIN_0_12.md`;
`.arg()` still blocked by CL11):

- **A Exactness beyond measured trees**: committed diff
  harness (`tools/diff-harness/`, real clap 4.6.10 vs
  pirbaba-clap) expanded to five trees (demo, headings,
  groups, override, styled) x 15 outputs (help, long help,
  man, version, error, five AOT shells fresh-generate and
  after-help): **75/75 byte-identical, grand diff 0**
  (expanded-set before: demo alone 66, all five trees 130
  after first fixes). Fresh-generate help-subtree form now
  matches upstream state dependence (per-command built flag:
  generate before any help/parse renders the expanded help
  context with mirrored subtrees; after help/parse the leaf
  form). Man: synopsis with `override_usage` (multi-line,
  bold-bin rule), required groups (`<member|member>`, nested
  unroll), help headings as OPTIONS sections, per-section
  render API (`clap_man_render_*_section` free functions,
  preamble each call), `.TH` quoting, `get_filename` ignores
  title, recursive `man_generate_to` omits help page.
  Headings/styles/colour in completions measured: AOT shells
  invariant (diff 0); styled help now upstream-exact
  (header/usage bold+underline as separate escapes, literal
  flag segments, invalid yellow, `error:` whole styled).
  Help section columns sized per section; headed positionals
  render under their heading; usage spells required groups
  and `subcommand_value_name`; `subcommand_help_heading`
  free function. Dynamic completions: upstream
  unstable-dynamic protocol (`COMPLETE` registration for
  bash/zsh/fish/elvish/powershell + `--` callback with
  `_CLAP_COMPLETE_INDEX`/`_CLAP_IFS`, candidate engine with
  union sets/hidden rule/dedup/tag sort/delimiter re-prefix/
  value-hint path completion), **287/287 harness cases
  byte-exact** vs real clap (stdout+stderr+exit). Custom
  completer functions/static candidate lists not implemented
  (no builder storage yet).
- **B Derive depth**: schema `default_os`/`defaults_os`,
  `type = "value_enum"` with `variants` + `ignore_case`,
  `type = "os_string"`/`"path_buf"`, String-twin generated
  struct (`<Name>ArgsEn`, `<prefix>_args_en_new`,
  `<prefix>_args_to_en`, en getters), wider schema
  validation (value_enum without/empty variants,
  default+default_os both set, min>max, duplicate field,
  ignore_case orphan — all exit 1 with clear messages),
  subcommand constants. Native derive still blocked (CL20
  not in a released compiler), not faked.
- **C OsString residue**: `Arg.default_value_os(&OsString)`,
  `default_values_os`, `clap_arg_default_value_os_add`,
  `clap_arg_is_default_os`; env invalid-UTF8 tested
  (`examples/os_env`: OsString arg preserves `\377\376abc`,
  String arg exits 2 InvalidUtf8); typed try-getters
  `try_get_one_i64/u64/f64/bool/os` returning
  1 present / 0 absent / -1 unknown / -2 downcast mismatch
  with upstream `Could not downcast to X, need to downcast
  to Y` message (`clap_matches_error_downcast`,
  `clap_value_family`).
- **D Macro residue**: `ValueParser` handle +
  `Arg.value_parser(&vp)` + `value_parser!("i64")` /
  `value_parser!("ranged_i64", 1, 10)` macro (string-name
  form; upstream type-token form not expressible, CL28).
  Literal-token `arg!` and zero-arg `command!()` verified
  still blocked on released 0.11.0 (CL28/CL30 macro `let`
  segfault exit 139 re-proved, CL35 no env macro), not faked.
- **E Sequence-aware width opt-in**: `sequence_width(true)`
  / `clap_str_width_seq` / `lekhar_prostho_krom`; default
  stays per-char clap parity (proved unchanged in tests).
  Sequence mode: ক্ষ=2 স্ত্র=2 শিক্ষা=4 বাংলা=4 (per-char 3),
  ZWJ family/flag=2, regional flag=2, skin-tone=2,
  keycap=2.
- **F Release hygiene**: package 0.5.0, README/PARITY/
  DERIVE_DESIGN current, fresh-directory consume check,
  registry publish (see README/PARITY).
- New Pirbaba problems: CL36 (total impl-method cap ~512
  incl. std, misleading syntax error; secondary API is free
  functions because of it).
- Breaking: dynamic-completion protocol replaced with
  upstream `COMPLETE` protocol (details in README);
  old `_PIRBABA_CLAP_COMPLETE` registration scripts must be
  re-sourced.

## 0.4.0 — Step 4 (2026-12-21)

All six Step 4 directions, on released Pirbaba 0.11.0
(0.12 not released at ship — re-pin checklist in
`docs/REPIN_0_12.md`; `.arg()` still blocked by CL11):

- **A Completion/man byte-exactness**: completion generators
  rewritten to upstream clap_complete templates (nested
  subcommands, visible aliases, help-subcommand contexts and
  leaves, possible-value help/hide/visible aliases, full
  value-hint table measured against a clap_complete probe);
  man possible-values block, long-help summary wording,
  synopsis trailing-space rule. Diff harness (real clap
  4.6.10 vs pirbaba-clap, four trees gen/demo/gitish/nested,
  13 outputs each): grand diff **2084 → 0**, byte-identical
  on every measured tree/output pair (bash 652→0, zsh 549→0,
  powershell 307→0, elvish 271→0, fish 180→0, long help
  88→0, short help 16→0, man 15→0, missing-required 6→0).
  Not a universal snapshot-parity claim beyond measured trees.
- **B Derive chunked structs**: generated struct past the
  8-field cap (CL26) via sibling chunks of 8
  (`<Name>ArgsChunk<K>`, root `chunk<K>` + `subcommand`, up to
  56 flattened fields; 57+ is a clear error), flattening
  accessors `<prefix>_args_<field>` /
  `<prefix>_args_set_<field>` for every schema (flat or
  chunked, so crossing 8 fields does not break callers),
  reserved/collision field-name validation. CI tests: drift,
  14-field chunked schema build+run, subcommand straddling a
  chunk boundary, 57-field and reserved-name errors.
- **C Exactness residue**: long-help next-line format,
  possible-value help/hide in short/long help, man,
  completions and error lists; default value_name is the arg
  id verbatim; count `...` left column; visible alias help
  forms; deferred value-validation ordering (unknown argument
  beats invalid value; invalid value beats help/version/
  missing-value/conflict/missing-required; env invalid beats
  conflict, CLI overrides env; defaults never trigger);
  args-conflicts-with-subcommands upstream wording/two-line
  usage; unknown-long smart usage.
- **D OsString/macros/ValueEnum**: `value_parser_os_string()`
  / `value_parser_path_buf()`, `get_one_os` /
  `get_many_os_at`, `OsString` byte API; non-UTF8 argv bytes
  preserved (shell-tested), String args reject invalid UTF-8
  with upstream `InvalidUtf8` error. `ValueEnum` builder
  equivalent (variants/help/hide/aliases/ignore_case,
  canonical stored value, `get_value_enum[_index]`).
  Textual macros `command!("name","ver","about")` /
  `arg!("id","long","help")`; upstream literal-token
  `arg!(-n --name)` not expressible (CL28).
  `render_long_version`/`print_long_version`/`print_version`.
- **E Sequence-aware width**: measured per-char (ours = clap)
  vs wcwidth sequence width on Bangla conjuncts and ZWJ
  emoji; decided document-only, per-char parity stays
  (table in `docs/PARITY.md`).
- **F Release hygiene**: package 0.4.0, README/PARITY/
  DERIVE_DESIGN current, fresh-directory consume check.
- New Pirbaba problems: CL28 (macro repetition/literal-token
  arguments), CL29 (`prokar` reserved word), CL30 (macro
  `let` + `use std;` compiler segfault), CL31 (drop-check
  false positive), CL32 (`vektor_dhokao` truncates f64),
  CL33 (f64 parse locals corrupt beside vector local),
  CL34 (no byte-string type / std UTF-8 validator), CL35
  (no compile-time env/manifest macros).

## 0.3.0 — Step 3 (2026-12-21)

All five Step 3 directions:

- **Exactness**: exclusive distinct message, conflict
  subject/order/multi-listing with group unroll, defaults no
  longer trigger/satisfy/excuse validation (env does), Jaro
  suggestions (>0.7, upstream pool incl. hidden aliases),
  ambiguous inference degrades to unknown-argument/unrecognized-
  subcommand + similar tip, bool possible-values
  `true, false`, boolish `value was not a boolean`, Rust
  parse-error suffixes (`invalid digit found in string`,
  overflow wording), smart usage for conflicts and missing
  required, repeat `cannot be used multiple times`. Completion
  structure/escaping moved toward clap_complete (self-contained
  bash with nosort/bashdefault/default registration, zsh
  `is-at-least` + `-s -S -C` _arguments options, fish root
  condition no longer leaks into subcommands, elvish/PowerShell
  leading blank + `-Native`, per-shell escaping). Still not
  byte-identical to clap_complete/clap_mangen.
  Measured exactness (Step 3 harness, /tmp only, not committed):
  same command tree as examples/generate rendered by real clap
  4.6.10 (clap_builder/clap_complete/clap_mangen path deps) vs
  pirbaba-clap. Diff lines (diff `<`+`>` count): short help
  17 vs 17 lines, diff 4 (wrap point + trailing blank); long
  help 33 vs 17, diff 36 (upstream next-line long format not
  replicated); unknown-arg error identical (diff 0);
  missing-value error identical (diff 0); man 72 vs 70, diff 4;
  bash completion 164 vs 38, diff 188; zsh 132 vs 24, diff 148;
  fish 48 vs 9, diff 57; elvish 57 vs 16, diff 63; powershell
  69 vs 13, diff 74. Completions are structurally closer but
  far from byte-identical.
- **Derive**: codegen tool ported from Python to Pirbaba
  (`tools/derive/`, built and drift-checked in CI; Python tool
  removed). Wider schema (subcommands, groups,
  conflicts/requires, env, aliases, possible values,
  count/append/flag/set_false, defaults incl.
  `default_value_if`, help/about/version, typed
  string/i64/u64/f64/bool/bool_value/count) with validation and
  error paths. Generated typed-struct form
  (`<Name>Args` + `*_parse`/`*_try_parse_from`/`*_from_matches`)
  plus typed getters. Native derive still blocked (CL20);
  struct form is capped at 8 fields by the compiler (CL26) and
  subcommand fields are flattened (CL23).
- **Builder surface**: `mut_arg`, `default_value_if(s)`
  (packed `"cond=value"` spelling, CL14), `last(true)`,
  `trailing_var_arg`, `allow_external_subcommands`,
  `remove_one/remove_many/try_get_one/try_get_many`,
  `get_occurrences`, debug asserts (duplicate id/long/short,
  self-conflict, required+default, unknown targets; panic-style
  error exit 101, `debug_asserts(false)` to disable), full
  `Styles` API (header/usage/literal/placeholder/error/valid/
  invalid as ANSI SGR code strings), dynamic completions
  (`COMPLETE=<shell>` registration + `_PIRBABA_CLAP_COMPLETE=1`
  callback; protocol differs from upstream), `get_matches_from`,
  `no_binary_name`, `ignore_errors`,
  `args_conflicts_with_subcommands` (options too), `multicall`.
- **Unicode width**: per-char display width modelled on
  unicode-width (clap `unicode` feature): East Asian
  wide/fullwidth + emoji = 2, combining marks/ZWJ/ZWNJ/VS = 0,
  Bangla spacing vowel signs (ি ী ে ৈ ো ৌ ং ঃ) = 1, া/ু/ূ/ৃ/
  virama = 0. Wired into help alignment and wrapping; Bangla,
  CJK, emoji and combining-mark widths tested. Approximation,
  not the full unicode-width 0.2 table; sequence-aware
  (grapheme/ZWJ-emoji) width is not modelled, matching clap's
  per-char sum.
- **Release hygiene**: package 0.3.0, this changelog,
  `.gitattributes`, fresh-directory consume check, repo
  description/topics. `.arg()` still blocked: latest Pirbaba
  release is still 0.11.0 (CL11), so `add_arg`/`arg_new` stay.

## 0.2.0 — Step 2 (2026-12-20)

Validation depth (conflicts/requires/exclusive/groups,
num_args, delimiter, require_equals, default_missing_value/
default_values), typed value parsers and getters
(i64/u64/ranged/f64/bool/boolish/custom), introspection subset,
AOT completions for bash/zsh/fish/elvish/powershell, man pages,
aliases/global args/propagate_version/env, long help/headings/
display order/inference/override_usage/help_template/colour/
wrapping, derive design + Python schema-codegen prototype,
full English and Bangla demos. 188 assertions, CI green on
released Pirbaba 0.11.0.

## 0.1.0 — Step 1 (2026-12-20)

Core builder API in Banglish `src/lib.prr`: Command/Arg/
ArgMatches, long/short flags, `--opt=value`, attached/combined
shorts, positionals, `--`, required/default/possible values,
Set/SetTrue/Count/Append, subcommands, auto help/version,
clap-4-style help, did-you-mean errors, exit code 2.
69 assertions, CI green on released Pirbaba 0.11.0.

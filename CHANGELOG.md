# Changelog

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

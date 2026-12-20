# Changelog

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

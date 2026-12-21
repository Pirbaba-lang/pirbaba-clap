# Parity — pirbaba-clap vs clap 4.6.10 (upstream @275db34)

Steps 1+2+3+4 are **builder API + validation/typed/introspection +
completions (AOT + dynamic) + man pages + polish + derive
codegen (Pirbaba tool, typed-struct form) + exactness pass +
remaining builder surface + Unicode width + completion/man
byte-exactness on measured trees + ValueEnum/OsString/macros**.
Package 0.4.0.
This is still not full clap parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated test.
MISSING = not implemented.

Scale check (measured at Step 1): upstream `Command` has 216
pub fns, `Arg` 134, `ArgMatches` 31. This library covers the
slice below in one file, `src/lib.prr` (~9,000 lines), plus
`tools/derive/main.prr` (~3,300 lines).

| Area | Upstream API | Status | Step 1+2 scope / gap |
|---|---|---|---|
| Command identity | `Command::new(name)` | DONE | `notun`/`new`; `bin_name` too |
| Command metadata | `.version()`, `.about()`, `.author()` | DONE | author stored, not rendered in default help (clap 4 default template also omits it); rendered in man AUTHORS |
| Long metadata | `.long_version()`, `.long_about()`, before/after help | DONE | `--help`/`help` = long mode, `-h` = short; before/after + before/after long tested for long_about/before/after |
| Adding args | `.arg()`, `.args([...])`, `.mut_arg()` | PARTIAL | `.add_arg(&Arg)` + `arg_new(id)` chaining + bulk `args(&vektor<Arg>)` (bulk untested); `.arg()` name blocked by CL11 (latest release still 0.11.0); `mut_arg(id)` DONE Step 3 (shared handle, closure form differs) |
| Subcommands | `.subcommand()`, nesting | DONE | `subcommand(&Command)` + `subcommand_new(name)`; nested dispatch + `help sub` |
| Parsing entry | `.get_matches()`, `.try_get_matches_from(itr)` | DONE | + `try_get_matches()`; argv[0] = program name |
| Parsing, rest | `.get_matches_from()`, `*_mut`, `.ignore_errors()`, `.no_binary_name()` | PARTIAL | `get_matches_from`, `ignore_errors`, `no_binary_name` DONE Step 3, tested; `*_mut` variants MISSING (handles are already mutable) |
| Auto help/version | `-h/--help`, `-V/--version` | DONE | clap-4-style help; long/short help+version split |
| `help` subcommand | `prog help [sub]` | DONE | + `disable_help_subcommand` tested |
| Help rendering | `render_help/usage/version` | DONE | + long-help render; English `String` variants (`render_help_string`, …) |
| Usage strings | auto `[OPTIONS] <ARGS> [COMMAND]` | DONE | required options/groups spelled out; `override_usage` tested |
| Help wrapping | `wrap_help`, term width | PARTIAL | explicit `term_width` wrapping tested; terminal/`COLUMNS` width implemented, untested; Step 3: display-width alignment/wrapping (see Unicode width row) |
| help_template / headings / display_order | | DONE | template tokens `{about} {usage} {options} …` tested; `help_heading`/`next_help_heading`, `display_order` (heading tested, ordering implemented) |
| Arg identity | `Arg::new(id)`, `.long()`, `.short()` | DONE | short takes `&lekha` (+ `short_akkhor`) |
| Arg help | `.help()`, `.value_name()`, `.long_help()`, `.next_line_help()` | PARTIAL | help/value_name tested; long_help/next_line_help implemented |
| Required | `.required(true)` | DONE | option + positional |
| Default | `.default_value()` | DONE | `value_source` reports default vs command line vs env |
| Defaults, rest | `default_values`, `default_missing_value`, `default_value_if`, `*_os` | PARTIAL | `default_values`/`default_value_add` + `default_missing_value` tested; `default_value_if`/`default_value_ifs` DONE Step 3 with packed `"cond=value"` spelling (CL14), tested hit/miss; `*_os` MISSING |
| Possible values | `value_parser(PossibleValuesParser::new([...]))` | PARTIAL | semantics DONE via `possible_value(v)` per value; spelling differs (upstream has no `Arg::possible_values` in 4.6); Step 4: per-value help/hide/alias/visible-alias + `ignore_case`, canonical stored value, visible-only lists in help/errors/completions/man, tested |
| Actions | `Set`, `SetTrue`, `Count`, `Append` | DONE | `action_set/set_true/count/append` + `action(CLAP_ACTION_*)` |
| Actions, rest | `SetFalse`, `Help*`, `Version` | PARTIAL | `SetFalse` tested (absent→true, present→false); Help/Version actions implemented, untested |
| Positional | no long/short, `.index(n)` | DONE | auto slot by declaration order; explicit `index` |
| Lexing forms | `--opt=val`, `--opt val`, `-ovalue`, `-o=val`, combined `-abc`, `--` | DONE | all tested |
| Negative numbers | `allow_negative_numbers` | PARTIAL | `-5` accepted as a value; setter implemented |
| Hyphen values | `allow_hyphen_values` | DONE | tested (`--opt --weird`) |
| `num_args` / ranges | `.num_args(0..=1/1../2)` | PARTIAL | `num_args(n)`, `num_args_range(lo,hi)`, `num_args_min/max/any` spellings (no range literal type); exact-2, 0..=1, min-1 tested |
| Value delimiter | `value_delimiter(',')` | DONE | tested; takes `&lekha`, first byte is the delimiter |
| require_equals / last / trailing | | DONE | `require_equals` long form tested; `last(true)` (only after `--`, usage `[-- <NAME>]`) and `trailing_var_arg` (captures flags verbatim) DONE Step 3, tested |
| Typed value_parser | `value_parser!(u64)`, ranged, bool, PathBuf, custom | PARTIAL | `value_parser_i64/u64/ranged_i64/ranged_u64/f64/bool/boolish/non_empty_string/custom/custom_msg`; ranged-i64, i64-invalid, u64-max, f64, boolish, strict-bool, custom tested; PathBuf/os MISSING; custom validator is `fn(ptr,len)->i64`, not `fn(&str)->bool` (CL13) |
| Typed getters | `get_one::<T>` | PARTIAL | `get_one_i64/u64/f64/bool` tested; u64 returns signed-word bit pattern (no u64 type) |
| ValueEnum | `#[derive(ValueEnum)]` | PARTIAL | Step 4 builder equivalent: `ValueEnum::new(name).variant/variant_help/variant_hide/variant_alias/variant_visible_alias/ignore_case`, `Arg.value_enum(&ve)`, `get_value_enum` (canonical name) + `get_value_enum_index`, tested; no native derive enum type (CL20), rename_all not modelled (variant names are explicit strings) |
| env | `.env("VAR")` | DONE | CLI > env > default + `value_source == CLAP_SOURCE_ENV` tested; `hide_env_values` implemented |
| Conflicts / requires / exclusive | | DONE | `conflicts_with(_all)`, `requires(_all)`, `required_unless_present` (+any/all implemented), `exclusive` tested |
| Arg groups | `ArgGroup` | DONE | new/args/required/multiple/conflicts_with/requires; required, multiple(false), requires tested |
| Aliases (arg/subcommand) | `alias`, `visible_alias`, … | DONE | parse + visible-alias help tested; canonical subcommand name stored |
| Hide | `hide`, `hide_default_value`, … | PARTIAL | `hide` + hide_default/possible/env implemented |
| Global args / propagate_version | | DONE | global after subcommand + merged to parent tested; propagate_version tested |
| arg_required_else_help | | DONE | + `subcommand_required` (help to stderr, exit 2) |
| Disable auto flags | `disable_help_flag`, `disable_version_flag`, `disable_help_subcommand` | DONE | all tested |
| Inference | `infer_long_args/subcommands` | DONE | unique-prefix + ambiguous-prefix error tested |
| Subcommand rules | `args_conflicts_with_subcommands`, multicall, external | PARTIAL | `args_conflicts_with_subcommands` (options + positionals), `multicall` (argv[0] basename dispatch), `allow_external_subcommands` (raw args under `""`) DONE Step 3, tested; Step 4: args-conflicts wording/usage upstream-exact (measured: single/multi list, alias name as typed, two-line usage, env/default presence does not conflict, open positional swallows the subcommand name) |
| ArgMatches reads | `get_one/get_flag/get_count/get_many/subcommand` | DONE | out-param copies (CL3); English `_string` + Bangla variants |
| ArgMatches, rest | `get_occurrences`, `remove_*`, `ids`, `index_of`, `try_get_*` | PARTIAL | `ids_count/at`, `index_of`, `get_occurrences_count/at` + Step 3 `get_occurrences`, `remove_one/remove_many`, `try_get_one/try_get_many` tested; `try_get_*` returns tri-state 1/0/-1, not `Result<Option<T>>` (CL3) |
| Introspection getters | `get_arguments/get_subcommands/…` | PARTIAL | count+at for args/subcommands/groups; arg id/long/short/help/required/action/possible values; command name/version/about/bin_name; tested subset |
| Errors: exit behaviour | `Error::exit()` stderr+2, help/version stdout+0 | DONE | |
| Errors: kinds | `ErrorKind` set | PARTIAL | UnknownArgument, InvalidValue, EmptyValue, MissingRequiredArgument, InvalidSubcommand, MissingSubcommand, DisplayHelp/Version, TooManyValues, ArgumentConflict, WrongNumberOfValues, NoEquals reachable; rest MISSING |
| Errors: format | usage line, tips, "For more information…" | PARTIAL | Step 3 exactness: Jaro >0.7 suggestions (upstream pool incl. hidden), exclusive distinct message, conflict subject/order/multi-list + group unroll, defaults never trigger/satisfy/excuse (env does), ambiguous inference = unknown + similar tip, bool `[possible values: true, false]`, boolish `value was not a boolean`, Rust parse suffixes, smart usage for conflicts/missing-required; Step 4: unknown-long smart usage (required+used+suggested spelled; unknown short/positional keep full usage), args-conflicts wording, deferred value validation ordering (unknown beats invalid value; invalid beats help/version/missing-value/conflict/missing-required; env invalid beats conflict, CLI overrides env), hidden possible-value help/hide — all measured vs upstream probes + tested; error kinds now also InvalidUtf8 |
| Styling/colour | `color`, `Styles`, `ColorChoice` | PARTIAL | `color(...)` + Step 3 full `Styles` (header/usage/literal/placeholder/error/valid/invalid) as ANSI SGR code strings, not upstream `anstyle` types; header/error/literal/placeholder wired + tested, valid/invalid defined/defaulted |
| value_hint | | DONE | Step 4 full hint table measured vs clap_complete probe (Unknown/AnyPath/FilePath/DirPath/ExecutablePath/CommandName/CommandString/CommandWithArguments/Username/Hostname/Url/EmailAddress/Other) wired into bash/zsh/fish templates; elvish/PowerShell have no value candidates upstream either |
| Macros | `command!`, `arg!`, `value_parser!` | PARTIAL | Step 4: textual `command!("name","ver","about")` / `arg!("id","long","help")` macros shipped + tested; upstream literal-token `arg!(-n --name <NAME>)` not expressible (macro args are expressions, CL28); `value_parser!` MISSING (typed `value_parser_*` methods instead) |
| Derive API | `#[derive(Parser/Args/Subcommand/ValueEnum)]` | PARTIAL | no native derive (CL20); Step 3: Pirbaba codegen tool (`tools/derive/`, Python removed), wider validated schema, generated typed struct + getters, drift + error-path + wide-schema CI tests; struct capped at 8 fields (CL26), subcommand fields flattened (CL23) — see [DERIVE_DESIGN.md](DERIVE_DESIGN.md) |
| Shell completions | `clap_complete` AOT + dynamic | PARTIAL | Step 4 generators rewritten to upstream templates: nested subcommands, visible aliases, help-subcommand contexts/leaves, possible-value help/hide/visible aliases, full value-hint table. Byte-identical to clap_complete 4.6.10 on the four measured harness trees (gen/demo/gitish/nested, diff 0 — see Step 4 movement); not a universal snapshot-parity claim beyond measured trees/features. Dynamic completions DONE Step 3 (protocol differs from upstream) |
| Man pages | `clap_mangen` | PARTIAL | Step 4: possible-values block with help/hide, long-help summary wording, synopsis trailing-space rule; byte-identical to clap_mangen 4.6.10 on the four measured harness trees (diff 0); override_usage/required-groups/headings synopsis and per-section render API still gaps beyond measured trees |
| Trilingual surface | (Pirbaba 1:1:1 law) | PARTIAL | Banglish core + Banglish aliases, English `_string` out-param variants + full-English demo, Bangla constructors/getters + Bangla demo; type names stay English (CL1), no overloads (CL12) |
| Unicode width | `unicode` feature | PARTIAL | Step 3 per-char display width modelled on unicode-width: wide/fullwidth/emoji=2, combining/ZWJ/ZWNJ/VS=0, Bangla spacing vowel signs=1, া/ু/ূ/ৃ/virama=0; wired into help alignment/wrapping, Bangla/CJK/emoji/combining tested (বাংলা=3, শিক্ষা=4, 中文=4, 😀=2); approximation, not full unicode-width 0.2 table; no grapheme/sequence width — Step 4 E measured and decided document-only (matches clap per-char sum; table below) |
| Debug asserts | builder misuse panics | PARTIAL | Step 3: duplicate id/long/short/subcommand, self-conflict/requires, unknown targets, required+default, exclusive+required, group unknown arg; panic-style error exit 101 (not a real panic), `debug_asserts(false)` disables; tested |
| OsString / InvalidUtf8 | `value_parser!(OsString/PathBuf)`, `get_one::<OsString>` | PARTIAL | Step 4: `value_parser_os_string()` / `value_parser_path_buf()`, `get_one_os` / `get_many_os_at`, `OsString` byte API (`len/byte_at/is_valid_utf8/to_nijlekha/eq_lekha`); non-UTF8 argv bytes preserved end-to-end (shell-tested `\377\376a`); String-typed args reject invalid UTF-8 with upstream `InvalidUtf8` wording/kind/exit 2, tested; `default_value_os`/`default_values_os` MISSING (defaults are UTF-8 strings; env invalid UTF-8 for OsString args untested) |

## Step 3 movement

All five Step 3 directions ran: **A exactness** (wording/order/
Jaro/smart-usage/completion-structure; measured against real
clap 4.6.10 with a /tmp harness — see below),
**B derive growth** (Pirbaba tool, wider schema, typed struct),
**C remaining builder surface** (mut_arg, default_value_if,
last, trailing_var_arg, external subcommands, remove/try_get/
get_occurrences, debug asserts, Styles, dynamic completions,
get_matches_from/no_binary_name/ignore_errors,
args_conflicts_with_subcommands, multicall), **D Unicode
width**, **E release hygiene** (0.3.0, CHANGELOG,
.gitattributes, fresh-directory consume check, topics;
`.arg()` still blocked, CL11). Rows that moved: adding-args
(mut_arg), parsing-rest, defaults-rest, last/trailing,
subcommand rules, ArgMatches-rest, errors-format, styling,
derive, completions (dynamic), Unicode width, debug asserts —
MISSING rows left: ValueEnum, macros, OsString.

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

## Step 4 movement

All six Step 4 directions ran on released Pirbaba 0.11.0
(0.12 not released at ship; re-pin checklist in
[REPIN_0_12.md](REPIN_0_12.md)):
**A completion/man byte-exactness**, **B derive chunked
structs** (see DERIVE_DESIGN.md), **C exactness residue**
(long-help next-line format, validation ordering,
args-conflicts wording, hidden possible values, smart usage),
**D OsString/macros/ValueEnum**, **E sequence-width decision
(document-only, below)**, **F release hygiene** (0.4.0).
MISSING rows left: none of ValueEnum/macros/OsString remain
MISSING — all three are PARTIAL (see rows); remaining MISSING
surface is inside PARTIAL rows (`*_mut` entry variants,
`default_value_os`, `value_parser!`, native derive CL20,
man per-section render API).

Measured exactness (Step 4 harness, scratch only, not
committed): real clap 4.6.10 (clap_builder/clap_complete/
clap_mangen path deps on upstream) vs pirbaba-clap, four
command trees (gen = generate demo, demo = demo_en,
gitish = verbose+add/status, nested = global config/colour
possible-value help+hide, remote alias r/rem, nested add
alias a, list alias ls, help contexts), 13 outputs per tree
(help-short, help-long, err-unknown, err-missing-value,
err-missing-required, err-bad-sub, version, man, bash, zsh,
fish, elvish, powershell), COLUMNS=100, NO_COLOR=1.
Diff lines (`<`+`>` count) before Step 4, totals over trees:
help-short 16, help-long 88, err-unknown 0,
err-missing-value 0, err-missing-required 6, err-bad-sub 0,
version 0, man 15, bash 652, zsh 549, fish 180, elvish 271,
powershell 307 — **grand 2084**. After Step 4: **every
tree/output pair diff 0, grand 0** (byte-identical on these
measured trees; nested bash 292 lines, zsh 270, fish 80,
elvish 121, powershell 145, man 47). This is not a universal
snapshot-parity claim beyond the measured trees/features.

### E: sequence-aware width decision (document-only)

Current model is per-char width sum, which is what clap does
(upstream textwrap sums `UnicodeWidthChar`; it never uses
sequence width). Measured 2026-12-21, wcwidth 0.9.6 sequence
width vs pirbaba-clap/clap per-char sum:

| Sequence | per-char (ours = clap) | sequence (wcwidth) |
|---|---:|---:|
| ক্ষ | 2 | 2 |
| স্ত্র | 3 | 2 |
| শিক্ষা | 4 | 4 |
| বাংলা | 3 | 4 |
| 👨‍👩‍👧 (ZWJ family) | 6 | 2 |
| 🏳️‍🌈 (ZWJ flag) | 4 | 2 |
| 🇧🇩 (regional indicators) | 2 | 2 |
| 👍🏽 (skin tone) | 4 | 2 |
| e + U+0301 | 1 | 1 |
| 1️⃣ (keycap) | 1 | 2 |

Decision: **keep per-char, no opt-in sequence mode yet.**
Sequence width would deviate from clap (the parity target),
Bangla has no single terminal truth (the three models
disagree on বাংলা/স্ত্র), and a partial ZWJ-only collapse
would be neither parity nor terminal truth. The regional-
indicator 2 is an accident in our favour (1+1), documented,
not fixed. If terminal truth is ever chosen over parity, the
shape would be an opt-in `cl_str_width_seq` + Command flag,
default off (estimated 150–250 lines); Command slot 65 stays
reserved for it, unused.

## Proposed Step 5 gates (user chooses)

1. **Pirbaba 0.12 re-pin** — when released: restore `.arg()`
   (CL11), verify/remove workarounds CL12/CL19/CL22–CL29 by
   repro against the released compiler
   ([REPIN_0_12.md](REPIN_0_12.md)).
2. **Exactness beyond measured trees** — man synopsis with
   override_usage/required groups/headings, per-section man
   render API, completion trees with headings/styles/colour,
   dynamic-completion protocol parity.
3. **Derive depth** — native derive if Pirbaba gains
   attributes/expansion/reflection (CL20); schema
   `default_value_os`/ValueEnum fields; String-twin struct.
4. **OsString residue** — `default_value_os(s)`, env invalid
   UTF-8 for OsString args, `try_get_one` downcast errors.
5. **Macro residue** — `value_parser!` equivalent; literal
   `arg!(-n --name)` if CL28 lands.
6. **Sequence-aware width opt-in** — only if terminal truth
   is chosen over clap per-char parity (table above).

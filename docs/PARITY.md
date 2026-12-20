# Parity — pirbaba-clap vs clap 4.6.10 (upstream @275db34)

Steps 1+2+3 are **builder API + validation/typed/introspection +
completions (AOT + dynamic) + man pages + polish + derive
codegen (Pirbaba tool, typed-struct form) + exactness pass +
remaining builder surface + Unicode width**. Package 0.3.0.
This is still not full clap parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated test.
MISSING = not implemented.

Scale check (measured at Step 1): upstream `Command` has 216
pub fns, `Arg` 134, `ArgMatches` 31. This library covers the
slice below in one file, `src/lib.prr` (~7,100 lines), plus
`tools/derive/main.prr` (~2,100 lines).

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
| Possible values | `value_parser(PossibleValuesParser::new([...]))` | PARTIAL | semantics DONE via `possible_value(v)` per value; spelling differs (upstream has no `Arg::possible_values` in 4.6) |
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
| ValueEnum | `#[derive(ValueEnum)]` | MISSING | possible values substitute |
| env | `.env("VAR")` | DONE | CLI > env > default + `value_source == CLAP_SOURCE_ENV` tested; `hide_env_values` implemented |
| Conflicts / requires / exclusive | | DONE | `conflicts_with(_all)`, `requires(_all)`, `required_unless_present` (+any/all implemented), `exclusive` tested |
| Arg groups | `ArgGroup` | DONE | new/args/required/multiple/conflicts_with/requires; required, multiple(false), requires tested |
| Aliases (arg/subcommand) | `alias`, `visible_alias`, … | DONE | parse + visible-alias help tested; canonical subcommand name stored |
| Hide | `hide`, `hide_default_value`, … | PARTIAL | `hide` + hide_default/possible/env implemented |
| Global args / propagate_version | | DONE | global after subcommand + merged to parent tested; propagate_version tested |
| arg_required_else_help | | DONE | + `subcommand_required` (help to stderr, exit 2) |
| Disable auto flags | `disable_help_flag`, `disable_version_flag`, `disable_help_subcommand` | DONE | all tested |
| Inference | `infer_long_args/subcommands` | DONE | unique-prefix + ambiguous-prefix error tested |
| Subcommand rules | `args_conflicts_with_subcommands`, multicall, external | PARTIAL | `args_conflicts_with_subcommands` (options + positionals), `multicall` (argv[0] basename dispatch), `allow_external_subcommands` (raw args under `""`) DONE Step 3, tested; args-conflicts error wording not upstream-exact |
| ArgMatches reads | `get_one/get_flag/get_count/get_many/subcommand` | DONE | out-param copies (CL3); English `_string` + Bangla variants |
| ArgMatches, rest | `get_occurrences`, `remove_*`, `ids`, `index_of`, `try_get_*` | PARTIAL | `ids_count/at`, `index_of`, `get_occurrences_count/at` + Step 3 `get_occurrences`, `remove_one/remove_many`, `try_get_one/try_get_many` tested; `try_get_*` returns tri-state 1/0/-1, not `Result<Option<T>>` (CL3) |
| Introspection getters | `get_arguments/get_subcommands/…` | PARTIAL | count+at for args/subcommands/groups; arg id/long/short/help/required/action/possible values; command name/version/about/bin_name; tested subset |
| Errors: exit behaviour | `Error::exit()` stderr+2, help/version stdout+0 | DONE | |
| Errors: kinds | `ErrorKind` set | PARTIAL | UnknownArgument, InvalidValue, EmptyValue, MissingRequiredArgument, InvalidSubcommand, MissingSubcommand, DisplayHelp/Version, TooManyValues, ArgumentConflict, WrongNumberOfValues, NoEquals reachable; rest MISSING |
| Errors: format | usage line, tips, "For more information…" | PARTIAL | Step 3 exactness: Jaro >0.7 suggestions (upstream pool incl. hidden), exclusive distinct message, conflict subject/order/multi-list + group unroll, defaults never trigger/satisfy/excuse (env does), ambiguous inference = unknown + similar tip, bool `[possible values: true, false]`, boolish `value was not a boolean`, Rust parse suffixes, smart usage for conflicts/missing-required; remaining gaps: unknown-long smart usage, args-conflicts wording, full validation ordering, hidden possible-value help/hide |
| Styling/colour | `color`, `Styles`, `ColorChoice` | PARTIAL | `color(...)` + Step 3 full `Styles` (header/usage/literal/placeholder/error/valid/invalid) as ANSI SGR code strings, not upstream `anstyle` types; header/error/literal/placeholder wired + tested, valid/invalid defined/defaulted |
| value_hint | | PARTIAL | stored + getter tested; drives bash/zsh/fish file/dir completion; full hint set is a subset |
| Macros | `command!`, `arg!`, `value_parser!` | MISSING | |
| Derive API | `#[derive(Parser/Args/Subcommand/ValueEnum)]` | PARTIAL | no native derive (CL20); Step 3: Pirbaba codegen tool (`tools/derive/`, Python removed), wider validated schema, generated typed struct + getters, drift + error-path + wide-schema CI tests; struct capped at 8 fields (CL26), subcommand fields flattened (CL23) — see [DERIVE_DESIGN.md](DERIVE_DESIGN.md) |
| Shell completions | `clap_complete` AOT + dynamic | PARTIAL | AOT bash/zsh/fish/elvish/powershell; Step 3 structure/escaping closer (self-contained bash + nosort registration, zsh is-at-least/-s -S -C, fish root condition, elvish/PS blank + `-Native`); dynamic completions DONE Step 3 (`COMPLETE=<shell>` + `_PIRBABA_CLAP_COMPLETE=1` callback, protocol differs from upstream); still not byte-identical, nested/alias/help-tree contexts incomplete |
| Man pages | `clap_mangen` | PARTIAL | roff sections as before + groff check; not byte-identical (override_usage/required-groups/headings in synopsis, ordering, per-section render API still gaps) |
| Trilingual surface | (Pirbaba 1:1:1 law) | PARTIAL | Banglish core + Banglish aliases, English `_string` out-param variants + full-English demo, Bangla constructors/getters + Bangla demo; type names stay English (CL1), no overloads (CL12) |
| Unicode width | `unicode` feature | PARTIAL | Step 3 per-char display width modelled on unicode-width: wide/fullwidth/emoji=2, combining/ZWJ/ZWNJ/VS=0, Bangla spacing vowel signs=1, া/ু/ূ/ৃ/virama=0; wired into help alignment/wrapping, Bangla/CJK/emoji/combining tested (বাংলা=3, শিক্ষা=4, 中文=4, 😀=2); approximation, not full unicode-width 0.2 table; no grapheme/sequence width (matches clap per-char sum) |
| Debug asserts | builder misuse panics | PARTIAL | Step 3: duplicate id/long/short/subcommand, self-conflict/requires, unknown targets, required+default, exclusive+required, group unknown arg; panic-style error exit 101 (not a real panic), `debug_asserts(false)` disables; tested |
| OsString / InvalidUtf8 | | MISSING | UTF-8 strings only |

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

## Proposed Step 4 gates (user chooses)

1. **Completion/man byte-exactness** — nested/alias/help-tree
   contexts, value-hint table, possible-value help/hide
   storage, man synopsis groups/headings/ordering, diffed
   against upstream snapshots (needs cargo or snapshot files).
2. **Derive depth** — chunked generated structs past the
   8-field cap (CL26) with accessors; native derive if Pirbaba
   gains attributes/expansion/reflection (CL20).
3. **`.arg()` restoration** — if a Pirbaba release ships
   contextual names (CL11); currently still 0.11.0.
4. **Exactness residue** — unknown-long smart usage,
   args-conflicts-with-subcommands wording, full validation
   ordering (env-all → defaults-all), alias display audit.
5. **OsString / macros / ValueEnum** — remaining MISSING rows.
6. **Sequence-aware width** — only if terminal truth is chosen
   over clap per-char parity.

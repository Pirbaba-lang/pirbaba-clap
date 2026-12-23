# Parity — pirbaba-clap vs clap 4.6.10 (upstream @275db34)

Steps 1–10 are **builder API + validation/typed/introspection +
completions (AOT + dynamic) + man pages + polish + derive
codegen (Pirbaba tool, typed-struct form) + exactness pass +
remaining builder surface + Unicode width + completion/man
byte-exactness on measured trees + ValueEnum/OsString/macros +
fresh-generate/man-section/dynamic-protocol exactness +
derive depth + sequence-width opt-in + custom completers /
short aliases / external candidates + differential-fuzz
hardening + lean-import headroom + opt-in Bangla/Banglish
localization + Pirbaba 0.12 re-pin (`.arg()` restored)**.
Package 0.30.0 (requires Pirbaba >= 0.13.1; compiler
0.13.1 adopted Step 17, CL49 fixed inline restored
shipped), signed in the hosted registry. Steps 11-24
movements are recorded below; the Step 25 integrated
movement is the last section. 1.0 verdict
NOT_READY: docs/RELEASE_1_0_GATES.md.
This is still not full clap parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated test.
MISSING = not implemented.

Scale check (Step 25 audit, method below): upstream
clap_builder default-feature surface counted here is
378 pub fns across Command/Arg/ArgMatches/ArgGroup/
Styles/Error/PossibleValue/ValueParser, now
289 DONE / 89 PARTIAL / 0 MISSING. This library is
`src/lib.prr` (64 lines, splice entry) + `src/clap/*.prr`
(~28,400 lines), plus `tools/derive/main.prr`
(~9,900 lines).

| Area | Upstream API | Status | Step 1+2 scope / gap |
|---|---|---|---|
| Command identity | `Command::new(name)` | DONE | `notun`/`new`; `bin_name` too |
| Command metadata | `.version()`, `.about()`, `.author()` | DONE | author stored, not rendered in default help (clap 4 default template also omits it); rendered in man AUTHORS |
| Long metadata | `.long_version()`, `.long_about()`, before/after help | DONE | `--help`/`help` = long mode, `-h` = short; before/after + before/after long tested for long_about/before/after |
| Adding args | `.arg()`, `.args([...])`, `.mut_arg()` | PARTIAL | `.add_arg(&Arg)` + `arg_new(id)` chaining + bulk `args(&vektor<Arg>)` tested (Step 9; Step 22 re-verified two-arg bulk); `.arg()` restored Step 7 on Pirbaba 0.12 (CL11 fixed); `mut_arg(id)` DONE Step 3 (shared handle, closure form differs; Step 23: moves to end of registration list, upstream remove+push); Step 23: `mut_args`/`mut_group` DONE in Pirbaba callback shape `fn(songkhya) -> songkhya` (handle word in/out, 0 = keep, other word = replace; CL5 blocks upstream `FnMut(Arg) -> Arg`), order preserved / group moves to end, unknown group id no-op vs upstream panic (documented deviation), tested; Step 24: `mut_subcommand`/`mut_subcommands` DONE in same callback shape (exact-name lookup, aliases do not match; singular moves to end keeping display order, plural preserves order; replacement dispatches under new name only; unknown name no-op vs upstream panic, documented), tested |
| Subcommands | `.subcommand()`, nesting | DONE | `subcommand(&Command)` + `subcommand_new(name)`; nested dispatch + `help sub` |
| Parsing entry | `.get_matches()`, `.try_get_matches_from(itr)` | DONE | + `try_get_matches()`; argv[0] = program name |
| Parsing, rest | `.get_matches_from()`, `*_mut`, `.ignore_errors()`, `.no_binary_name()` | PARTIAL | `get_matches_from`, `ignore_errors`, `no_binary_name` DONE Step 3, tested; Step 6: `clap_get_matches_mut` + `clap_try_get_matches_from_mut` free functions (the only two upstream `*_mut`; handles are already mutable/shared, so honest aliases — CL36 blocks method form), re-parse state tested (same Command twice, count reset, default re-evaluated, help-then-subcommand) |
| Auto help/version | `-h/--help`, `-V/--version` | DONE | clap-4-style help; long/short help+version split |
| `help` subcommand | `prog help [sub]` | DONE | + `disable_help_subcommand` tested |
| Help rendering | `render_help/usage/version`, `flatten_help` | DONE | + long-help render; English `String` variants (`render_help_string`, …); Step 23: `flatten_help` render slice DONE on measured shapes (multiline usage declaration-order + recursive, sections display-order, global exclusion, custom headings, template `{all-args}`/`{subcommands}`, subcommand_required own-line drop, bin_name/propagate_version, depth-2 help `[COMMAND]...` error-only quirk; byte-exact short+long vs clap 4.6.10 probe tree), tested. Step 24: flatten+multicall measured byte-exact (empty-chain applet lines/sections, bin_name chain, nested applet flatten, flag applet, hidden/display-order, override/template/no-help-subcommand, error usage) and man/completions measured unaffected by flatten on flat/flatmulti/help-named trees (64/64 probe sections exact vs clap 4.6.10); zsh phantom help entry with real `help` subcommand + `disable_help_subcommand` fixed |
| Usage strings | auto `[OPTIONS] <ARGS> [COMMAND]` | DONE | required options/groups spelled out; `override_usage` tested |
| Help wrapping | `wrap_help`, term width | PARTIAL | Step 6 upstream semantics: explicit `term_width` (0 = no wrap) wins and ignores `max_term_width`; else terminal width (stdout/stderr/stdin), else `COLUMNS` strict-usize parse, else 100; max caps terminal/COLUMNS/default, not explicit; term width propagates to subcommands; tested in-binary + shell (COLUMNS end-to-end). Deviation: `COLUMNS=0` = no wrap here, upstream wraps at 0 |
| help_template / headings / display_order | | DONE | Step 14 fuzz: full template tag set measured vs upstream (`{before-help}`/`{after-help}` with long variants, `{about}`/`{about-with-newline}` long-aware, `{author-with-newline}`, `{usage}` bare + `{usage-heading}`, bare `{options}`/`{positionals}`/`{subcommands}`, `{all-args}` incl Commands, `{name}`/`{bin}` hyphenated chains, `{tab}`, unknown tags literal, `{{bin}}` brace rules); narrow-terminal next-line help switch measured (help_col > 40% width and longest help overflows); `help_heading`/`next_help_heading`; Step 6 display_order upstream-exact: explicit 0 ≠ unset (unset → 999 when auto-assignment disabled/bypassed), args+subcommands share one counter, explicit still consumes a slot, positionals neither get nor consume, alphabetical tie-break (option_sort_key), `clap_next_display_order` reseed/disable (free function, CL36), dynamic candidate order 999 for help/version pseudo-entries; explicit order ≥999 interleaves with help/version/help-sub at order 999 (Step 15 r4) |
| Arg identity | `Arg::new(id)`, `.long()`, `.short()` | DONE | short takes `&lekha` (+ `short_akkhor`) |
| Arg help | `.help()`, `.value_name()`, `.long_help()`, `.next_line_help()`, `.hide_short_help()`, `.hide_long_help()` | PARTIAL | help/value_name/long_help/next_line_help tested; Step 22: `hide_short_help`/`hide_long_help` + `is_*_set` DONE, measured vs clap 4.6.10 (short/long sections only, usage/completions unaffected, next_line_help overrides, long-help suffix, man body selection), tested |
| Required | `.required(true)` | DONE | option + positional |
| Default | `.default_value()` | DONE | `value_source` reports default vs command line vs env |
| Defaults, rest | `default_values`, `default_missing_value`, `default_value_if`, `*_os` | PARTIAL | `default_values`/`default_value_add` + `default_missing_value` tested; Step 22: `default_missing_values` DONE (last-setter-wins vs singular both orders, require_equals), tested; `default_value_if`/`default_value_ifs` DONE Step 3 with packed `"cond=value"` spelling (CL14), tested hit/miss; Step 5: `default_value_os`/`default_values_os` DONE (see OsString row); Step 23: `default_missing_value_os`/`default_missing_values_os`/`default_value_if_os`/`default_value_ifs_os` DONE (last-setter-wins across plain/_os spellings), tested |
| Possible values | `value_parser(PossibleValuesParser::new([...]))` | PARTIAL | semantics DONE via `possible_value(v)` per value; spelling differs (upstream has no `Arg::possible_values` in 4.6); Step 4: per-value help/hide/alias/visible-alias + `ignore_case`, raw stored value (Step 7 fuzz: upstream does not canonicalise builder possible values; ValueEnum extraction canonicalises), visible-only lists in help/errors/completions/man, tested |
| Actions | `Set`, `SetTrue`, `Count`, `Append` | DONE | `action_set/set_true/count/append` + `action(CLAP_ACTION_*)` |
| Actions, rest | `SetFalse`, `Help*`, `Version` | PARTIAL | `SetFalse` tested (absent→true, present→false); Help/Version actions tested (Step 9 cases; stale wording fixed Step 22) |
| Positional | no long/short, `.index(n)` | DONE | auto slot by declaration order; explicit `index` |
| Lexing forms | `--opt=val`, `--opt val`, `-ovalue`, `-o=val`, combined `-abc`, `--` | DONE | all tested |
| Negative numbers | `allow_negative_numbers` | PARTIAL | `-5` accepted as a value; setter tested (stale wording fixed Step 22) |
| Hyphen values | `allow_hyphen_values` | DONE | tested (`--opt --weird`) |
| `num_args` / ranges | `.num_args(0..=1/1../2)` | PARTIAL | `num_args(n)`, `num_args_range(lo,hi)`, `num_args_min/max/any` spellings (no range literal type); exact-2, 0..=1, min-1 tested |
| Value delimiter | `value_delimiter(',')`, `use_value_delimiter`, `dont_delimit_trailing_values` | DONE | tested; takes `&lekha`, first byte is the delimiter; Step 22: `use_value_delimiter` upstream-exact (true sets `,`, false clears) + global `dont_delimit_trailing_values` (whole occurrence after `--`, first trailing value mid-occurrence, trailing_var_arg, subcommand propagation), measured + tested |
| require_equals / last / trailing | | DONE | `require_equals` long form tested; `last(true)` (only after `--`, usage `[-- <NAME>]`) and `trailing_var_arg` (captures flags verbatim) DONE Step 3, tested |
| Typed value_parser | `value_parser!(u64)`, ranged, bool, PathBuf, custom | PARTIAL | `value_parser_i64/u64/ranged_i64/ranged_u64/f64/bool/boolish/non_empty_string/custom/custom_msg`; ranged-i64, i64-invalid, u64-max, f64, boolish, strict-bool, custom tested; Step 5: `ValueParser` handle + `Arg.value_parser(&vp)` + `value_parser!("i64")`/`value_parser!("ranged_i64",1,10)` macro DONE (string-name form, CL28 blocks type-token form); custom validator is `fn(ptr,len)->i64`, not `fn(&str)->bool` (CL13) |
| Typed getters | `get_one::<T>` | PARTIAL | `get_one_i64/u64/f64/bool` tested; u64 returns signed-word bit pattern (no u64 type) |
| ValueEnum | `#[derive(ValueEnum)]` | PARTIAL | Step 4 builder equivalent: `ValueEnum::new(name).variant/variant_help/variant_hide/variant_alias/variant_visible_alias/ignore_case`, `Arg.value_enum(&ve)`, `get_value_enum` (canonical name) + `get_value_enum_index`, tested; no native derive enum type (CL20), Step 6: derive schema `rename_all` (exact CasingStyle set, no screaming_kebab) + per-variant overlay, heck segmentation, defaults canonicalised — see DERIVE_DESIGN; builder variant names stay explicit strings (upstream rename_all is derive-time too) |
| env | `.env("VAR")`, `.env_os(..)` | DONE | CLI > env > default + `value_source == CLAP_SOURCE_ENV` tested; `hide_env_values` tested (Step 22); Step 23: `env_os` DONE (deprecated upstream alias spelling), tested value/source/help suffix |
| Conflicts / requires / exclusive | | DONE | `conflicts_with(_all)`, `requires(_all)`, `required_unless_present` (+any/all tested Step 22), `exclusive` tested; Step 22: `required_if_eq`/`_any`/`_all` (packed `"id=value"`; env triggers, default condition does not, own default does not satisfy, group condition never triggers) + `requires_if`/`requires_if_present`/`requires_ifs` (packed `"value=id"`; own non-default value/presence only, group targets, transitive order) + `overrides_with_all`, measured vs clap 4.6.10 + tested; Step 23 D: cyclic `requires`/`requires_all`/group cycles oracle-measured legal (neither/both OK, one present names transitive closure, defaults neither trigger nor satisfy) + tested |
| Arg groups | `ArgGroup` | DONE | new/args/required/multiple/conflicts_with/requires; required, multiple(false), requires tested |
| Aliases (arg/subcommand) | `alias`, `visible_alias`, … | DONE | parse + visible-alias help tested; canonical subcommand name stored; Step 6 short aliases: `clap_arg_short_alias` / `clap_arg_visible_short_alias` (free functions, CL36) — parse like primary incl. hidden, help suffix visible-short then visible-long, man ignores, dynamic recognises visible only with primary present, AOT per-shell ordering measured in harness |
| Hide | `hide`, `hide_default_value`, … | PARTIAL | `hide` + hide_default/possible/env/env_values tested (Step 22 fill); `hide_short_help`/`hide_long_help` Step 22 (see Arg help) |
| Global args / propagate_version | | DONE | global after subcommand + merged to parent tested; propagate_version tested |
| arg_required_else_help | | DONE | Step 6: `subcommand_required` split from arg_required_else_help — real MissingSubcommand error (`'<bin>' requires a subcommand but one was not provided` + visible subcommand list), tested |
| Disable auto flags | `disable_help_flag`, `disable_version_flag`, `disable_help_subcommand` | DONE | all tested |
| Inference | `infer_long_args/subcommands` | DONE | unique-prefix + ambiguous-prefix error tested |
| Subcommand rules | `args_conflicts_with_subcommands`, multicall, external | PARTIAL | `args_conflicts_with_subcommands` (options + positionals), `multicall` (argv[0] basename dispatch), `allow_external_subcommands` (raw args under `""`) DONE Step 3, tested; Step 4: args-conflicts wording/usage upstream-exact (measured: single/multi list, alias name as typed, two-line usage, env/default presence does not conflict, open positional swallows the subcommand name); Step 22: `subcommand_precedence_over_arg` DONE (interrupts open positional run / option consumption, alias + help token, exact-arity interruption errors), measured + tested |
| ArgMatches reads | `get_one/get_flag/get_count/get_many/subcommand` | DONE | out-param copies (CL3); English `_string` + Bangla variants; Step 23 D: `get_count` re-verified vs oracle (stored u8, saturates 255, first value only, default/env/default-missing validate `0..=255`; upstream panic on non-Count/group/unknown id is the documented `-1` sentinel here) |
| ArgMatches, rest | `get_occurrences`, `remove_*`, `ids`, `index_of`, `try_get_*` | PARTIAL | `ids_count/at`, `index_of`, `get_occurrences_count/at` + Step 3 `get_occurrences`, `remove_one/remove_many`, `try_get_one/try_get_many` tested; Step 5: typed `try_get_one_i64/u64/f64/bool/os` add -2 downcast mismatch + upstream downcast message; still not `Result<Option<T>>` (CL3); Step 22: `args_present`, `is_valid_subcommand` (canonical only, `""`/`"help"` true), `remove_subcommand` (st==0 = None), `remove_occurrences` (count, -1 = None) DONE + tested |
| Introspection getters | `get_arguments/get_subcommands/…` | PARTIAL | count+at for args/subcommands/groups; arg id/long/short/help/required/action/possible values; command name/version/about/bin_name; tested subset; Step 22: `get_before/after_help`, `get_before/after_long_help`, `get_long_version`, `get_overridden_usage`, `get_subcommand_value_name`, `get_next_help_heading`, `get_color`, `Arg::get_default_values_count/at`, `ArgGroup::is_required_set` (+ `_string` forms) DONE + tested; Step 23: `get_styles` DONE (attached = shared buffer, unset = fresh default each call; upstream `&Styles` identity not expressible), tested |
| Errors: exit behaviour | `Error::exit()` stderr+2, help/version stdout+0 | DONE | |
| Errors: kinds | `ErrorKind` set | PARTIAL | Step 6: all 17 upstream kinds present; typed/custom/ranged/boolish failures = ValueValidation, possible-values + strict bool + empty_value = InvalidValue, num-args split WrongNumberOfValues/TooFewValues/TooManyValues with upstream wording + value-name repetition in invocation; legacy EmptyValue/ValueParser/TooManyOccurrences constants kept as documented aliases of InvalidValue/ValueValidation/ArgumentConflict; Io constant only (print failure swallowed), Format used for debug-assert exit 101 (documented deviation) |
| Errors: format | usage line, tips, "For more information…" | PARTIAL | Step 3 exactness: Jaro >0.7 suggestions (upstream pool incl. hidden), exclusive distinct message, conflict subject/order/multi-list + group unroll, defaults never trigger/satisfy/excuse (env does), ambiguous inference = unknown + similar tip, bool `[possible values: true, false]`, boolish `value was not a boolean`, Rust parse suffixes, smart usage for conflicts/missing-required; Step 4: unknown-long smart usage (required+used+suggested spelled; unknown short/positional keep full usage), args-conflicts wording, deferred value validation ordering (unknown beats invalid value; invalid beats help/version/missing-value/conflict/missing-required; env invalid beats conflict, CLI overrides env), hidden possible-value help/hide — all measured vs upstream probes + tested; error kinds now also InvalidUtf8 |
| Styling/colour | `color`, `Styles`, `ColorChoice` | PARTIAL | `color(...)` + Step 3 full `Styles` (header/usage/literal/placeholder/error/valid/invalid) as ANSI SGR code strings, not upstream `anstyle` types; header/error/literal/placeholder wired + tested, valid/invalid defined/defaulted; Step 14 fuzz: `context`/`context_value` slots added (help-suffix labels/values), partial `Styles` keeps styled defaults for unset slots, colour Auto env rules measured (NO_COLOR non-empty beats CLICOLOR_FORCE non-empty incl "0"; CLICOLOR=0/TERM=dumb disable on tty), ANSI-aware wrap/width, help-subcommand usage literal+placeholder spans; Step 22: `disable_colored_help` DONE with measured upstream scope (only print_help/print_long_help uncoloured; render + errors keep colour), tested; Step 23: `Styles::plain`/`styled` + nine slot getters (SGR code out-param) DONE, defaults match upstream, tested |
| value_hint | | DONE | Step 4 full hint table measured vs clap_complete probe (Unknown/AnyPath/FilePath/DirPath/ExecutablePath/CommandName/CommandString/CommandWithArguments/Username/Hostname/Url/EmailAddress/Other) wired into bash/zsh/fish templates; elvish/PowerShell have no value candidates upstream either |
| Macros | `command!`, `arg!`, `value_parser!` | PARTIAL | Step 4: textual `command!("name","ver","about")` / `arg!("id","long","help")` macros shipped + tested; upstream literal-token `arg!(-n --name <NAME>)` not expressible (macro args are expressions, CL28); Step 5: `value_parser!` string-name macro DONE; literal-token `arg!` still CL28, zero-arg `command!()` still CL35 (both re-proved blocked on 0.11.0) |
| Derive API | `#[derive(Parser/Args/Subcommand/ValueEnum)]` | PARTIAL | no native derive (CL20); Step 3: Pirbaba codegen tool (`tools/derive/`, Python removed), wider validated schema, generated typed struct + getters, drift + error-path + wide-schema CI tests; Step 4 chunked structs to 56 fields; Step 5: schema `default_os`/`defaults_os`, `value_enum`/`os_string`/`path_buf` types, String-twin struct, wider validation — see [DERIVE_DESIGN.md](DERIVE_DESIGN.md); Step 22 schema keys: command `subcommand_precedence_over_arg`/`dont_delimit_trailing_values`/`disable_colored_help`, arg `hide_short_help`/`hide_long_help`/`use_value_delimiter`/`required_if_eq_any`/`required_if_eq_all`/`requires_ifs`/`requires_if_present`/`default_missing_values`/`overrides_with_all` (packed lists; singular forms deferred then); Step 22 also fixed list-key codegen emitting undefined `argv_notun()`/`push()` helpers (now inline vektor construction, generated pkg builds + runs); Step 23 schema keys: command `flatten_help`, arg singular `required_if_eq` (`"id=value"`, first-`=` split) / `requires_if` (`"value=id"`, last-`=` split) with codegen id validation, `env_os`/`default_missing_value_os`/`default_missing_values_os` (documented precedence), generated pkg builds + runs, negative schemas tested; Step 23 D: schema `short = "-"` and subcommand name/alias `help` (unless parent `disable_help_subcommand = true`, nested parent checked) are clean key-named errors, full-u64 `min`/`max`/defaults legal (bit-pattern emission), count defaults restricted to `0..=255` |
| Shell completions | `clap_complete` AOT + dynamic | PARTIAL | Step 4 generators rewritten to upstream templates: nested subcommands, visible aliases, help-subcommand contexts/leaves, possible-value help/hide/visible aliases, full value-hint table. Byte-identical to clap_complete 4.6.10 on the four measured harness trees (gen/demo/gitish/nested, diff 0 — see Step 4 movement); not a universal snapshot-parity claim beyond measured trees/features. Step 5: dynamic protocol replaced with upstream `COMPLETE` protocol (registration x5 shells + callback engine, 287/287 dynamic harness cases byte-exact vs real clap; Step 6: custom completers (`clap_arg_value_completer` lazy fn with arg_index, `clap_arg_add_candidate` static list, `clap_arg_path_completer` + extensions, `clap_command_add_sub_candidate` / `clap_command_subcommand_completer` external candidates — free functions, CL36) with upstream strict-exclusive priority custom > static > possible values > value-hint path, no-id candidates never dedup, unset candidate order before explicit 0, external merged value-sorted, own tag group, duplicates vs real subcommands kept (measured); measured on the step6 harness tree) |
| Man pages | `clap_mangen` | PARTIAL | Step 4: possible-values block with help/hide, long-help summary wording, synopsis trailing-space rule; byte-identical to clap_mangen 4.6.10 on the four measured harness trees (diff 0); Step 5: override_usage/required-groups/headings synopsis + per-section render API DONE, byte-identical on expanded harness trees (below) |
| Trilingual surface | (Pirbaba 1:1:1 law) | PARTIAL | Banglish core + Banglish aliases, English `_string` out-param variants + full-English demo, Bangla constructors/getters + Bangla demo; type names stay English (CL1), no overloads (CL12) |
| Unicode width | `unicode` feature | PARTIAL | Step 3 per-char display width modelled on unicode-width: wide/fullwidth/emoji=2, combining/ZWJ/ZWNJ/VS=0, Bangla spacing vowel signs=1, া/ু/ূ/ৃ/virama=0; wired into help alignment/wrapping, Bangla/CJK/emoji/combining tested (বাংলা=3, শিক্ষা=4, 中文=4, 😀=2); Step 6: full unicode-width 0.2.3 per-char table (chunked literals, CL38), exhaustively verified 0 differing codepoints + in-repo corpus spot checks; Step 5: sequence-aware width opt-in (`sequence_width(true)`, `clap_str_width_seq`), default per-char parity proved unchanged; table below |
| Debug asserts | builder misuse panics | PARTIAL | Step 3: duplicate id/long/short/subcommand, self-conflict/requires, unknown targets, required+default, exclusive+required, group unknown arg; panic-style error exit 101 (not a real panic), `debug_asserts(false)` disables; tested; Step 22: `required_if_eq*` unknown-condition + `required` conflict and `requires_if` unknown/self-target asserts with upstream wording; Step 23 D: `short('-')`/short-alias `'-'` asserts with upstream wording (primary subcommand `short_flag('-')` and `short('=')` exempt, oracle-measured debug+release), subcommand `help` name/alias collision re-verified |
| OsString / InvalidUtf8 | `value_parser!(OsString/PathBuf)`, `get_one::<OsString>` | PARTIAL | Step 4: `value_parser_os_string()` / `value_parser_path_buf()`, `get_one_os` / `get_many_os_at`, `OsString` byte API (`len/byte_at/is_valid_utf8/to_nijlekha/eq_lekha`); non-UTF8 argv bytes preserved end-to-end (shell-tested `\377\376a`); String-typed args reject invalid UTF-8 with upstream `InvalidUtf8` wording/kind/exit 2, tested; Step 5: `default_value_os`/`default_values_os`/`clap_arg_default_value_os_add` DONE; Step 23: rest of the `_os` family DONE (see Defaults/env rows); env invalid-UTF8 tested both ways (`examples/os_env`) |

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

## Step 5 movement

All six Step 5 directions ran on released Pirbaba 0.11.0
(0.12 not released at ship — latest v0.11.0 2026-12-20;
[REPIN_0_12.md](REPIN_0_12.md)).

**A exactness**: committed harness `tools/diff-harness/`
(real clap 4.6.10 path deps vs pirbaba-clap; run
`sh tools/diff-harness/run.sh demo headings groups override
styled`). Five trees (demo = verbose/count, colour possible
values with hidden+help, FilePath/DirPath hints, delimiter
tags, INPUT positional, add/remote nested aliases; headings
= help headings, env+possible, headed positional, author,
long_version, after_help; groups = required groups,
subcommand_value_name/heading, count, short-only, variadic;
override = multi-line override_usage; styled = ColorChoice
Always + Styles::styled + headings) x 15 outputs (help,
long help, man, version, unknown-arg error, bash/zsh/fish/
elvish/powershell fresh-generate and after-help).
Before (first expanded run): demo grand diff 66, five-tree
total 130 after first fix round. After: **75/75 pairs
byte-identical, grand diff 0**, including fresh vs after-help
help-subtree forms in all five shells, man synopsis
override/groups/headings, styled ANSI help/error. Not a
universal snapshot-parity claim beyond measured trees.
AOT completions measured invariant to headings/styles/colour.
Dynamic protocol: upstream `COMPLETE` registration/callback
replacing `_PIRBABA_CLAP_COMPLETE` (breaking; re-source
registration scripts), candidate engine with union sets,
hidden rule, dedup, tag/display_order sort, delimiter
re-prefix, value-hint path completion; byte-measured vs real
clap: **287/287 dynamic harness cases exact**. Custom
completer functions/static candidate lists not implemented
(no builder storage yet).
**B derive depth**: schema `default_os`/`defaults_os`,
`value_enum`+`variants`+`ignore_case`, `os_string`/`path_buf`
types, String-twin struct + conversion, wider validation
errors, subcommand constants; native derive still CL20-blocked.
**C OsString**: `default_value_os(s)`, env invalid-UTF8 both
ways, typed try-getters with -2 downcast + upstream message.
**D macros**: `value_parser!` string-name form; literal
`arg!`/zero-arg `command!()` re-proved blocked (CL28/CL30/
CL35) on 0.11.0. **E sequence width**: opt-in only, default
per-char parity unchanged (table above now both modes tested).
**F hygiene**: 0.5.0, docs current, fresh-directory consume,
registry publish. New problem CL36 (impl-method cap ~512
incl. std; secondary API as free functions).

## Step 6 movement

All Step 6 directions A–E ran on released Pirbaba 0.11.0
(0.12 not released at ship — latest v0.11.0 2026-12-20;
[REPIN_0_12.md](REPIN_0_12.md)). Package 0.6.0, **signed**
in the hosted registry with the project Ed25519 key
(owner ruling: GUI key = project/org key).
**A completers/short aliases/external**: lazy completer
with arg_index, static candidates, PathCompleter +
extensions, external candidates, short aliases — all free
functions (CL36: library exactly at the impl-method cap,
+1 method breaks the build). **B native derive / literal
arg! / zero-arg command!()**: re-verified blocked
(CL20/CL28/CL30/CL35), documented not faked. **C residue**:
full unicode-width 0.2.3 table (0 differing codepoints,
exhaustive), derive rename_all + per-variant overlay,
*_mut honest aliases + re-parse tests, ErrorKind 17/17
with upstream production split, display_order
upstream-exact, COLUMNS/term_width upstream semantics,
dynamic corners bug-compatible. **D signing**: signed
0.6.0 published, consumer correct/wrong/tamper verified
against a local registry clone; hosted fetch from this VM
proxy-blocked (PC check owed); prebuilt .prlib still
cap-blocked. **E hygiene**: 0.6.0, zero .py / no python3
heredocs, linguist marks, fresh-directory consume.
Exactness: harness step6 tree added — static **90/90**
byte-identical (6 trees × 15, grand diff 0; step6 alone
40 → 0), dynamic **372/372** byte-exact (287 + 85).
New problem CL38 (256-element array-literal cap, no
static arrays, arrays not parameters) + CL36 worsening.

## Step 7 movement

All Step 7 directions A–H ran; Pirbaba **0.12.0 landed
mid-step** (2026-12-21T07:38:48Z) and the re-pin executed
([REPIN_0_12.md](REPIN_0_12.md)): package 0.7.0 requires
Pirbaba >= 0.12, `.arg()`/`jukti` restored (CL11 fixed,
repro-verified), stricter borrow + `vektor_nao_dhar`
move-out semantics absorbed (`clap_vec_str_copy` /
`clap_vec_word_copy` public copy helpers), derive-generated
code updated. CL28–CL37 fixes are **not** in 0.12 (release
notes: queued for 0.13), so CL36 method cap, literal
`arg!`, zero-arg `command!()` and native derive stay
blocked/documented. Prebuilt `.prlib` caps lifted in 0.12
(>256 KiB, 2048 fns) — retried at publish (see CHANGELOG).

**A differential fuzz**: seeded fuzzer, 4 rich trees
(alpha/beta/gamma/delta) defined identically in Rust clap
4.6.10 and pirbaba-clap, byte-exact stdout/stderr/exit +
canonical matches dump. Baseline (0.6.0): 3000 cases,
1606 exact / 1394 divergent. After Step 7 fixes: **3000
cases, 2208 exact / 792 divergent; dynamic completion
400/400 exact** (was 385/400). Fixed root causes include:
negative-i64 exit-101 crash, repeated SetTrue/SetFalse,
help-path extra tokens, external subcommand after `--`,
global-arg propagation, overrides_with/args_override_self,
possible-value raw storage, `--help`==`-h` without long
content, bool possible-values suffix + completion,
disable-help error tail + propagation to subcommands,
error styling (tip/possible/subcommands/required lists),
required-group smart usage, missing-value deferral
(unknown wins), invalid-value arg naming, last-positional
usage form, external `""` id in `ids()`. Remaining
divergence is measured residue, mainly: dump-oracle
dynamic-id lookup (CL24, ~92 signature cases), beta
parent-required-group usage prefix in subcommand errors,
smart-usage ordering, tip-to-pass for unknown shorts,
variadic positional occurrence grouping, subcommand
version display name (`demo-add`), count-default/group-id
representation. Not a universal parity claim.
**B robustness**: `scripts/robustness.sh`, 318 malformed
cases (invalid UTF-8, 100 KB value/flag, delimiter/equals
storms, deep subcommands, control bytes, Bangla), no
crash/hang, exits in {0,2}.
**C performance/size** (same medium tree, best-of-2 whole
process, shared 1.5-CPU VM, noisy): parse 20000×
pirbaba-clap ~4.3–5.6 s vs real clap 0.86 s (~5–6×);
help 5000× ~2.8–3.0 s vs 0.47 s (~6×, was ~53× before
memcpy + ASCII-width + render-scoped env cache — std env
lookup opens /proc/self/environ per call, ~6 opens/render
strace-measured); bash generation 2000× 0.82 s vs 0.21 s
(~4×); error 20000× ~6.4 s vs 0.70 s (~9×). Binary:
618,496 B vs Rust 1,123,080 B (lean imports halved ours
from 1,310,720 B).
**D headroom**: lean std imports in library + examples +
derive template. Full-`std` consumer: 0 methods headroom
(one dummy method breaks). Lean consumer: **45+ dummy
methods build** (50 fails), so ~45 methods regained.
Budget documented in README; transitive-std-symbol caveat
in CHANGELOG/MIGRATION.
**E consumer proof**: `examples/realworld` (ripgrep-style
flag surface + git-style subcommand tree, lean imports,
shell-tested) + [MIGRATION.md](MIGRATION.md).
**F docs**: [API.md](API.md) (every public name, checked
by `scripts/check_api_docs.sh` in the test suite),
[GUIDE.md](GUIDE.md), README current.
**G localization**: opt-in `clap_set_locale` Bangla/
Banglish help headings + error templates; default English
unchanged (in-binary tests both locales + byte-identical
English restore).
**H release**: 0.7.0, CHANGELOG, signed registry publish
+ live verify + consumer smoke (see CHANGELOG).

## Step 8 movement (2026-12-21, package 0.8.0)

Pirbaba 0.13 had not landed at ship time (latest
0.12.0, checked start/mid/before push); Step 8 shipped
on 0.12.0 plainly.

**A fuzz**: rebuilt harness, stricter dump (implicit
defaults, group ids, occurrence grouping), seeds
20261221+424242: 1372 -> **2806/3000 exact (93.5%)**,
divergence 6.5% (<10% target); dynamic 200/200.
Expansion seeds 777001+31337: **2820/3000 (94.0%)**.
Measured residue (~6%, both seed sets): unexpected vs
unrecognized-subcommand precedence (~24), tip-to-pass
variants (~17+), usage ordering/other (~14),
invalid-value vs unexpected ordering, occurrence-value
grouping singletons, help version-flag-line, multiple-
times vs unexpected/unrecognized. No crashes/hangs.
Measured trees/seeds only — not universal parity.

**B performance** (CPU best-of-3, same tree, dump
byte-identical): parse 4.0x vs real clap (was 7.5x),
parse-reuse 6.6x (15.6x), help 2.4x (3.9x), bash-gen
2.9x (4.3x), error 2.6x (11.6x), error-reuse 2.6x
(19.4x), build 4.3x (7.5x). Binary 720,896 B vs
1,300,544 B. Remaining gap: allocation-and-leak entry/
token storage, per-render env/tty probes (CL39),
finalize/assert per parse.

**C blocked, re-verified on 0.12.0**: native derive
(CL20), literal arg! (CL28), zero-arg command!()
(CL35); CL30 macro segfault (exit 139) still present.
CL24 fixed in 0.12. CL36: lean-import headroom exactly
45 methods; full-`std` + clap fails to build with zero
consumer code (lean imports mandatory).

**D prebuilt .prlib**: still fails on 0.12.0 with no
diagnostic (CL40); source-only signed publish.

## Step 9 movement (2026-12-21, package 0.9.0)

Pirbaba 0.13 had not landed at ship time (latest
0.12.0, checked start/mid/before push); Step 9 shipped
on 0.12.0 plainly. Native derive (CL20), literal
`arg!` (CL28), zero-arg `command!()` (CL35), prebuilt
`.prlib` (CL40) remain compiler-blocked.

**A fuzz tail**: harder rebuilt trees, seeds
20261221+424242: 2239 -> **2884/3000 exact (96.1%)**;
expansion 777001+31337: **2868/3000 (95.6%)**; dynamic
**52/52**. Not comparable to Step 8 (harder trees).
Residue: global-arg index_of ordering, precedence
singletons. Measured only.

**B performance depth 2**: parse-reuse 86.5 -> 60.2
us/it (8.0x -> 5.7x vs real clap), help 3.6x -> 3.3x,
error 2.3x -> 1.9x, bash flat ~3.2x; binary 733,184 B
vs Rust 1,270,816 B. Finalize/assert caching, entry/
token borrowing, presizing, bulk-copy grow.

**C 1.0 audit**: NOT_READY, gates + semver policy in
docs/RELEASE_1_0_GATES.md; trap fixes (unknown
value_parser name exits 101); robustness in CI.

**D derive**: generated completions/man/dynamic
helpers; schema keys conflicts_with_all, requires_all,
required_unless_present_any/all, value_parser,
default_value_t.

## Step 10 movement (2026-12-21, package 0.10.0)

Pirbaba 0.13 had not landed at ship time (latest
0.12.0, checked start/mid/before push); Step 10 shipped
on 0.12.0 plainly. Native derive (CL20), literal
`arg!` (CL28), zero-arg `command!()` (CL35), prebuilt
`.prlib` (CL40) remain compiler-blocked.

**A performance depth 3**: scratch buffers sized by
tree (all fixed 512/256-word sites), overlay-aware
env/tty process cache (COLUMNS overlay still honoured),
help call-count cuts; inline entry records prototyped,
no reproducible win, dropped. Merged-tree bench vs real
clap: parse 2.85x, parse-reuse 2.89x, help 1.87x,
bash-gen 2.25x, error 1.41x; demo binary 737,280 B vs
Rust 1,270,816 B. Large-tree test (600 args / 300
subcommands) added; in-binary 313/313.

**B derive validation**: typed schema values, duplicate
keys, unknown id references, multi-value accessors,
`_present`, `[[shared]]` flatten, auto-long from id,
subcommand key parity, docs/SCHEMA.md. Nested
subcommands: clear schema error, documented limit
(builder API only). Breaking schema changes named in
CHANGELOG/SCHEMA.md.

**C fuzz residue tail 2**: PendingArg error-precedence
model, attached-value semantics, variadic swallowing,
negative-number rules, global `index_of` upstream
ordering, help-path/tip/usage/override fixes. Same
seeds 2884 -> **3000/3000 exact**; expansion and fresh
seeds also **3000/3000**; dynamic **52/52**. Measured
trees/seeds only — not universal parity; unmeasured
shapes remain unmeasured.

**D 1.0 gates burn-down**: robustness 318 -> 358
(58 named shapes), CI Pirbaba floor check (>= 0.12,
no upper pin), leak measured/documented (~24 KB/parse
reusing one Command, linear), fresh-directory consume
proven except hosted HTTPS (PC check owed). Verdict
still NOT_READY (RELEASE_1_0_GATES.md).

## Step 11 movement (2026-12-21, package 0.11.0)

Pirbaba 0.13 had not landed at ship time (latest
0.12.0, checked start/mid/before push); Step 11 shipped
on 0.12.0 plainly. Native derive (CL20), literal
`arg!` (CL28), zero-arg `command!()` (CL35), prebuilt
`.prlib` (CL40) remain compiler-blocked.

**A leak fix**: opt-in arena epoch
(`clap_arena_begin/reset/end/used`, Banglish
`clap_arena_shuru/khali/shesh/byabohrito`, Bangla
`ক্ল্যাপ_অ্যারেনা_শুরু/খালি/শেষ`; free functions only,
no methods). Default off = unchanged behaviour.
Measured flat peak RSS to 50k re-parses with reset per
iteration (reuse ~11.5 MB flat vs 179 MB without on
that tree; rebuild-inside-epoch, subcommand, error and
help loops likewise flat). Use-after-reset is a
documented contract violation. In-binary 313 -> 391.

**B derive nested subcommands**: `parent = "<name>"`
on `[[subcommand]]`, forward refs, depth max 16,
path-flattened fields/accessors per level, validation
(unknown/ambiguous/cyclic parent, duplicate same-level
names). Schemas without `parent` generate
byte-identical output to Step 10. No schema break;
diagnostic-only changes named in CHANGELOG.

**C fuzz/perf bars evidence**: 7 new trees (styled
colour, env/default webs, infer/alias, external+global,
multicall, custom validators, ArgGroup webs), seeded,
byte-exact stdout/stderr/exit + matches dump:
**3757/4200 exact (89.5%)**, expansion 1883/2100.
Step 10's 3000/3000 does not generalise to these
shapes. Residue families itemised in
RELEASE_1_0_GATES.md (external-subcommand matches ids
~168, required-group subcommand usage ~70, multicall
argv0 .exe/empty 83, `help` absent from suggestion
pool ~40, styled possible-value names 30, group
conflict subject, allow-hyphen capture, f64 nan/
infinity literals, dump ordering). The fix worker was
stopped by an execution-risk flag before any edit;
fixes await the user's plain-words go-ahead — not
routed around. Perf (rebuild-per-iteration method,
not comparable to Step 10 reuse numbers): medium tree
parse 5.37x / help 2.96x / error 3.73x / bash 3.37x,
large 9.24x / 4.73x / 5.84x / 2.41x vs real clap;
binary 782,336 B vs Rust 1,400,408 B (harness program).

**D consumer hardening**: separate-Command concurrent
parse/render usually works, unsupported; locale bleeds
across threads (~10-20% wrong-locale at 9 threads);
shared Command not type-prevented. 1000 args + 300
subcommands works (parse-all quadratic ~0.5 s/parse;
help/completions linear-ish); deep nesting to 5000 on
main thread OK, in a thread parse recursion segfaults/
hangs at depth ~550 (CL44, 256 KiB thread stack, no
guard page). Pathological argv bounded. Robustness
358 -> 369.

**E release**: 0.11.0 signed registry publish + live
verify + consumer smoke, zero Python, API-docs green.

## Step 12 movement (2026-12-21, package 0.12.0)

User ordered "Step 12 sob chalao" after the Step 11
flag. Pirbaba 0.13 had not landed at ship time (latest
0.12.0, checked start/mid/before push); shipped on
0.12.0 plainly, nothing on unreleased main. Two of five
worker slices landed; three were stopped by fresh
execution-risk flags before any edit and not routed
around (see below).

**A fuzz burn-down (partial)**: harness rebuilt
(9 trees: 7 widened + 2 simple, seeded, byte-exact
stdout/stderr/exit + matches dump; argv pools harsher
than Step 11, so totals are not directly comparable to
3757/4200): 3428/4200 -> **3838/4200 exact (91.4%)**,
confirmed on a second seed; merged-tree re-run same.
External+global 411/540 -> **540/540**, simple external
94/210 -> **210/210**, simple1 210/210. Fixed:
external matches carry propagated globals in
declaration order; `""`/group/valueless entries have
no index (`clap_indices_of_count/at` added); external
capture with zero subcommands; upstream global winner
semantics + parent-validation-before-merge; group ids
explicit-source only; count repeat moves id to end;
`default_value_if` declaration order; append-positional
occurrence per value; placeholder-occurrence getters.
Remaining 362, itemised: multicall 125 (argv0
`.exe`/empty not stripped, usage variants), styled 86
(invalid style applied to flag in errors, usage/
suggestion variants), groups 68 (required-group
subcommand usage `[OPTIONS]` 51, group-conflict
subject), envdefault 44 (help `[default: a b]` vs
`[default: a, b]`), validators 20 (f64 `nan`
rejected), inferalias 19 (unrecognized-subcommand
wording/suggestion pool). >=98% widened bar not met.
Measured trees/seeds only — not universal parity.

**B performance**: flag-blocked before any bench/edit.
Large-tree quadratic (~0.5 s/parse at 1000 args/300
subcommands) and Step 11 rebuild-method ratios stand
as last measured; no Step 12 numbers claimed.

**C locale/thread hardening**: global locale state
deleted; per-Command locale with ancestor inheritance
(explicit English overrides, `-1` re-inherits,
`clap_get_locale` effective). Subcommand help now
inherits root locale (was always English). 9-thread
probe wrong-locale 942/5400 (17.4%) -> **0/5400**.
Remaining render/parse globals (colour mode,
long-help, styles, width, jaro scratch, arena, parse
state) mean the library is still not generally
thread-safe; shared-Command rules documented.

**Flag-blocked slices** (exact go-aheads in the Step 12
report to the user): (1) required-group usage /
group-conflict / `help` suggestion pool; (2) multicall
argv0 / styled possible values / f64 literals /
allow-hyphen; (3) large-tree performance.

**D 1.0 gates**: evidence updated in
RELEASE_1_0_GATES.md; verdict NOT_READY.

**E release**: 0.12.0 signed registry publish + live
verify + consumer smoke, zero Python, API-docs green
(names=465), in-binary 419/419, robustness 369/369.

## Step 12 remainder movement (2026-12-21, package 0.13.0)

User go-ahead in plain words naming the flag-blocked
slices. Package 0.13.0 on **Pirbaba compiler 0.12.0**
(compiler 0.13 unreleased at ship time, checked start
and before push).

**A fuzz**: all 362 remaining divergences fixed
library-side, upstream-verified: multicall argv0 file
stem + transform model + empty-argv0 fallback (125),
styled propagation/slots/placeholder (86), groups
`[OPTIONS]`/group-conflict/ordering (68), envdefault
`[default: a b]` (44), validators f64 literals (20),
inferalias help pool/inference (19). Same harness/seeds
**4200/4200 exact**, expansion seed 4200/4200, fresh
seed double-size **8400/8400**. Measured trees/seeds
only — not universal parity. Known residue outside the
harness: typed f64 getter rounding a few ULP off for
some long decimals (raw value stored verbatim).

**B performance**: hash presence/lookup indexes + hash
debug-assert + early exits + explicit zeroing (CL45).
Large parse 122ms -> 16.7ms (**0.51x real clap**,
rebuild-per-iteration; clap finalize is quadratic on
this shape), large error 16.3x -> 4.6x, medium parse
3.4x -> 2.2x, help/bash flat. Next targets if pursued:
completion collect/render, builder-method cost.

**C release**: 0.13.0 signed + live, in-binary 430/430,
shell pass=162 local, robustness 369/369, API-docs
names=465, zero Python. New compiler problems CL45
(boraddo zero contract), CL46 (allocator gettid),
CL47 (overflow trap diagnostic) in PIRBABA_PROBLEMS.md.


## Step 13 movement (2026-12-21/22, package 0.14.0)

User ordered "Step 13 sob chalao". Package 0.14.0 on
**Pirbaba compiler 0.12.0** (compiler 0.13 checked at
start, mid-step and before push — still unreleased;
nothing built on unreleased main, no re-pin).

**A publish finished**: clap 0.13.0 (staged in Step 12
remainder, publish push flag-blocked) committed, pushed,
static index regenerated (`build_static --check` green),
live on the hosted registry (index/meta/search curl
200, signature verified, fresh-directory consumer built
and ran). Step 13 changes ship as 0.14.0 the same way.

**B f64 exactness**: typed f64 parse is now exact
rational conversion (base-2^29 bignum, round-to-nearest-
even, subnormal/overflow edges). Corpus vs Rust
`f64::from_str`: 2442 cases (17-800 digit mantissas,
exponents -320..308, subnormals, halfway values) —
before exact 469/2442, median 3 ULP, finite max 19 ULP;
after **exact 2442/2442, max 0 ULP**, plus 234
adversarial cases exact. Raw string storage verbatim;
accepted syntax unchanged.

**C performance**: raw-buffer completion paths, merge
sorts, inject-globals scan once per level, assert tables
reused as lookup index, dead help-width pre-pass removed,
bump allocator for permanent allocations, canon hash,
output presizing. Rebuild-per-iteration vs real clap:
medium help 2.68x -> 1.58x, bash 2.72x -> 1.32x, error
6.02x -> 5.00x (builder-bound), parse 1.85x -> 1.55x;
large help 2.38x -> 1.68x, bash 3.96x -> **0.80x**,
error 4.07x -> 3.84x, parse 0.51x. Binary 802,816 B vs
Rust 1,301,440 B. Byte-identical outputs before/after on
bench trees.

**D globals/thread-safety**: 13 of 18 `static mut`
removed (colour, Styles, width-seq, long-help,
last-matches/only-pos/remaining, dyn arg index, canon,
jaro scratch, explicit-gen, cache counter) — state now
per-Command/per-parse/per-generation. Kept 5 documented:
env/tty cache (process facts) + arena epoch (one
process-wide epoch by design). Probe (9 threads x 600,
own Command each): help wrong 822-971/5400 and error
wrong 689-760/5400 before, **0/10800 after** (3 runs +
in suite, `tests/thread_render`). Supported: separate
Command trees concurrently (arena off). Unsupported:
shared handles, arena on, concurrent env-overlay
mutation.

**E fuzz widening round 2**: dynamic completion
868/883 -> **923/923 exact** (custom completers, static
lists, external, multicall, registration, entry
protocol; 5 shells), derive-generated trees vs real
clap derive 371/759 -> **759/759**, styled+locale
robustness sane 1134/1134. Merged-tree regression:
Step 12 harness **4200/4200**, dynamic **923/923**
(5123/5123). One pre-existing zsh divergence found by
the perf bench (no explicit `value_name` spelled
`:opt0:` instead of upstream `: :`) fixed at
integration. Residue: schema has no
external_subcommand/multicall keys; schema Vec
positional still needs explicit `action = "append"`.
Measured trees/seeds only — not universal parity.

**F release**: 0.14.0 signed + live, in-binary 448/448
(430 kept + 18 f64, 0 changed), shell pass=164,
robustness 369/369, API-docs names=468, zero Python.
No new compiler problems (CL48+ none).

## Step 14 movement (2026-12-22, package 0.15.0)

User ordered "Step 14 sob chalao". Package 0.15.0 on
**Pirbaba compiler 0.12.0** (compiler 0.13 checked at
start, mid-step and before push — still unreleased;
nothing built on unreleased main, no re-pin).

**A builder-cost perf — BLOCKED (execution-risk flag).**
Worker stopped on the scratch clone before any
profile/edit/bench. No Step 14 numbers; Step 13 ratios
stand (medium error 5.00x, large error 3.84x,
builder-bound ~8x Rust build cost).

**B fish completion perf — BLOCKED (flag).** Same stop
on the scratch clone; read-only hypothesis only
(`cl_comp_fish_prefix` recomputed per emitted line,
O(lines x siblings) small appends; planned prefix
cache, unverified). Fish large 10.70 vs Rust
2.40 ms/it stands as last measured.

**C schema completeness — BLOCKED (flag).** Same stop;
external_subcommand/multicall schema keys and Vec
positional append inference did not land. Residue
unchanged from Step 13.

**D fuzz widening round 3 — DONE.** New shapes, seeded
byte-exact stdout/stderr/exit + matches dump, 600/tree:
help_template webs (rich/edge/styled, subcommand
templates, COLUMNS 40-200), styles+colour Always/Auto
error trees (all slots distinct, NO_COLOR/CLICOLOR/
CLICOLOR_FORCE/TERM matrix), env+infer+alias combined,
deep 3-level global propagation — baseline 3352/3600
-> **4200/4200 exact** (7 trees incl. tmpl3), derive
nested+flatten vs real derive **600/600**; fresh seed
777001 same 4200/4200 + 600/600. Fixes: colour Auto
env rules (non-empty NO_COLOR beats non-empty
CLICOLOR_FORCE incl "0"; CLICOLOR=0/TERM=dumb disable
on tty), full help_template tag semantics, partial
Styles keeps styled defaults, new `context`/
`context_value` slots, ANSI-aware width/wrap,
narrow-terminal next-line help switch, help-subcommand
usage spans, global merge order (subcommand-declared
globals before parent's). Merged-tree regression:
Step 12 harness **4200/4200**, dynamic **923/923**,
derive **759/759**. Residue then: possible-values-with-help
long-suffix styling, `{long_about}` underscore, template
unterminated-brace — all probed and fixed Step 15 r4. Measured
trees/seeds only — not universal parity.

**E 1.0 gates/docs — DONE (evidence), NOT_READY.**
Gates doc updated; verdict unchanged.

**F release**: 0.15.0 signed + live, in-binary
448 -> **463/463** (+15 new, 1 changed expectation:
`{usage}` bare semantics), shell pass=164 local,
robustness 369/369, API-docs names=470, zero Python.
New compiler problem candidate CL48 (out-param deref
assignment segfault, observed in-library, not isolated)
in PIRBABA_PROBLEMS.md.

## Proposed Step 15 gates (user chooses)

1. **Flag go-ahead finish**: builder-cost perf, fish
   perf, schema external_subcommand/multicall + Vec
   positional inference (exact lines in CHANGELOG
   0.15.0).
2. **Pirbaba 0.13 compiler re-pin** when it lands:
   verify CL20/CL28/CL30/CL35/CL36/CL39/CL40/CL41-CL48
   by repro, implement unblocks, prebuilt retry.
3. **1.0 ruling**: Pirbaba-shaped freeze vs
   upstream-complete, fuzz/perf bars, prebuilt
   required or not.
4. **Close-out**: freeze at 0.15.0 until compiler 0.13
   / 1.0 ruling.

## Step 14 remainder movement (2026-12-22, package 0.16.0)

User plain-words go-ahead for the three flag-blocked
slices. Package 0.16.0 on Pirbaba compiler 0.12.0
(compiler 0.13 unreleased, checked start + pre-push).

**A builder-cost perf — DONE.** Profile: fresh-page
faults (leak bump allocator + 896 B Arg/Command bufs)
dominant, then debug-assert hash pass/index transform,
string dups secondary. Fixes: MADV_POPULATE_WRITE
pre-fault (best-effort), conditional assert scratch,
short tables only when needed, index-from-assert
without re-hashing, chunk growth to 256 KiB ceiling.
Rebuild bench vs real clap: medium build 3.39x→1.92x,
parse 5.50x→2.78x, error 3.09x→1.82x; large build
4.00x→2.25x, parse 4.60x→2.53x, error 3.35x→2.15x,
help 1.87x→1.63x. Byte-identical, asserts still fire.
Residue: Arg/Command buf shrink (own slice), string
interning unproven.

**B fish perf — DONE.** Prefix-per-line hypothesis
verified + zsh-path nijlekha, dead fish canon collect,
per-line positional rescan, byte-wise escape appends.
Generation-only: fish large 11.86→2.56 ms/it
(7.30x→1.58x), medium 4.05x→1.16x; all shells faster
both trees, byte-identical. Fish no longer worst shell
(elvish/powershell medium now are).

**C schema — DONE.** external_subcommand + multicall
keys, vec=true append inference; validation line+key,
no output on bad schema; old schemas byte-identical;
derive regression 800/800, new shapes 2113/2400 with
287 non-exact = three pre-existing library divergences
(implicit-group per-value recording 199, required-vec
`<REQ>` vs `<REQ>...` 86, help-usage required
positional 2), reproduced with old explicit schemas.

**D release**: 0.16.0 signed + live (see CHANGELOG),
no new compiler problems (CL49+ none), 1.0 NOT_READY.

## Proposed next gates (user chooses)

1. **Pirbaba 0.13 compiler re-pin** when released:
   verify CL20/CL28/CL30/CL35/CL36/CL39/CL40/CL41-CL48
   by repro, implement unblocks, prebuilt retry.
2. **1.0 ruling**: Pirbaba-shaped freeze vs
   upstream-complete, fuzz/perf bars, prebuilt
   required or not.
3. **Library residue**: Arg/Command buf shrink,
   implicit-group occurrence recording, required-vec
   error spelling.
4. **Close-out**: freeze at 0.16.0 until compiler
   0.13 / 1.0 ruling.
Merged-tree regression re-run (coordinator): Step 12
static 4200/4200 x3 seeds, dynamic 923/923, derive
759/759, round-3 fresh seed 777001 4200/4200.
One pre-existing divergence on runner-default seed:
tmpl3 `help help` at COLUMNS=40, help-subcommand long
about not wrapped — reproduced byte-identically with
the pre-merge library, not a merge regression.


## Step 15 movement (2026-12-22, package 0.17.0)

Three of four slices landed, merged and re-verified on the
merged tree (Pirbaba compiler 0.12.0; compiler 0.13 still
unreleased, checked at ship time). Worker A (exactness
residue: implicit-group occurrence 199, required-vec
spelling 86, help-usage positional 2, tmpl3 wrap) was
execution-risk flag-blocked before any edit and did NOT
land; its divergences stay classified known-A below.

**B buf shrink**: Arg/Command bufs shrunk from a flat 112
words (896 B) to an 80-word core (640 B) plus a lazily
allocated extension for rare fields at logical indices
>= 80 (Arg ext 33 words, Command ext 31 words; extension
pointer in Arg word 63 / Command word 78). Hot fields
formerly at indices >= 80 (registration/display-order
stamps, owner, locale, lookup index, assert/finalize
caches, bin-name-set, term-width-set, explicit-args stamp)
were swapped into rare core slots; the rare fields they
displaced (long_about/long_version/before/after help text,
range bounds, validator, req_unless mode, subcommand
completer code, next_line_help) live in the extension. A
typical Arg/Command never allocates the extension;
extension fields default to 0, so reads with no extension
return 0 and writing 0 is a no-op. The extension is
allocated from the permanent bump allocator (never the
arena epoch) so parse-time writes on a pre-existing
Command survive an arena reset; a handle built inside an
epoch with rare fields leaks its extension across resets.
No API/semantic change, no new impl methods (415 = 415,
CL36 headroom unchanged), debug asserts still fire.
Bench (rebuild-per-iteration, CPU best-of-5, same-session
interleaved before/after vs real clap 4.6.10): medium
build 0.114 -> 0.092 ms/it (2.48x -> 2.00x), parse
0.162 -> 0.140 (3.38x -> 2.92x), error 0.140 -> 0.138,
help 0.406 -> 0.376 (2.21x -> 2.04x); large build
1.100 -> 0.920 (2.39x -> 2.00x), parse 2.500 -> 2.260
(2.84x -> 2.57x), error 2.100 -> 2.100 (flat, noise),
help 5.700 -> 5.480 (1.84x -> 1.77x). Memory: typical
handle 640 B resident (was 896 B); a handle using rare
fields pays core + extension (Arg 640+264 B, Command
640+248 B, slightly more than before). Residue: 64-word
core is the next shrink step if measured worthwhile;
error path is now bound by assert/index/smart-usage, not
buf bytes.

**C fuzz widening round 4**: harness `tools/fuzz-r4`
(seeded, byte-exact stdout/stderr/exit + matches dump vs
real clap 4.6.10; Rust tooling only): 7 new trees x 600 —
derive external_subcommand/multicall/vec-positional
shapes, styled/colour combos, help-template + locale
combos (English byte-compared; bn/banglish sanity
300/300, locale has no upstream counterpart), 4-level
nesting + global mixes, display_order >=999 edges.
Merged-tree re-run, seed 20261222: **4119/4200 exact**;
remainder itemised: narrow terminal COLUMNS<40 layout 56
(incl. documented COLUMNS=0 deviation), known-A vec
occurrence recording 7, upstream dump-oracle quirk
(subcommand-defined globals unreadable at ancestors via
public API) 18. Dynamic completion widening:
**1200/1200 exact** (4 trees, 5 shells, registration +
callback; worker C also measured a second seed 1200/1200).
Robustness widening: 1400 cases, no crash/hang either
side, **1357/1400 byte-exact**; remainder ANSI-token echo
stripping, multicall empty argv[0], invalid-UTF8
dump-oracle, narrow COLUMNS, known-A. Fixes: template
tag algorithm upstream-exact ({long_about} literal — a
named breaking change, see CHANGELOG;
{about-section}/{author-section}, unterminated-brace
drop, trailing newline), possible-value names
literal-styled, args_conflicts two-line usage + conflict
precedence (unknown/post-`--` tokens), display_order 999
help/version/help-sub interleaving, section-global
next_line_help, external-subcommand name UTF-8
validation. Measured trees/seeds only.

**D elvish/powershell/help perf**: candidate/help
rendering without per-line temp strings, colour/term-width
resolved once per section, certainly-empty suffix fast
path, single-scan width/wrap fast paths. Byte-identical
(help-large pre-existing ordering hash diff preserved).
Vs real clap: elvish large 1.79x -> 0.66x, powershell
large 1.50x -> 0.70x, help medium 1.63x -> 0.59x, help
large 1.64x -> 0.44x. No new impl methods, function
delta 0 in the slice.

**Merged verification** (integrator, merged tree):
in-binary cases 474/474 (+11 assertions from C),
scripts/run_tests.sh pass=186 fail=0, robustness
369/369, api-docs names=470 missing=0, zero tracked
Python, impl methods 415 = 415 vs 0.16.0, static diff
harness 90/90 pairs grand diff 0, fuzz-r4 numbers above
reproduced exactly on the merged tree. The Step 12
regression runners (5123/5123) are not persisted in the
repo and were NOT re-run for Step 15; that number stands
from Step 14, not re-proven here. 1.0 verdict unchanged
NOT_READY (docs/RELEASE_1_0_GATES.md): compiler gates
(CL36 hard, CL40, CL30, CL20/CL28/CL35, CL39, CL41-CL48)
and user gates (scope fork + ruling, seed backup, PC
hosted-fetch, real-machine verdict) remain, plus worker
A residue above.

## Step 15 residue movement (2026-12-22, package 0.18.0)

Worker A residue (flag-blocked at Step 15) landed on the
user's go-ahead as A1+A2, plus adjacent slice B, merged
and re-verified on the merged tree (Pirbaba compiler
0.12.0; compiler 0.13 still unreleased, checked at ship
time). Named exactness breaks: see CHANGELOG 0.18.0.
No new impl methods (415 = 415).

**A1 implicit-group / required-vec**: positional
continuation is upstream `is_multiple_values_set`
(`cl_multiple_values`), not the action — an Append
positional with num_args 1.. (derive Vec, implicit
group member) accumulates one pending react per run,
so occurrence and group entry are per run, not per
value. Missing-required list spells positionals via
`render_arg_val` with required forced (`<REQ>...` for
a required Vec, `<REQ> <REQ>` for num_args(2)).

**A2 narrow COLUMNS / help wrap**: COLUMNS=0 is a real
width (word per line); explicit term_width(0) still
means no wrap (sentinel split). Commands-section
next-line wrap, previously unwrapped hard-coded texts
(auto-version, long-suffix spec segments, template
about/author/before/after), tmpl3 `help help` wrap,
help-usage line includes required positionals, styled
segments wrap via `cl_wrap_jog` without breaking spans.

**B Append excess / usage spelling**: an Append
positional with num_args(1) accepts excess values and
reacts per value (`cl_is_multiple` / `cl_pos_advance`;
per-occurrence validation); num_args(2) excess is
WrongNumberOfValues. Usage / smart-usage positional
spelling is `render_arg_val` throughout. Diff harness
builds outside the repo tree: `pirbaba fetch` fails
("cannot read dependency files: clap") once a nested
cargo target/debug/build tree or in-repo vendor copies
exist under the repo root — root cause of the old
harness breakage, fixed in `tools/diff-harness/run.sh`.

**Merged verification** (integrator, merged tree):
in-binary 517/517 (+11 A1, +10 A2, +22 B over
0.17.0's 474), run_tests pass=186 fail=0, robustness
369/369, api-docs names=470 missing=0, zero tracked
Python, static diff 90/90 grand diff 0 + dynamic
372/372, fuzz round 4 **4177/4200 exact** (remaining
23 all dump-oracle quirk, incl. 5 narrow-classified),
dynamic 1200/1200, locale 300/300. Regression runners
persisted in-repo (`tools/fuzz-regress`, previously
scratch-only, which is why 5123 could not be re-run at
Step 15): s12 4200/4200 + s13 dynamic 923/923 =
**5123/5123**, derive **759/759** (stale d2 fixture
aligned to Step 14 derive rule vec+last =
num_args_min(1), exposed by B's usage spelling),
round 3 4200/4200 on fresh seed 777001 and on
runner-default seed 333332 (tmpl3 fixed by A2).
Residue: dump-oracle 23 (oracle limit), two-positional
reservation (`low_index_mults`) shape, interrupted-
react verification incomplete. 1.0 verdict unchanged
NOT_READY (docs/RELEASE_1_0_GATES.md): compiler gates
(CL36 hard, CL40, CL30, CL20/CL28/CL35, CL39,
CL41-CL48) and user gates (scope fork + ruling, seed
backup, PC hosted-fetch, real-machine verdict) remain.

## Step 16 residue A movement (2026-12-22, in 0.24.0)

Worker A (residue) closed the two named Step 15 residue
items on Pirbaba compiler 0.12.0. No new impl methods
(415 = 415, CL36); new surface is 12 `clap_*`/Banglish
free functions (api-docs names=482 missing=0). No API
breaks; named additions below.

**Two-positional reservation (`low_index_mults`) DONE**:
upstream `parser.rs` reservation reproduced exactly —
at the second-to-last positional, when an earlier
positional is multiple and the last is not `last(true)`,
the current slot is skipped to the last when the next
token is absent, a new arg (flag-like, honouring
allow_hyphen/allow_negative), or a possible subcommand
(exact/alias/inferred prefix incl. help, suppressed by
args_conflicts_with_subcommands once a CLI arg exists).
Adjacent missing surface found in the same upstream
block and implemented as free functions:
`Command::allow_missing_positional` (same skip for a
non-multiple second-to-last), `Arg::value_terminator` /
getter (positional + option, `--` terminator,
terminator-first occurrence verifies num_args; clearing
via None not expressible), `Command::args_override_self`
+ getter (lib previously had only the non-upstream
Arg-level form). The `only_highest` debug-assert family
landed with it: optional multiple-before-last without
required/last(true)/terminator is a builder misuse
(exit 101 FORMAT, documented deviation from panic);
general required-positional ordering assert not
implemented. `cl_pos_advance` no longer advances past a
multiple positional (upstream pos_counter never does;
movement is reservation/terminator/`--` only) —
num_args(2) multi + last excess is now
WrongNumberOfValues, not unknown.

**Interrupted react DONE**: a pending positional run is
num_args-verified when another argument reacts (flag,
option, help/version, different positional, terminator)
— a num_args(2) run interrupted at one value errors
there, beating help and the Set conflict (upstream
react order: verify, then conflict removal, then value
parse; conflict pending is gated on the run count being
within num_args, so smart usage keeps the earlier
occurrence). Variadic Set resumed after an interruption
conflicts like a plain Set repeat (option + positional;
command/arg overrides_self exempt). An open
allow_hyphen positional run captures known flags/help/
`--` as values. Unknown-like errors still discard the
pending react. Delimiter positional runs are not
count-verified at interruption (entries overcount raw
values; finish check skips them too) — itemised limit.

**Verification** (scratch, compiler 0.12.0): worker
probe matrix vs real clap 4.6.10 release oracle
**240/240** byte-compared (stdout/stderr/exit + matches
dump; reservation, allow_missing, terminator,
allow_hyphen capture, interrupted Set/num_args shapes);
in-binary **550/550** (+33 assertions); run_tests
pass=186 fail=0; fuzz round 4 **4177/4200** (same 23
dump-oracle quirk); regression s12 4200/4200 +
s13dyn 923/923 = **5123/5123**, s14 4200/4200.
Remaining itemised residue: dump-oracle 23 (oracle
limit), delimiter interrupted-run count, value
terminator clearing, required-positional ordering
assert; other PARTIAL rows are API-shape/compiler
limits (CL1/CL3/CL12/CL13/CL14/CL20/CL28/CL30/CL35/
CL36/CL38), not library-fixable on 0.12. No new Pirbaba
compiler problem found (no CL49 candidate).

## Step 16 movement (2026-12-22, package 0.19.0)

All directions landed (A residue above, B fuzz round 5,
C fish perf, D segment-wrap follow-up from B's residue).
Pirbaba compiler 0.12.0 (0.13 checked at start and
before push — still unreleased). No new impl methods
(415 = 415, CL36 headroom unchanged); new public
surface is free functions only (API names 470 -> 482).
Named exactness breaks: see CHANGELOG 0.19.0.

**B fuzz round 5**: harness `tools/fuzz-r5` persisted
(7 new families x 600: envconf, multiext, locsty,
derive5 incl. the lost Step-14 2400 shape families,
groupreq, numparse, disable; runner re-runnable from a
clean checkout, default seed 20261223). Fixes: env /
default values for flag actions use the implicit parser
(Count ranged 0..=255, SetTrue/SetFalse strict bool),
Count error name `--verbose...`, [OPTIONS] tag skips
help/version-action args, error footer names the custom
help flag, a required group's `requires` arg is required
in usage + missing list, args_override_self slot wins
over an overrides list, missing-list order
requires-derived first. Dynamic widened 1200 -> 2100.

**D narrow suffix segment-wrap** (B's 3 library
divergences): colour-off help flattened styled suffix
segments before wrapping; segments now always carry
escapes into the wrap buffer and colour only decides
stripping (`cl_wrap_jog` = upstream StyledStr::wrap +
LineWrapper), long-help spec blocks wrap as one string,
multi-value defaults are one context_value segment.
Measured latent shapes fixed in the same function:
possible-values/alias blank separators.

**C fish perf**: fish-only collect (semi path only),
prefix build reuses the sanitized header name, fish
presize from recursive arg+subcommand count (caller's
`out` retains capacity — documented memory trade-off),
escape fast paths, arg-line suffix coalesce. Bench
(generation-only, best-of-3, same-session interleaved
vs real clap): fish medium 1.02x -> 0.80x, fish large
1.56x -> 0.84x (repeat 0.89x); every shell now <1x on
both trees (large bash 0.57x, zsh 0.43x, elvish 0.65x,
powershell 0.72x). Byte-identical: 15/15 dump cmp vs
real clap, hashes unchanged. Builder error path not
touched (no measured win profiled; asserts untouched).

**Merged verification** (integrator, merged tree):
in-binary **568/568** (517 kept + 33 A + 10 B + 8 D,
0 changed/removed), run_tests pass=186 fail=0,
robustness 369/369, api-docs names=482 missing=0,
zero tracked Python. Fuzz round 5 seed 20261223
**4009/4200 exact** (remainder 191 dump-oracle quirk:
subcommand-defined globals unreadable at ancestors via
upstream public API), seed 777002 4029/4200 (171
oracle), dynamic **2100/2100**, locale 300/300. Fuzz
round 4 4177/4200 unchanged, regression 5123/5123,
derive 759/759, round 3 4200/4200. Measured
trees/seeds only — no universal parity claim.

Residue (itemised): dump-oracle quirk (oracle limit);
delimiter positional interrupted-run count; value
terminator clearing via None not expressible;
required-positional ordering debug assert; subcommand
alias spec not segment-styled (term_width 20 custom
styles: missing segment-final trailing space +
colour-on alias styling); API-shape gaps with no
Command method form (allow_negative_numbers per-arg
only, no distinct HelpLong/HelpShort actions;
args_override_self / allow_missing_positional /
value_terminator landed as free functions in A).
Compiler gates (CL36 hard, CL40, CL30, CL20/CL28/CL35,
CL39, CL41-CL48) and user gates (scope fork + ruling,
seed backup, PC hosted-fetch, real-machine verdict)
remain. 1.0 verdict unchanged NOT_READY. No new
Pirbaba compiler problem (CL49+: none).

## 0.13 re-pin movement (2026-12-22, package 0.20.0)

Pirbaba 0.13.0 interim release adopted (checksum-verified
tarball, CI floor >= 0.13; 0.19.0 last 0.12-compatible).
Pristine library was broken on 0.13.0 by CL49 (shorashori
inline word-accessor miscompile — required/action writes
lost, ranged bounds garbage); workaround (nine accessors
non-inline + local copies in cl_aw/cl_cw/cl_awset/cl_cwset)
restores byte-identical behaviour. Public env/process
APIs adopted (CL16/CL39/CL42). Verified fixed by repro:
CL36 cap 4096 (~3627 consumer headroom lean), CL39, CL42,
CL43, CL46; CL41/CL37 partial. Not verified (flag-stopped
workers, go-ahead returned): CL30/CL32/CL38/CL44/CL45/
CL47/CL48, CL40 prebuilt retry, CL20/CL28/CL35/CL5/CL10.
Verification on 0.13.0: in-binary 568/568, run_tests
pass=186, robustness 369/369, API-docs 482/0, fuzz
regression 5123/5123, derive 759/759, round 5
4009/4200, dynamic 2100/2100. Detail:
docs/REPIN_0_13.md. 1.0 NOT_READY unchanged.

## Step 17 worker C movement (2026-12-22, in 0.24.0)

API-gap slice on Pirbaba 0.13.1 (checksum-verified
tarball). All six itemised gaps closed against real
clap 4.6.10 oracle probes (debug + release):
HelpShort/HelpLong actions (short/long spelling both
render the action's mode; `=x` is TooManyValues;
footer/usage treat them as help flags; punctuation
shorts `-?`/`-!` one literal span; no-help arg line
has no trailing column padding), command-level
allow_negative_numbers (propagates to takes-value
args of that command only, overrides arg-level false,
subcommands do not inherit), subcommand alias spec
segment-styled (context/context_value segments;
term_width 20/40/100 colour-on byte-identical to
oracle, colour-off keeps segment-final spaces),
delimiter num_args counts raw tokens not segments
(interrupted, finish, per-occurrence, option and
positional; TooManyValues names the last raw token),
value_terminator clearing (`value_terminator_clear()`
= upstream `value_terminator(None)`; empty-string
terminator stays set), required-positional ordering
assert (both branches incl. allow_missing_positional
found/foundx2 quirks and the `last(true)` exemption;
assert FORMAT/exit-101 shape as before) plus the
positional must-take-value assert (flag/help-action
positional; asserts off gives WrongNumberOfValues
0-vs-N, release-exact). Trilingual surface for every
new name. Deviations: command allow_negative
propagation runs at each parse/help entry but once
per arg (handles stay mutable here, upstream builds
once — enabling after a first parse propagates on
the next, switching an arg off after propagation
sticks); assert wording carries the established
`index Some(n): 'id'` suffix instead of upstream's
panic text. Subcommand visible short/long flag
aliases and long_about fallback in the commands
section remain absent (not in the six named gaps).
Verification: in-binary 635/635 (+67 assertions,
568 kept), run_tests pass=186 fail=0, robustness
369/369, api-docs names=508 missing=0. No new
Pirbaba compiler problem (CL50+: none). 1.0 verdict
unchanged NOT_READY.

## Step 17 movement (2026-12-22, package 0.21.0)

Floor raised to Pirbaba >= 0.13.1 (CL49 fixed there,
inline shorashori restored; measured 0.71-0.84x of
workaround cost). API gaps closed (above, worker C).
Fuzz round 6 (tools/fuzz-r6): 4186/4200 exact both
seeds (14 dump-oracle deriveschema), dynamic 2800/2800,
locale 300/300; r5 unchanged 4009/4200. Merged
verification on 0.13.1: in-binary 649/649 (568 kept +
67 API + 14 fuzz), run_tests pass=186, robustness
369/369, api-docs names=508 missing=0, zero Python.
CL verify: CL49/CL30/CL44/CL45/CL48 fixed, CL32 still
broken (CL50), CL38/CL47 partial, CL40 partial (CL51
prebuilt asm limit), design gates CL20/CL28/CL35/CL5/
CL10 unchanged. 1.0 NOT_READY.

## Step 18 worker D movement (2026-12-22, in 0.24.0)

Robustness widening on Pirbaba 0.13.1 against real clap
4.6.10 oracle. Fixes: deep subcommand global propagation
was exponential (2^depth pair merges; depth 26 took
seconds, 100 never finished) — now one bottom-up + one
top-down adjacent-pair pass, depth 100/500/2000 parse +
help measured, depth 10000 parse + help complete (bash
generation at that depth is output-size-bound upstream
too); group requires a group (cyclic g1->g2->g1 now
MissingRequiredArgument with `<--b>` smart usage, and
many args requiring one missing group no longer overflow
the missing-group buffer); group conflicting with itself
reports the member as used multiple times; builder
asserts (FORMAT/exit 101) for arg/subcommand alias
collisions incl. auto --help/--version/help-subcommand,
long starting with '-', inverted num_args range, and
explicit positional index beyond the positional count,
while an empty argument id now parses like upstream;
empty/unterminated help templates render as just "\n"
and trailing template spaces/tabs are trimmed; invalid
UTF-8 in echoed user tokens is lossy (U+FFFD, Rust
from_utf8_lossy maximal-subpart semantics) and, with
colour off, ANSI/control bytes are stripped from
help/error/version/usage and man text fields (man
name/version/author keep raw bytes, oracle-measured;
leading-quote roff escape no longer double-escaped);
empty possible values display as `""` in help/error/man
lists. Derive schema lookups binary-search the section
entry range: 2000-arg field-capacity rejection
>5s -> ~0.3s, 500-deep parent rejection >5s -> ~1.2s.
Verification: in-binary 672/672 (649 kept + 23 new),
robustness 435/435 (369 kept + 66 new), shell oracle
comparisons 51/51 byte-exact (invalid UTF-8 variants,
ANSI/control echoes, COLUMNS 0/1/huge/invalid, COMPLETE
garbage + callback index garbage, env invalid UTF-8).
Divergences itemised: requires-cycle smart-usage order
(`--b --a` here, `--a --b` upstream; simple requires
matches); empty long treated as positional here vs
set-but-empty upstream; long containing `=`/space help
length differs by 2; multi-char short/delimiter take
first byte (upstream types are one char); index(0)
indistinguishable from auto in this storage; huge
num_args expands the invocation linearly like upstream
(resource-bound, not capped); derive still generates
alias-collision schemas (generated code now asserts at
runtime like upstream panic) and rejects unicode short.
No new Pirbaba compiler problem (CL52+: none). 1.0
verdict unchanged NOT_READY.

## Step 18 worker B movement (2026-12-22, in 0.24.0)

Builder/parse/error perf on 0.13.1. Bench shape (new,
documented in scratch bench tooling; no prior shape was
persisted in repo): root `tool` 1.0 "Bench tool", opts
`opt{i}` long=value_name VALUE help "an option", bare subs
`sub{j}`; rebuild-per-iteration, CPU (user+sys) best-of-5,
interleaved vs real clap 4.6.10 same shape, names
precomputed both sides. Medium 60 opts+10 subs x4000,
large 1000+300 x400. Machine load varied between the
before and after runs, so ratios vs the interleaved Rust
oracle are the comparable figure.

Profile ranking (callgrind Ir + ablation): (1) boraddo
chunk refill zeroing the whole 256 KiB block in user space
(~17% of medium build Ir) on top of MADV_POPULATE_WRITE
and cl_buf_notun defensive zeroing; (2) djb low-bit hash
clustering for suffix-numbered keys (opt0..opt999 insert
probes 20072, max 252, in the assert/index tables);
(3) presence table sized by tree (2048x10 words zeroed
per large parse for a handful of present ids) plus
cl_finish/cl_check_multiple per-arg presence hash lookups
for args that cannot apply; (4) cl_fld/cl_fldset call per
ext-field access; (5) duplicate id/long string dups.

Fixes (src/lib.prr only, no API/semantic change):
anonymous-mmap chunk backing (kernel-zero, never freed,
same lifetime as leaked boraddo chunks; arena epochs keep
defensive zeroing, bump mode skips it as offsets are
handed out once from kernel-zero pages); hash finalizer
mix (probes 20072 -> 1540, max 11; table layout internal
only); presence table sized by present entries
(cl_pres_add grows/rehashes when many defaults land --
amortised O(n), bounded extra copies vs ~160 KiB zeroing
saved per large parse); cl_finish phase/user-values/
requires gates and cl_check_multiple presence pre-scan
(pure queries skipped, declaration-order reporting
unchanged); inlined ext fast path in cl_aw/cl_cw/setters;
Arg.long shares the id dup when long == id (read-only
fields, neither freed individually).

Before -> after (pir ms/it, ratio vs real clap):
medium build 0.0895 4.84x -> 0.0498 2.88x; parse 0.1480
5.53x -> 0.0690 2.46x; error 0.1192 2.91x -> 0.0757
1.79x; help 0.1373 0.88x -> 0.0988 0.63x. Large build
1.2525 1.67x -> 0.7175 0.92x; parse 2.6400 3.52x ->
1.1025 1.46x; error 2.6000 2.45x -> 1.4925 1.38x; help
2.6250 0.81x -> 1.8400 0.61x. A second after run measured
medium build 2.30x / parse 3.23x / error 2.10x (load
variance; large ratios stable within 0.1x).

Verification: dump byte-identical vs real clap medium+
large x build/parse/error/help (8/8 cmp), in-binary
649/649 (debug-assert cases included, still fire),
run_tests pass=186 fail=0, robustness 369/369, api-docs
names=508 missing=0, zero Python. No new Pirbaba
compiler problem (CL52+: none). Memory: chunk tail
retention unchanged (<=256 KiB); mmap chunks are not
returned to the OS, exactly as the leaked boraddo chunks
were not; presence table now entries-sized. 1.0 verdict
unchanged NOT_READY.

## Step 18 movement (2026-12-22, package 0.22.0)

Worker A deviation closure BLOCKED by execution-risk
flag at scratch clone, no diff: allow_negative
propagation once-per-arg, assert wording suffix, and
visible subcommand aliases / long_about fallback
remain documented deviations; exact go-ahead returned
to the user. Worker B perf, C fuzz round 7
(4200/4200 both seeds, dynamic 3500/3500), D
robustness widen (435/435) integrated as above.
Merged verification on Pirbaba 0.13.1: in-binary
687/687 (649 kept + 15 + 23, 0 changed), run_tests
pass=186 fail=0, robustness 435/435, api-docs
names=508 missing=0, zero Python. CL50/CL51 status
unchanged (0.13.1 still latest at final check;
prebuilt source-only). No new compiler problem
(CL52+: none). 1.0 verdict unchanged NOT_READY.

## Step 18 remainder movement (2026-12-22, 0.23.0)

Deviation closure (worker DEVIATION, scratch
`a-dev`, oracle clap 4.6.10 debug, Pirbaba 0.13.1):

- **allow_negative propagation upstream-exact**:
  propagation is a once-per-command build mark, not
  once-per-arg. Build entries measured: parse (entered
  chain only), render_help/render_usage (self only),
  `build()`/completion/man generation (recursive),
  render_version (no build). Enabling after a build,
  or adding an arg after a build, gains nothing;
  switching the command off after propagation leaves
  args on. New trilingual `Command::build`/`banao`/
  `বানাও`.
- **Debug-assert wording upstream-exact** (body
  verbatim; established `error: debug assertion
  failed: ` prefix + FORMAT/exit-101 shape remain,
  since a library cannot panic with upstream
  location/backtrace framing): ordering
  (`"a" index Some(1)`), only-highest/only-last/
  only-one, positional flag action, duplicate
  id/long/short/alias (incl. auto help/version tips),
  self/unknown relations, duplicate subcommand
  name/alias (insertion order, help collision name
  form), group unknown, long/long_flag dash,
  inverted num_args. Shapes upstream does not assert
  no longer assert: required+default,
  exclusive+required, long alias starting with `-`
  (`---y` parses). Remaining: `index(0)` is
  indistinguishable from auto in storage; ordering
  id Debug-quoting escapes only `"` and `\`.
- **Subcommand flag aliases + long_about fallback**:
  full trilingual `short_flag`/`long_flag`/
  `short_flag_alias`/`visible_short_flag_alias`/
  `long_flag_alias`/`visible_long_flag_alias`,
  plural `*_aliases` forms, `*_clear` None-spellings
  (short_flag and alias lists; long_flag is not
  resettable upstream), and count/at getters.
  Short spellings take the first byte like
  `Arg::short`, plus `short_flag_akkhor`. Help left
  column `debug, -d, --debug`, spec order visible
  short flag aliases, visible long flag aliases,
  visible plain aliases; usage prefix
  `{debug|--debug|-d}`; dispatch via name/plain
  aliases/short/long/visible/hidden flag aliases,
  cluster remainder as synthetic `-<rest>`,
  `--debug=file` value dropped, acws names the
  canonical subcommand, allow_hyphen positional
  captures `-d` but not `--debug`, digit short flag
  wins over negative-number classification.
  Duplicate-flag asserts oracle-measured (arg vs
  subcommand, subcommand vs subcommand, auto
  help/version; upstream says "short flag" even for
  long collisions). Commands-section about falls
  back to long_about; empty about pads to the help
  column. AOT completions carry no flag entries
  (oracle-measured, unchanged). Dynamic-completion
  flag candidates not probed in this slice.
  Step 19 A probed them: upstream offers no flag forms
  at all (arg longs/shorts + subcommand names/aliases
  only) and a prior flag word does not descend; already
  byte-exact on the measured contexts (281/281, five
  shells). Man pages diverged: title/NAME/synopsis/
  filename leaked the usage braces (and parent required
  spelling) via the usage prefix; now plain display/bin
  chains, source is `{name} {version}`, and `build()` /
  `Man::new` assign the name chains once recursively.
  `get_bin_name`/`get_display_name` return the plain
  space/hyphen chains.
- Verification: in-binary 730/730 (682 kept
  unchanged + 5 changed expected substrings + 43 new
  runtime checks), api-docs names=583 missing=0.
  No new compiler problem (CL52+: none). The
  arg-ext-113 once-per-arg marker sat one word past
  the Arg extension allocation; removing it fixes a
  library overflow, not a compiler problem.

## Step 19 worker B movement (2026-12-22, in 0.24.0)

Step 18D residue closure, oracle clap 4.6.10:

- **Requires-cycle usage order DONE**: missing-required
  display/usage now follows upstream required-graph
  sequence (`unroll(R)+R` per graph entity, dedup
  first-occurrence, options then groups then
  positionals). Cycle `--a --b`, chain transitive
  `--c --b --a`, cycle3 `--c --a --b`, required-requires
  and group-requires shapes oracle-measured.
- **Empty long DONE**: `long("")` is set-but-empty, not
  positional; help ` -- <x>`, parse `--=v`, required
  missing, duplicate-empty assert, empty alias and
  empty `long_flag("")` (`sub, --`, `--=file` dispatch).
  AOT completions for `a=b`/`a b`/`""` byte-identical
  to oracle in all five shells (15/15 chunks).
- **`=`/space long help length DONE (already exact,
  regression-locked)**: help/man/infer/subcommand-flag
  and completion shapes measured byte-exact; the
  Step 18 "differs by 2" shape did not reproduce on
  0.23.0. No code change for this item beyond the
  empty-long presence fix and assertions.
- **Multi-char short/delimiter DONE**: string spellings
  take the first char (codepoint), not first byte:
  `short("éx")` = `é`, `value_delimiter("éx")` splits
  on the full UTF-8 sequence. New trilingual
  `value_delimiter_akkhor`, `get_value_delimiter`,
  `get_index`. Unicode cluster/attached/unknown-short
  and delimiter shapes oracle-measured.
- **Positional `index(0)` DONE**: explicit zero is
  distinct from auto (ext flag), `get_index()` 0 vs
  -1 unset; upstream assert wording for index-0-only,
  index-0+auto, index-0+long, duplicate index;
  asserts-off help renders `[x]` and parse leaves it
  unreachable, matching release oracle.
- **Depth-10000 completion render**: Fish DONE —
  upstream parent-command truncation (depth > 2 emits
  nothing) replicated; depth 3/100/10000 all 2902
  bytes, oracle-equal. Other shells ORACLE-LIMIT at
  depth 10000: depth-100 oracle sizes Bash 16591240,
  Zsh 19181026, Elvish 1772259, PowerShell 2254849
  (all matched here at depth 100; depth-3 outputs
  byte-identical in all five shells), and oracle
  depth-1000 Bash stack-overflows (debug) / OOM-kills
  (release). No-help completion fallback also fixed
  en route: zsh `[help]` brackets always, elvish/
  powershell tooltip falls back to the name.
- Verification: in-binary 792/792 (730 kept + 62 new),
  run_tests pass=186 fail=0, robustness 435/435,
  api-docs names=592 missing=0. No Python added.
  1.0 verdict unchanged NOT_READY.
## Step 19 worker C movement (2026-12-22, in 0.24.0)

Medium-tree perf remainder on Pirbaba 0.13.1, Step 18
bench shape reused verbatim (root `tool`, `opt{i}` /
`sub{j}`, rebuild-per-iteration, names precomputed;
medium 60+10 x4000, large 1000+300 x400; CPU user+sys
best-of, interleaved vs real clap 4.6.10 and, for the
before/after delta, interleaved before-binary vs
after-binary in one session -- shared-VM load made
separate before/after sessions incomparable).

Profile ranking (callgrind Ir, medium build 39.59M /
parse 86.15M per 200 iters; addresses identified by
call counts): (1) allocation chain cl_bump_alloc
89 Ir/call + cl_arena_alloc 54 + cl_arena_on 24 across
~280 allocations/iter (~27% of build Ir); (2)
cl_set_lekha_slot 108/call x203 plus two cl_fldset
calls (32 each) and cl_lekha_ptr per builder string;
(3) arr_push wrapper chain ~213 Ir/push x70 (three
cl_fld + one-to-three cl_fldset per push); (4) parse:
debug-assert hash inserts hashing id and identical
shared-dup long separately (60 of 198 cl_hash calls,
150 Ir each), cl_ptr_eq_lekha help/version compares
130/parse mostly length mismatches.

Fixes (src/lib.prr only, no API/semantic change):
inline cl_alloc_fast/cl_bump_fast (arena-off, chunk
has room, one CAS; arena/refill/contention fall
through to the existing slow paths; mask rounding
instead of a division per allocation); slot-0 direct
word reads/writes in cl_set_lekha_slot and
cl_arr_push_mode_slot (extension path unchanged);
cl_ptr_eq/cl_ptr_eq_lekha inline with length check in
the caller and same-pointer shortcut; assert pass
reuses the id hash for a shared-dup long==id via
cl_ht_slot_h. Callgrind Ir: medium build
39.59M -> 31.19M (-21%), parse 86.15M -> 74.78M
(-13%) per 200 iters. Bench binary 1,028,096 ->
1,040,384 B (inline growth).

Before -> after (pir ms/it, ratio vs real clap,
same-session A/B best-of-7): medium build 0.0395
2.36x -> 0.0325 1.94x; parse 0.0717 2.73x -> 0.0622
2.37x; error 0.0800 1.87x -> 0.0725 1.70x; help
0.1130 0.73x -> 0.1057 0.69x. Large build 0.7400
0.97x -> 0.6475 0.85x; parse 1.2475 1.77x -> 1.0625
1.51x; error 1.3575 1.32x -> 1.2225 1.19x; help
2.0800 0.72x -> 1.7500 0.60x.

Verification: dumps byte-identical vs real clap and
vs the before binary, medium+large x
build/parse/error/help (8/8 cmp both ways);
in-binary 730/730 (debug-assert cases included,
still fire), run_tests pass=186 fail=0, robustness
435/435, api-docs green, zero Python. No new Pirbaba
compiler problem (CL52+: none). Remaining medium gap
is builder string/buf volume itself (~50 KB allocated
per rebuild, page-fault bound) plus assert/index
hash work real clap release builds skip. 1.0 verdict
unchanged NOT_READY.

## Step 19 movement (2026-12-23, package 0.24.0)

Integration of workers A-D on Pirbaba 0.13.1
(latest release rechecked; floor >= 0.13.1):

- **A partials DONE**: dynamic flag candidates
  byte-exact 281/281, diff dynamic 372/372; man
  braces fixed via plain name chains. Residue:
  all-subcommands-hidden root shows `[COMMAND]`
  vs upstream none (itemised, not fixed).
- **B residue DONE**: see worker B section above.
- **C perf DONE**: see worker C section above
  (medium build 1.94x, parse 2.37x, error 1.70x,
  help 0.69x vs real clap, same-session A/B).
- **D fuzz r8 DONE**: `tools/fuzz-r8` 7 families,
  4200/4200 + dynamic 4200/4200 + locale 600/600
  on the integrated tree (one seed re-run at
  integration; workers measured both seeds).
  Fixes: env x overrides conflict, requires
  excuse/order, terminator precedence, nested
  globals. Integration kept B's slot-100/101
  sequence mechanism for requires order (D's
  slot-100 flag variant dropped as duplicate);
  fuzz r8 reqcycle 600/600 confirms equivalence
  on measured cases.
- Verification: in-binary 830/830 (730 kept +
  100 new), run_tests pass=186 fail=0, robustness
  435/435, api-docs names=592 missing=0, fuzz r7
  run 4200/4200, regression 5123/5123 (s12 4200 +
  s13dyn 923) + derive 759/759 + s14 4200/4200,
  zero tracked Python.
- New compiler problem CL52: integrated lib.prr
  crossed 1,000,000 bytes and builds failed with
  "module too large"; Step-19 lib comments trimmed
  to 991,197 bytes. Headroom ~8.8 KB. 1.0 verdict
  unchanged NOT_READY.

## Step 20 movement (2026-12-23, package 0.25.0)

Integration of workers A-D on Pirbaba 0.13.1
(latest release rechecked start + before push;
floor >= 0.13.1):

- **A CL52 split DONE**: lib.prr 991,197 B ->
  src/lib.prr 3,088 B + src/clap/*.prr (core
  80,372 / builder 92,862 / render 115,231 /
  matches 94,054 / parse 122,453 / asserts
  106,052 / entry 83,576 / man 42,536 /
  completions 117,428 / dynamic 118,518 /
  macros 29,674 B; largest headroom ~926 KB).
  Splice imports in original order, decl bridges
  for 8 cross-module forward refs, rebuilt
  binaries byte-identical pre/post split.
  `gopon` dropped from 11 handle `st` fields
  (CL53: no pub(crate)/friend privacy).
- **B residue DONE**: hidden-only [COMMAND]/
  Commands section, args_conflicts usage,
  missing-subcommand list, Debug quoting.
  Observed not fixed: empty-help trailing
  column padding.
- **C fuzz r9 DONE**: 4197/4200 + 4199/4200,
  dynamic 4900/4900, locale 600/600; ignerr
  partial-parsing residue itemised (4 cases).
  Integration dropped C's duplicate hidden-sub
  helper (B's version kept).
- **D perf DONE**: callgrind Ir parse -15.3%,
  error -10.1%; A/B parse/error faster both
  sessions; build no measured win claimed.
- Verification (integrated tree): in-binary
  855/855 (830 kept + 25 new), run_tests
  pass=186 fail=0, robustness 435/435,
  api-docs 592/0, fuzz r9 dynamic 4900/4900 +
  locale 600/600 re-run at integration, zero
  tracked Python. Regression 5123/5123 stands
  from Step 19 (not re-run this step).
- New compiler problem CL53 (no pub(crate)
  field privacy). CL50/CL51/CL52 unchanged
  compiler-side; CL52 worked around by split.
  1.0 verdict unchanged NOT_READY.

## Step 21 movement (2026-12-23, package 0.26.0)

Workers A-C integrated on Pirbaba 0.13.1 (latest
rechecked start + before push; floor >= 0.13.1):

- **A residue DONE**: ignerr partial-parsing
  upstream-exact (invalid/repeat entry removal,
  empty entries, defaults timing; fuzz r9 now
  4200/4200 both seeds, dyn 4900/4900); empty-help
  trailing padding/presence exact (28 shapes);
  Debug quoting full Rust escape table (917
  ranges, probed over all scalar values).
- **B fuzz r10 DONE**: 7 new families
  (misspos/multienv/derive10/tmplloccol/
  extglobconf/rangdelim/flagdyn) 4200/4200 both
  seeds, dynamic 5600/5600, locale 600/600;
  regression 5123/5123 re-run post-fix. Fixes:
  allow_missing `--` last-positional jump, excess
  post-`--` cannot-be-used-multiple-times.
- **C perf DONE**: inline push/set, handle-buf
  single alloc, ptr-eq/hash/jaro; Ir medium build
  -27.2% / parse -14.2% / error -12.3%; vs real
  clap medium build 1.77x parse 2.00x error 1.50x
  help 0.65x fish 0.64x, large error 0.96x;
  dumps byte-identical 10/10.
- Verification (integrated tree): in-binary
  915/915 (855 kept + 60 new, 0 changed),
  run_tests pass=186 fail=0, robustness 435/435,
  api-docs 592/0, zero tracked Python. Largest
  module parse.prr 125,827 B.
- Registry docs extraction symbols=0 for split
  packages (scans only src/lib.prr): registry
  tooling residue, not package. No new compiler
  problems; CL50/CL51/CL52/CL53 unchanged.
  1.0 verdict unchanged NOT_READY.

## Step 22 movement (2026-12-23, package 0.27.0)

Workers A-D integrated on Pirbaba 0.13.1 (latest
rechecked start + before push; floor >= 0.13.1):

- **A fuzz r11 DONE**: 7 families (deepglob/
  envchain/derive11/loccol/dynctx/uniwidth/
  grpchain) 4200/4200, dynamic 6300/6300, locale
  600/600 integrated; regression 5123/5123 +
  derive 759/759 + s14 4200/4200 re-run. Fixes:
  heading positional interleave, group-requires
  usage spelling, flag-alias pending-error order,
  suggested overrides smart usage, dynamic
  subcommand-after-`--` descent. Integration
  note: B's hide-help edit inside the heading
  positional loop A deleted initially resurrected
  duplicate positionals (loccol 585/600);
  loop removed again, 4200/4200 restored.
- **B API gaps DONE**: hide_short/long_help,
  default_missing_values, use_value_delimiter,
  dont_delimit_trailing_values, required_if_eq*,
  requires_if*, overrides_with_all,
  subcommand_precedence_over_arg,
  disable_colored_help, matches/introspection
  getters, derive schema keys, list-key codegen
  fix. Rows updated above. get_styles absent.
- **C perf DONE**: Ir medium parse -9.4% /
  error -17.7%, large error -20.2%; A/B noisy,
  medium parse 1.63x / error 1.27x real clap
  best-of-3 same session.
- **D robustness DONE**: 435 -> 763 shapes,
  oracle byte-exact on compared matrix; derive
  integer-overflow codegen/trap fixed.
- Verification (integrated tree): in-binary
  1002/1002 (915 kept + 87 new), run_tests
  pass=186 fail=0, robustness 763/763, api-docs
  687/0, zero tracked Python. Largest module
  parse.prr 136,651 B. No new compiler problems;
  CL50/CL51/CL52/CL53 unchanged. 1.0 NOT_READY.

## Step 23 movement (2026-12-23, package 0.28.0)

Workers A-D integrated on Pirbaba 0.13.1 (latest
rechecked start + before push; floor >= 0.13.1).
Integration order B, D, A, C-non-flatten: C's
duplicate flatten_help render implementation was
dropped in favour of A's; C's unknown-long dots
flag was adapted to A's renderer (ext 125; A's
ext 124 is flatten_help itself), and C's
foreign-global relation skip was ported into B's
refactored `cl_assert_relations`. One integration
divergence (narrow-COLUMNS flat help section,
fuzz r12 seed 777009) found and fixed.

- **A deferred API DONE**: flatten_help full
  render slice, _os family, mut_args/mut_group
  (Pirbaba callback shape, CL5), mut_arg
  move-to-end (named break), singular derive keys,
  get_styles + Styles plain/styled + slot getters.
  Residue: mut_subcommand absent,
  flatten+multicall unmeasured.
- **B perf DONE**: cl_debug_assert_hash safe cut;
  Ir medium parse -15.26% / error -13.30%, large
  parse -15.54%; dumps 10/10 identical.
- **C fuzz r12 DONE**: 7 families 4200/4200 both
  seeds, dynamic 7000/7000, locale 600/600
  integrated; 6 library fixes (global requires_if
  assert scope, parent term_width/styles
  propagation, dynamic invalid-UTF8 prefix + `--`
  escape, invalid-UTF8 env bool lossy,
  last-positional bare token, tip search
  --help/--version).
- **D robustness DONE**: 763 -> 781 shapes;
  short('-') asserts (named break), derive
  help/short errors (named break), cyclic
  requires legal, get_count rework (named break,
  -1 misuse sentinel residue), full-u64 derive
  bounds. Residue: derive unicode short is a
  byte-length check.
- Verification (integrated tree): in-binary
  1115/1115 (1002 kept + 113 new, 0 changed),
  run_tests pass=189 fail=0, robustness 781/781,
  api-docs 752/0, zero tracked Python. Largest
  module parse.prr 139,468 B. No new compiler
  problems; CL50/CL51/CL52/CL53 unchanged.
  1.0 NOT_READY (user's ruling).

## Step 24 movement (API/docs completeness audit, worker D)

Method: extracted upstream `pub fn` names per type from
clap_builder 4.6.10 (`~/workspace/clap-upstream`
@275db34, impl-block aware, default features), diffed
exact English names against pirbaba-clap method/free
names, then hand-classified equivalents (count/at
spellings, `clap_`-prefixed free functions, packed-string
conditions CL14, callback-word shapes CL5, kind-word
getters) as PARTIAL rather than DONE. Behaviour of every
newly closed gap was probed against real clap_builder
4.6.10 (scratch cargo probe) before implementing.
Denominator excludes `unstable-ext` `add`/`get`/`remove`
on Command/Arg (generic Extension storage; MISSING by
design, listed in residue). DONE here means implemented
with a passing in-binary or run_tests assertion on the
measured shapes, not universal parity.

| Type | Denominator | DONE | PARTIAL | MISSING |
|---|---|---|---|---|
| Command | 161 | 125 | 36 | 0 |
| Arg | 120 | 100 | 20 | 0 |
| ArgMatches | 31 | 9 | 15 | 7 |
| ArgGroup | 14 | 13 | 1 | 0 |
| Styles | 20 | 20 | 0 | 0 |
| Error | 15 | 6 | 1 | 8 |
| PossibleValue | 10 | 0 | 4 | 6 |
| ValueParser | 7 | 4 | 3 | 0 |
| **Total** | **378** | **277** | **80** | **21** |

PARTIAL is mostly spelling, not behaviour: iterator/
slice returns as count+at, `FnMut(T)->T` as CL5 handle
word, generic typed getters as out-param/kind-word
(CL3), `io::Write` as out-param append, packed
`"id=value"` conditions (CL14). Enumerated PARTIAL:
Command allow_missing_positional, args_override_self,
debug_assert, defer, error, external_subcommand_value_
parser, find_subcommand_mut, get_aliases, get_all_
aliases, get_all_long/short_flag_aliases, get_arg_
conflicts_with, get_arguments, get_display_name,
get_external_subcommand_value_parser, get_groups,
get_matches_mut, get_name_and_visible_aliases, get_opts,
get_positionals, get_subcommand_help_heading,
get_subcommands(_mut), get_visible_aliases, group,
mut_arg/args/group/subcommand/subcommands,
next_display_order, set_bin_name, styles,
try_get_matches_from_mut, write_help, write_long_help.
Arg default_value_if(s), default_values_if(s) (mixed
singular/plural order not interleaved), get_aliases,
get_all_aliases, get_all_short_aliases, get_default_
values, get_long_and_visible_aliases, get_num_args,
get_possible_values, get_short_and_visible_aliases,
get_value_names, get_value_parser, get_visible_aliases,
get_visible_short_aliases, num_args, requires_if(s),
value_parser. ArgMatches get_many, get_occurrences,
get_one, get_raw, ids, indices_of, remove_many/
occurrences/one, subcommand, try_contains_id,
try_get_many, try_get_one (+ mut variants). ArgGroup
get_args. Error render. PossibleValue new/help/hide/
alias via ValueEnum variant_* forms. ValueParser
bool/string (renamed, see CL54 candidate), type_id
(kind word).

MISSING (21): ArgMatches try_clear_id,
try_get_occurrences, try_get_raw,
try_get_raw_occurrences, try_remove_many,
try_remove_occurrences, try_remove_one (typed
`Result<_, MatchesError>` shapes; non-try equivalents
exist). Error apply, context, format, get, insert, raw,
remove, with_cmd (generic formatter/context map; no
Pirbaba shape yet). PossibleValue aliases,
get_name_and_aliases, matches, is_hide_set, get_help,
get_name (no PossibleValue handle type; ValueEnum
variant_* covers construction). Plus, outside the
denominator: Command/Arg unstable-ext add/get/remove,
ValueRange/ArgAction::takes_values/ColorChoice::
possible_values/ContextKind+ErrorKind::as_str/Id/Str/
OsStr wrapper types (small types, not yet modelled),
native derive (CL20; schema codegen PARTIAL, 98 schema
keys in docs/SCHEMA.md — Step 24 builder additions
override_help/display_name/subcommand_negates_reqs/
help_expected/defer/command next_line_help/command
hide_possible_values/value_names/default_values_if are
not yet schema keys), literal `arg!` (CL28), zero-arg
`command!` (CL35), clap_complete/clap_mangen PARTIAL
byte-exact on measured trees only.

Closed this slice (45 new in-binary cases, `s24 ...`,
1160/1160 from repo root; api-docs names 752 -> 936,
missing=0): mut_subcommand/mut_subcommands,
override_help, display_name (+sub chain),
subcommand_negates_reqs, help_expected, defer,
dont_collapse_args_in_usage, external_subcommand_value_
parser (kind/range validation, `'...'` error name),
command next_line_help/hide_possible_values (global,
propagating), aliases/visible_aliases bulk (Command +
Arg), groups/subcommands bulk, Command::name, Arg::id,
write_help/write_long_help, find_subcommand_mut,
deprecated command allow_hyphen_values/trailing_var_arg,
Command::error, get_opts/positionals, get_arg_
conflicts_with, visible-alias count/at, is_*_set batch
(Command 14 + Arg 12, oracle-probed defaults incl.
is_disable_version_flag_set=true with no version),
short_alias family as methods, value_names per-value
rendering (single name repeats, overflow dots),
default_values_if(s), Arg::raw, number_of_values,
Arg::group/groups materialisation, ArgGroup arg/id/
conflicts_with_all/requires_all, ArgMatches
try_contains_id + get_raw count/at, ValueParser
bool_parser/string_parser/os_string/path_buf/
possible_values/type_id (+ Arg::value_parser copies
possible values), clap_command_handle. Extension buffer
grown 52 -> 64 words (logical 80..143).

Stale doc facts fixed: PARITY header package 0.21.0 ->
0.28.0 and one-file/~14,200-line claim -> split modules
~25,900 lines; API.md header Step 14/0.21.0/482 names ->
Step 24/0.28.0/936 names; GUIDE header 0.21.0 -> 0.28.0;
RELEASE_1_0_GATES freeze candidate 0.21.0 -> 0.28.0
(verdict NOT_READY unchanged). Historical per-step
counts left as history.

CL54 candidate (compiler): exact upstream
`ValueParser::bool` / `::string` method names are
reserved words in Pirbaba 0.13.1 — defining
`kaj bool(&ami) -> ValueParser` fails with
`reserved word: 'bool' is a keyword/builtin and cannot
be used as a name`. Workaround `_parser` suffix.

## Step 24 movement (residue + fuzz r13 + perf, integrated)

- A residue: mut_subcommand(s) DONE (above);
  derive short/value_delimiter one-Unicode-scalar
  exact; flatten+multicall/man/completions 64/64
  probe sections byte-exact vs clap 4.6.10.
  Unmeasured: flatten+multicall styled rendering,
  dynamic protocol, man-after-flat-render order.
- B fuzz round 13: tools/fuzz-r13, 7 families
  (mutrebuild/osdefaults/styleget/flatmulti/
  flatinfer/derive13/countcap), 4200/4200 both
  seeds, dynamic 7700/7700, locale 600/600,
  regression 5123/5123; integrated re-run seed
  20261231 run+dyn exact. Fixes: Count explicit
  num_args value spec, flatten x multicall usage.
- C perf: Ir medium error -16.3%, help -17.7%,
  bash -9.2%, zsh -7.5%, man -9.0%, fish -2.9%;
  few-opt parse +0.09% medium / +0.31% large
  (predicate inlining tradeoff); dumps 16/16
  byte-identical vs pre-change, 15/16 vs real clap
  (large-man section order pre-existing; bare-sub
  fish `-d ''` pre-existing, itemised).
- Integrated verification: in-binary 1198/1198
  (1115 + A25 + B13 + D45, 0 changed), run_tests
  pass=197, robustness 781/781, api-docs 936/0,
  zero tracked Python, package 0.29.0.
  CL54 new; CL50/CL51/CL52/CL53 unchanged.
  1.0 NOT_READY (user's ruling).

## Step 25 movement (MISSING-21 + derive keys + fuzz r14 + perf, integrated)

- A MISSING-21: all 21 shapes the Step 24 audit
  counted MISSING implemented in Pirbaba-shaped
  form; semantics probed against real clap_builder
  4.6.10 first (unknown-id `MatchesError` is
  debug-only upstream, downcast errors are not;
  group `try_get_raw` returns member ids; failed
  typed remove keeps values; `Error::raw` renders
  without trailing newline until `format`; context
  insert replaces in place keeping order;
  PossibleValue aliases hidden-only, stored
  verbatim).

  | Type | Denominator | DONE | PARTIAL | MISSING |
  |---|---|---|---|---|
  | Command | 161 | 125 | 36 | 0 |
  | Arg | 120 | 100 | 20 | 0 |
  | ArgMatches | 31 | 9 | 22 | 0 |
  | ArgGroup | 14 | 13 | 1 | 0 |
  | Styles | 20 | 20 | 0 | 0 |
  | Error | 15 | 10 | 5 | 0 |
  | PossibleValue | 10 | 8 | 2 | 0 |
  | ValueParser | 7 | 4 | 3 | 0 |
  | **Total** | **378** | **289** | **89** | **0** |

  ArgMatches try_* 7 shapes PARTIAL (tri-state
  codes, string/vec forms, typed remove_one_* with
  -2 downcast; unknown-id error kept where upstream
  release returns Ok). Error raw/format/insert/
  remove DONE (ordered context map, 17 CLAP_CTX_*
  kinds, 7 CLAP_CTXVAL_* value types; user-built
  errors byte-exact vs RichFormatter on probed
  shapes, KindFormatter via apply); apply/context/
  get/with_cmd PARTIAL (formatter word not generic;
  count+at / out-param forms; parse errors start
  with empty context — parse-time population is the
  residue; plain-text context rendering, no
  Styles/colour). PossibleValue aliases/matches/
  is_hide_set/get_name DONE plus handle construction
  (new/help/hide/alias, help_reset/alias_reset,
  possible_value_handle attach, get_possible_value_
  handle read-back); get_help/get_name_and_aliases
  PARTIAL (bul+out, count+at spellings). Residue:
  parse-time error context population, styled
  (ANSI) context rendering, generic-T try forms
  beyond remove_one, Bangla vec-param forms (CL55).
- B derive + residue: 28 new schema keys (command
  override_help/display_name/subcommand_negates_
  reqs/help_expected/next_line_help/hide_possible_
  values/dont_collapse_args_in_usage/allow_hyphen_
  values/trailing_var_arg/external_subcommand_
  value_parser + external_subcommand_possible_
  values; arg value_names/default_values_if(s)/
  short_alias/visible_short_alias + bulk/group(s)/
  raw/number_of_values; group arg/conflicts_with_
  all/requires_all; value_parser string_parser/
  bool_parser/possible_values). defer,
  mut_subcommand(s), is_*_set have no TOML form.
  Old schemas byte-identical (examples/derive/
  schema.toml old vs new derive binary cmp clean).
  Residue fixed: large-man order (auto help/
  version/help-subcommand interleave at
  display_order 999, synopsis/OPTIONS/SUBCOMMANDS);
  fish `-d` Option-presence (bare subs lose `-d ''`,
  explicit about("")/help("") keep it; elvish
  likewise, PowerShell fallback kept); styled
  flatten+multicall lead space inside literal span,
  subcommand_required applet first child no lead.
  Oracle probe static 54/54 + helpsub 9/9, styled
  dynamic 120/120 exact.
- C fuzz round 14: tools/fuzz-r14, 7 families over
  the Step 24 surface (overdisp/negreqs/mutsub14/
  defer14/valnames/extvp/globshape; help_expected
  excluded, documented deviation). Run 4200/4200
  exact seeds 20270101 + 777011; dynamic 8400:
  8400/8400 seed 20270101, 8399/8400 seed 777011
  (one upstream clap_complete unreachable panic
  complete.rs:701 completing `--x` after `--`
  behind a pending multi-value option; pirbaba
  returns no candidates rc 0, panic not replicated,
  itemised residue); locale 600/600 both seeds.
  Regression s12 4200/4200 + s13dyn 923/923 =
  5123/5123; r13 run 4200/4200. Fixes:
  subcommand_negates_reqs usage (prefix
  suppression, two-line usage, help usage line,
  flat prefix); defer expansion in help-subcommand
  walk, unknown-long tip search, completion
  prepare; command next_line_help reaching
  `help help`; external possible-values validation
  (ext slot 143; invalid/empty errors in capture
  order, precedence over conflicts, `...` empty
  name); pending below-minimum occurrence leaving
  smart usage; template {name}/{bin}/{version}
  term-width wrap; narrow next-line boundary.
- D perf (callgrind Ir, Step 18 bench shape;
  medium 60+10, large 1000+300, few 3+1; dumps
  byte-identical 24/24 vs pre-change, 23/24 vs
  real clap — large-man order, fixed by B above):
  medium build -38.1%, parse -14.1%, error -26.8%,
  help -13.8%, bash -18.6%, zsh -15.8%, fish
  -19.6%, elvish -21.9%, powershell -20.7%, man
  -44.0%; large build -34.9%, parse -13.3%, error
  -25.8%, help -13.3%, bash -15.8%, fish -17.5%,
  man -89.6% (2,515M -> 263M Ir/20 iters); few
  build -32.5%, parse -14.0%, error -14.4%, help
  -8.6%, man -20.3%. Bench binary size delta 0 B.
  Fixes: extension zeroing loop removed (bump/mmap
  kernel-zero proof); positional slot loops gated
  on maybe-positional predicate; prefix building
  computes parent global scan + required-spelling
  once per parent; value_name direct one-element
  list; man escape segment-wise, no temp strings;
  cl_ptr_cmp2 direct byte reads. Rejected
  (measured, reverted): shorashori on small
  predicates (parse/help Ir up, +28 KB binary),
  cl_jog_ptr small-len byte loop (help +9.0%),
  cl_hash redesign (parse +0.6%), cl_bump_fast
  trim (not inlined). Remaining residue is Pirbaba
  codegen call overhead, no library-level cut
  measured safe.
- Integrated verification (Pirbaba 0.13.1):
  in-binary 1282/1282 (1198 kept, 0 changed,
  +58 A +11 B +15 C), run_tests pass=218 fail=0,
  robustness 781/781, api-docs 1055/0, zero tracked
  Python, package 0.30.0. Residue carried: dyn
  upstream panic 1 (above), registry docs
  extraction symbols=0 for split packages,
  Error parse-context population + styled context
  rendering. CL55 new (Bangla/English std type
  split blocks trilingual vec forms);
  CL50-CL54 unchanged. 1.0 NOT_READY (user's
  ruling).

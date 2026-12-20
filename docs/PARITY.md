# Parity — pirbaba-clap vs clap 4.6.10 (upstream @275db34)

Steps 1+2 are **builder API + validation/typed/introspection +
completions + man pages + polish + derive codegen prototype**.
This is still not full clap parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated test.
MISSING = not implemented.

Scale check (measured at Step 1): upstream `Command` has 216
pub fns, `Arg` 134, `ArgMatches` 31. This library covers the
slice below in one file, `src/lib.prr` (~5,400 lines).

| Area | Upstream API | Status | Step 1+2 scope / gap |
|---|---|---|---|
| Command identity | `Command::new(name)` | DONE | `notun`/`new`; `bin_name` too |
| Command metadata | `.version()`, `.about()`, `.author()` | DONE | author stored, not rendered in default help (clap 4 default template also omits it); rendered in man AUTHORS |
| Long metadata | `.long_version()`, `.long_about()`, before/after help | DONE | `--help`/`help` = long mode, `-h` = short; before/after + before/after long tested for long_about/before/after |
| Adding args | `.arg()`, `.args([...])`, `.mut_arg()` | PARTIAL | `.add_arg(&Arg)` + `arg_new(id)` chaining + bulk `args(&vektor<Arg>)` (bulk untested); `.arg()` name blocked by CL11; no `mut_arg` |
| Subcommands | `.subcommand()`, nesting | DONE | `subcommand(&Command)` + `subcommand_new(name)`; nested dispatch + `help sub` |
| Parsing entry | `.get_matches()`, `.try_get_matches_from(itr)` | DONE | + `try_get_matches()`; argv[0] = program name |
| Parsing, rest | `.get_matches_from()`, `*_mut`, `.ignore_errors()`, `.no_binary_name()` | MISSING | |
| Auto help/version | `-h/--help`, `-V/--version` | DONE | clap-4-style help; long/short help+version split |
| `help` subcommand | `prog help [sub]` | DONE | + `disable_help_subcommand` tested |
| Help rendering | `render_help/usage/version` | DONE | + long-help render; English `String` variants (`render_help_string`, …) |
| Usage strings | auto `[OPTIONS] <ARGS> [COMMAND]` | DONE | required options/groups spelled out; `override_usage` tested |
| Help wrapping | `wrap_help`, term width | PARTIAL | explicit `term_width` wrapping tested; terminal/`COLUMNS` width implemented, untested; byte-width, not Unicode display width |
| help_template / headings / display_order | | DONE | template tokens `{about} {usage} {options} …` tested; `help_heading`/`next_help_heading`, `display_order` (heading tested, ordering implemented) |
| Arg identity | `Arg::new(id)`, `.long()`, `.short()` | DONE | short takes `&lekha` (+ `short_akkhor`) |
| Arg help | `.help()`, `.value_name()`, `.long_help()`, `.next_line_help()` | PARTIAL | help/value_name tested; long_help/next_line_help implemented |
| Required | `.required(true)` | DONE | option + positional |
| Default | `.default_value()` | DONE | `value_source` reports default vs command line vs env |
| Defaults, rest | `default_values`, `default_missing_value`, `default_value_if`, `*_os` | PARTIAL | `default_values`/`default_value_add` + `default_missing_value` tested; `default_value_if`, `*_os` MISSING |
| Possible values | `value_parser(PossibleValuesParser::new([...]))` | PARTIAL | semantics DONE via `possible_value(v)` per value; spelling differs (upstream has no `Arg::possible_values` in 4.6) |
| Actions | `Set`, `SetTrue`, `Count`, `Append` | DONE | `action_set/set_true/count/append` + `action(CLAP_ACTION_*)` |
| Actions, rest | `SetFalse`, `Help*`, `Version` | PARTIAL | `SetFalse` tested (absent→true, present→false); Help/Version actions implemented, untested |
| Positional | no long/short, `.index(n)` | DONE | auto slot by declaration order; explicit `index` |
| Lexing forms | `--opt=val`, `--opt val`, `-ovalue`, `-o=val`, combined `-abc`, `--` | DONE | all tested |
| Negative numbers | `allow_negative_numbers` | PARTIAL | `-5` accepted as a value; setter implemented |
| Hyphen values | `allow_hyphen_values` | DONE | tested (`--opt --weird`) |
| `num_args` / ranges | `.num_args(0..=1/1../2)` | PARTIAL | `num_args(n)`, `num_args_range(lo,hi)`, `num_args_min/max/any` spellings (no range literal type); exact-2, 0..=1, min-1 tested |
| Value delimiter | `value_delimiter(',')` | DONE | tested; takes `&lekha`, first byte is the delimiter |
| require_equals / last / trailing | | PARTIAL | `require_equals` long form tested; short form exempt; `last`/`trailing_var_arg` MISSING |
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
| Subcommand rules | `args_conflicts_with_subcommands`, multicall, external | PARTIAL | basic args-conflicts guard implemented, untested; multicall/external MISSING |
| ArgMatches reads | `get_one/get_flag/get_count/get_many/subcommand` | DONE | out-param copies (CL3); English `_string` + Bangla variants |
| ArgMatches, rest | `get_occurrences`, `remove_*`, `ids`, `index_of`, `try_get_*` | PARTIAL | `ids_count/at`, `index_of`, `get_occurrences_count` tested; `remove_*`, `try_get_*` MISSING |
| Introspection getters | `get_arguments/get_subcommands/…` | PARTIAL | count+at for args/subcommands/groups; arg id/long/short/help/required/action/possible values; command name/version/about/bin_name; tested subset |
| Errors: exit behaviour | `Error::exit()` stderr+2, help/version stdout+0 | DONE | |
| Errors: kinds | `ErrorKind` set | PARTIAL | UnknownArgument, InvalidValue, EmptyValue, MissingRequiredArgument, InvalidSubcommand, MissingSubcommand, DisplayHelp/Version, TooManyValues, ArgumentConflict, WrongNumberOfValues, NoEquals reachable; rest MISSING |
| Errors: format | usage line, tips, "For more information…" | DONE | edit-distance tips (clap: Jaro-Winkler) |
| Styling/colour | `color`, `Styles`, `ColorChoice` | PARTIAL | `color(CLAP_COLOR_AUTO/ALWAYS/NEVER)`, ANSI bold/red error + bold headings, `NO_COLOR`/tty auto; always/never tested; full `Styles` customisation MISSING |
| value_hint | | PARTIAL | stored + getter tested; drives bash/zsh/fish file/dir completion; full hint set is a subset |
| Macros | `command!`, `arg!`, `value_parser!` | MISSING | |
| Derive API | `#[derive(Parser/Args/Subcommand/ValueEnum)]` | PARTIAL | no native derive (no proc-macros/attributes on 0.11.0); schema→builder codegen prototype shipped + CI-tested — see [DERIVE_DESIGN.md](DERIVE_DESIGN.md) |
| Shell completions | `clap_complete` AOT + dynamic | PARTIAL | AOT generation for bash/zsh/fish/elvish/powershell incl. subcommands, possible values, hints; golden substrings + `bash -n`/`zsh -n`/`fish --no-execute` where installed; dynamic completion MISSING; output shape is ours, not byte-identical to clap_complete |
| Man pages | `clap_mangen` | PARTIAL | roff NAME/SYNOPSIS/DESCRIPTION/OPTIONS/SUBCOMMANDS/EXTRA/VERSION/AUTHORS, `Man::new/render/get_filename`, `man_generate_to` tree; golden substrings + groff warning-free check; not byte-identical to clap_mangen |
| Trilingual surface | (Pirbaba 1:1:1 law) | PARTIAL | Banglish core + Banglish aliases, English `_string` out-param variants + full-English demo, Bangla constructors/getters + Bangla demo; type names stay English (CL1), no overloads (CL12) |
| Unicode width | `unicode` feature | MISSING | byte-length alignment/wrapping; Bangla help text may misalign |
| Debug asserts | builder misuse panics | MISSING | no duplicate-id/conflict validation |
| OsString / InvalidUtf8 | | MISSING | UTF-8 strings only |

## Step 2 movement

All six Step 2 gates ran, plus the English-surface addition:
validation depth, typed values, introspection, completions,
man pages, polish, derive design+prototype, and
English/Bangla usable surface. Rows that moved MISSING→DONE or
PARTIAL: long metadata, usage, wrapping, template/headings,
defaults, SetFalse, hyphen values, num_args, delimiter,
require_equals, typed parsers/getters, env, conflicts/requires,
groups, aliases, global/propagate, disable_help_subcommand,
inference, introspection, colour, value_hint, derive
(prototype), completions, man pages, trilingual surface.

## Proposed Step 3 gates (user chooses)

1. **Exactness pass** — diff error messages, help layout,
   completion scripts and man pages against upstream snapshots;
   close wording/order gaps (Jaro-Winkler tips included).
2. **Derive growth** — Pirbaba port of the codegen tool, wider
   schema (groups/conflicts/env/aliases), generated struct form.
3. **Remaining builder surface** — `mut_arg`, `default_value_if`,
   `last`/`trailing_var_arg`, `remove_*`/`try_get_*`, debug
   asserts, `Styles` customisation, dynamic completions.
4. **Unicode width** — display-width alignment/wrapping for
   Bangla help text.
5. **Release hygiene** — restore `.arg()` if a Pirbaba release
   ships contextual names (CL11), version the package 0.2.0+.

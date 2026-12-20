# Parity — pirbaba-clap vs clap 4.6.10 (upstream @275db34)

Step 1 is **core builder only**. It is not clap parity.
DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset or
different API spelling. MISSING = not in Step 1.

Scale check (measured): upstream `Command` has 216 pub fns,
`Arg` 134, `ArgMatches` 31. Step 1 covers the core slice below.

| Area | Upstream API | Status | Step 1 scope / gap |
|---|---|---|---|
| Command identity | `Command::new(name)` | DONE | `notun`/`new`; `bin_name` too |
| Command metadata | `.version()`, `.about()`, `.author()` | DONE | short forms; author stored, not rendered (clap 4 default template also omits it) |
| Long metadata | `.long_version()`, `.long_about()`, before/after help | MISSING | |
| Adding args | `.arg()`, `.args([...])`, `.mut_arg()` | PARTIAL | `.add_arg(&Arg)` + Pirbaba `arg_new(id)` chaining; no bulk/mutate |
| Subcommands | `.subcommand()`, nesting | DONE | `subcommand(&Command)` + `subcommand_new(name)`; nested dispatch + `help sub` |
| Parsing entry | `.get_matches()`, `.try_get_matches_from(itr)` | DONE | + `try_get_matches()`; argv[0] = program name |
| Parsing, rest | `.get_matches_from()`, `*_mut`, `.ignore_errors()`, `.no_binary_name()` | MISSING | |
| Auto help/version | `-h/--help`, `-V/--version` | DONE | clap-4-style help; `name version` |
| `help` subcommand | `prog help [sub]` | DONE | one/two levels |
| Help rendering | `render_help/usage/version` | DONE | fixed layout; no template |
| Usage strings | auto `[OPTIONS] <ARGS> [COMMAND]` | PARTIAL | required options spelled out; no `override_usage` |
| Help wrapping | `wrap_help`, term width | MISSING | no wrapping/alignment by display width |
| Arg identity | `Arg::new(id)`, `.long()`, `.short()` | DONE | short takes `&lekha` (+ `short_akkhor`) |
| Arg help | `.help()`, `.value_name()` | DONE | |
| Long help | `.long_help()`, `.next_line_help()` | MISSING | |
| Required | `.required(true)` | DONE | option + positional |
| Default | `.default_value()` | DONE | single string; `value_source` reports default vs command line |
| Defaults, rest | `default_values`, `default_missing_value`, `default_value_if`, `*_os` | MISSING | |
| Possible values | `value_parser(PossibleValuesParser::new([...]))` | PARTIAL | semantics DONE via `possible_value(v)` per value; spelling differs (upstream has no `Arg::possible_values` in 4.6) |
| Actions | `Set`, `SetTrue`, `Count`, `Append` | DONE | `action_set/set_true/count/append` + `action(CLAP_ACTION_*)` |
| Actions, rest | `SetFalse`, `Help*`, `Version` | MISSING | |
| Positional | no long/short, `.index(n)` | DONE | auto slot by declaration order; explicit `index` |
| Lexing forms | `--opt=val`, `--opt val`, `-ovalue`, `-o=val`, combined `-abc`, `--` | DONE | all tested |
| Negative numbers | `allow_negative_numbers` | PARTIAL | `-5` accepted as a value; `-5` alone is not a positional unless after `--` |
| Hyphen values | `allow_hyphen_values` | MISSING | flag-looking next token = missing value |
| `num_args` / ranges | `.num_args(0..=1/1../2)` | MISSING | fixed arity per action; append positional is variadic-lite |
| Value delimiter | `value_delimiter(',')` | MISSING | |
| require_equals / last / trailing | | MISSING | |
| Typed value_parser | `value_parser!(u64)`, ranged, bool, PathBuf, custom | MISSING | string values only; `get_one_i64` is a convenience reader, not validation |
| ValueEnum | `#[derive(ValueEnum)]` | MISSING | possible values substitute |
| env | `.env("VAR")` | MISSING | |
| Conflicts / requires / exclusive | | MISSING | |
| Arg groups | `ArgGroup` | MISSING | whole type absent |
| Aliases (arg/subcommand) | `alias`, `visible_alias`, … | MISSING | |
| Hide | `hide`, `hide_default_value`, … | PARTIAL | `hide(true)` hides from help only |
| Global args / propagate_version | | MISSING | subcommand args are local |
| arg_required_else_help | | DONE | + `subcommand_required` (help to stderr, exit 2) |
| Disable auto flags | `disable_help_flag`, `disable_version_flag` | DONE | `disable_help_subcommand` MISSING |
| help_template / headings / display_order | | MISSING | declaration order, fixed sections |
| Inference | `infer_long_args/subcommands` | MISSING | exact names; did-you-mean tips instead |
| Subcommand rules | `args_conflicts_with_subcommands`, multicall, external | MISSING | exact-name dispatch wins over positional (clap-like) |
| ArgMatches reads | `get_one/get_flag/get_count/get_many/subcommand` | DONE | string-typed; `get_one` copies to caller `nijlekha` (CL3) |
| ArgMatches, rest | `get_occurrences`, `remove_*`, `ids`, `index_of`, `try_get_*` | PARTIAL | `contains_id`, `value_source`, `subcommand_name/matches` DONE; rest MISSING |
| Errors: exit behaviour | `Error::exit()` stderr+2, help/version stdout+0 | DONE | |
| Errors: kinds | `ErrorKind` set | PARTIAL | UnknownArgument, InvalidValue, EmptyValue (missing value), MissingRequiredArgument, InvalidSubcommand, MissingSubcommand, DisplayHelp/Version, TooManyValues reachable; rest need their features |
| Errors: format | usage line, tips, "For more information…" | DONE | edit-distance tips (clap: Jaro-Winkler); no colour |
| Styling/colour | `color`, `Styles`, `ColorChoice` | MISSING | plain text always |
| value_hint | | MISSING | |
| Macros | `command!`, `arg!`, `value_parser!` | MISSING | |
| Derive API | `#[derive(Parser/Args/Subcommand/ValueEnum)]` | MISSING | whole crate; Pirbaba has no proc-macros — needs a design gate |
| Shell completions | `clap_complete` AOT + dynamic | MISSING | whole crate |
| Man pages | `clap_mangen` | MISSING | whole crate |
| Unicode width | `unicode` feature | MISSING | byte-length alignment; Bangla help text may misalign |
| Debug asserts | builder misuse panics | MISSING | no duplicate-id/conflict validation |
| Introspection getters | `get_arguments/get_subcommands/…` | MISSING | needed by complete/mangen equivalents |
| OsString / InvalidUtf8 | | MISSING | UTF-8 strings only |

## Proposed Step 2 gates (user chooses)

1. **Validation depth** — conflicts/requires/groups/exclusive +
   `num_args` ranges + value delimiter.
2. **Typed values** — `value_parser` equivalents (i64/u64 ranges,
   bool, custom validator fn) + typed getters.
3. **Completions** — `clap_complete` equivalent (bash/zsh/fish
   generation from the Command tree; needs introspection getters).
4. **Man pages** — `clap_mangen` equivalent (roff rendering).
5. **Polish parity** — aliases, global args, propagate_version,
   env, hide variants, styling/colour, help template/wrapping.
6. **Derive design** — how a derive-like API could work in
   Pirbaba at all (macro system scope) — design first, code later.

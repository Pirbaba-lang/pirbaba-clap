# pirbaba-clap guide (Step 14)

A task-oriented tour of pirbaba-clap 0.15.0 (clap 4.6 clone in
Pirbaba). Reference: [API.md](API.md). Coming from Rust clap:
[MIGRATION.md](MIGRATION.md). Honest parity matrix:
[PARITY.md](PARITY.md). Examples in `examples/` are built and
run in CI; snippets below follow them.

## Outline

1. Builder basics — Command, arg_new/add_arg, flags, positionals
2. Subcommands
3. Validation — required, conflicts, requires, groups, num_args
4. Typed values — parsers, getters, possible values, ValueEnum, OsString
5. Help, version, errors — rendering, styling, exit behaviour
6. Shell completions — AOT generation
7. Dynamic completions — COMPLETE protocol, custom completers
8. Man pages
9. Derive — schema codegen typed struct
10. Trilingual surface — English / Banglish / Bangla
11. Introspection and other corners

---

## 1. Builder basics

Consume as a package dependency, then `pirbaba fetch &&
pirbaba build`:

```toml
[dependencies]
clap = { path = "../.." }   # or the signed hosted registry
```

Registration is `.arg(&arg)` (restored in 0.7.0, Pirbaba
>= 0.12), `arg_new(id)` (create + register + return handle
for chaining), or `add_arg(&arg)`. Handles are shared:
chaining mutates the registered arg, and a `Command` can be
parsed more than once.

```pirbaba
use alloc;
use io;
use vec;
use string;
use unicode;
use file;
use fs;
use env;
use process;
use clap;

fn main() -> i64 {
  let mut cmd: Command = Command::new("demo")
    .version("0.1.0")
    .author("Pirbaba contributors")
    .about("Simple program to greet a person");
  let mut name: Arg = cmd.arg_new("name")
    .short("n").long("name").value_name("NAME")
    .help("Name of the person to greet").required(true);
  let mut count: Arg = cmd.arg_new("count")
    .short("c").long("count").value_name("COUNT")
    .help("Number of times to greet").default_value("1")
    .value_parser_ranged_i64(1, 10);
  let mut debug: Arg = cmd.arg_new("debug")
    .short("d").long("debug").action_set_true()
    .help("Turn debugging information on");
  let mut input: Arg = cmd.arg_new("input")
    .help("Positional: no long/short (or .index(1))");
  let mut m: ArgMatches = cmd.get_matches();
  let mut who: String = string_new();
  let s0: i64 = string_init(&mut who);
  let got: bool = m.get_one_string("name", &mut who);
  let times: i64 = m.get_one_i64("count", 1);
  if m.get_flag("debug") { let d: i64 = eprintln("debug: on"); }
  return 0;
}
```

Lexing matches clap: `--opt=value`, `--opt value`,
`-ovalue`, `-o=value`, combined `-abc`, `--` terminator,
auto `-h/--help`, `-V/--version`, `help [sub]` subcommand,
did-you-mean suggestions, exit code 2 on error. Actions:
`action_set` (default), `action_set_true`,
`action_set_false`, `action_count` (`-vvv`),
`action_append` (repeatable), or `.action(CLAP_ACTION_*)`.
Defaults: `default_value`, `default_values(&vec)`,
`default_value_add`, `default_missing_value` (value when
flag present without one; pair with `num_args_range(0, 1)`
+ `require_equals`), `default_value_if("mode=fast", "x")`,
`env("VAR")` fallback (CLI > env > default;
`m.value_source(id)` reports `CLAP_SOURCE_*`).

## 2. Subcommands

```pirbaba
let mut cmd: Command = Command::new("gitish")
  .version("0.1.0").about("A tiny git-like tool")
  .arg_required_else_help(true);
let mut verbose: Arg = cmd.arg_new("verbose")
  .short("v").long("verbose").action_count().help("Verbosity level");
let mut add: Command = cmd.subcommand_new("add").about("Add a file");
let mut file: Arg = add.arg_new("file").help("File to add").required(true);
let mut status: Command = cmd.subcommand_new("status").about("Show status");
let mut m: ArgMatches = cmd.get_matches();
let mut sub_name: String = string_new();
let s0: i64 = string_init(&mut sub_name);
if m.subcommand_name_string(&mut sub_name) {
  let mut sm: ArgMatches = m.subcommand_matches();
  // dispatch on sub_name ("add" / "status", canonical name)
}
```

`subcommand_new` returns the subcommand handle;
`cmd.subcommand(&existing)` registers a built command.
Aliases: `.alias("a")` hidden, `.visible_alias("a")` shown;
`infer_subcommands(true)` for unique prefixes;
`propagate_version(true)`; arg `.global(true)` to inherit
into subcommands; `subcommand_required(true)` for a real
MissingSubcommand error; `allow_external_subcommands(true)`
captures unknown subcommand + raw args under id `""`;
`multicall(true)` dispatches on argv[0] basename;
`args_conflicts_with_subcommands(true)` for the git-style
either/or. Full example: `examples/subcommand/`.

## 3. Validation

```pirbaba
let mut fast: Arg = cmd.arg_new("fast").long("fast")
  .action_set_true().conflicts_with("slow");
let mut out: Arg = cmd.arg_new("out").long("out")
  .requires("format");                       // requires_all(&vec) for many
let mut token: Arg = cmd.arg_new("token").long("token")
  .required_unless_present("config");        // _any/_all variants exist
let mut only: Arg = cmd.arg_new("only").long("only")
  .exclusive(true);                          // nothing else may be present
let mut pair: Arg = cmd.arg_new("pair").long("pair")
  .num_args_range(1, 2);                     // num_args(n)/_min/_max/_any
let mut tags: Arg = cmd.arg_new("tags").long("tags")
  .value_delimiter(",").action_append();     // --tags a,b,c
let mut rest: Arg = cmd.arg_new("rest").trailing_var_arg(true);
let mut last: Arg = cmd.arg_new("last").last(true);  // only after `--`

let mut grp: ArgGroup = cmd.group_new("output")
  .add_arg("debug").add_arg("quiet").multiple(false);
  // .required(true), .conflicts_with(id), .requires(id) also available
```

Also `allow_hyphen_values(true)`, `allow_negative_numbers`,
`require_equals(true)`, `overrides_with(id)`,
`args_override_self(true)`. Semantics match upstream where
measured: defaults never trigger/satisfy validation (env
does), exclusive/conflict wording and ordering, deferred
value-validation ordering (unknown arg beats invalid value;
invalid value beats help/missing/conflict). Builder misuse
(duplicate id/long/short, self-conflict, unknown target,
required+default, ...) is a debug assert: panic-style error,
exit 101; `cmd.debug_asserts(false)` disables.

## 4. Typed values

Parsers (invalid input = clap-style error, e.g.
`42 is not in 1..=10`): `value_parser_i64/u64/f64/bool/
boolish/non_empty_string`, `value_parser_ranged_i64(lo,hi)`
/ `ranged_u64`, `value_parser_custom(f)` /
`value_parser_custom_msg(f, msg)` with
`f: fn(ptr, len) -> songkhya` (nonzero = valid), or a
`ValueParser` handle: `let mut vp: ValueParser =
value_parser!("ranged_i64", 1, 10); arg = arg.value_parser(&vp);`
Getters: `get_one_i64/u64/f64/bool(id, fallback)`;
tri-state `try_get_one_i64/.../os(id, &mut out)` ->
1/0/-1/-2 (present/absent/unknown/downcast). u64 travels as
a signed-word bit pattern (CL19).

Possible values and ValueEnum:

```pirbaba
let mut color: Arg = cmd.arg_new("color").long("color")
  .possible_value("red").possible_value("green")
  .possible_value_help("blue", "the blue one")
  .possible_value_hide("internal")
  .possible_value_visible_alias("red", "r")
  .ignore_case(true).default_value("red");
// or a reusable enum:
let mut mode_ve: ValueEnum = ValueEnum::new("mode")
  .variant("normal").variant_help("loud", "shout it")
  .variant_hide("secret").ignore_case(true);
let mut mode: Arg = cmd.arg_new("mode").long("mode").value_enum(&mode_ve);
// read: m.get_value_enum("mode", &mut out), m.get_value_enum_index("mode")
```

OsString/paths: `.value_parser_os_string()` /
`.value_parser_path_buf()`, read with `get_one_os` /
`get_many_os_at` into an `OsString` (`len`, `byte_at`,
`is_valid_utf8`, `to_nijlekha`, `eq_lekha`). Non-UTF8 argv
and env bytes are preserved for OsString args; String args
reject them with `InvalidUtf8` (see `examples/os_env`).
Raw-byte defaults: `default_value_os(&os)`,
`default_values_os(&vec)`,
`clap_arg_default_value_os_add(&mut arg, &os)`.
Completion hints: `.value_hint(CLAP_HINT_FILE_PATH)` etc.

## 5. Help, version, errors

`get_matches` prints help/version to stdout + exit 0,
errors to stderr + exit 2. Non-exiting:
`try_get_matches[_from]` returns `folafol<ArgMatches,
ClapError>`; inspect `e.kind()` (`CLAP_ERR_*`, all 17
upstream kinds), `e.exit_code()`, `e.message(&mut out)`,
`e.use_stderr()`, or `e.print()` / `e.exit()`.
Rendering: `render_help` (short, `-h` form),
`render_long_help` (`--help` form: long_about, long_help,
next-line), `render_usage`, `render_version`,
`render_long_version`, `print_*` stdout forms, English
`render_*_string` twins. **Return values of `render_*` are
0 — measure the out string.**
Customisation: `long_about/long_version`, `before_help/
after_help/before_long_help/after_long_help`,
`help_template`, `help_heading` + `next_help_heading`,
`display_order` + `clap_next_display_order`,
`clap_subcommand_help_heading`, `hide`, `hide_default_value/
hide_possible_values/hide_env_values`, `color(CLAP_COLOR_*)`
+ `Styles::new().header("1").error("1;31")...` attached via
`cmd.styles(&styles)` (SGR code strings, `""` disables),
`term_width/max_term_width` (COLUMNS honoured),
`sequence_width(true)` opt-in terminal-truth widths
(default per-char clap parity; `clap_str_width`,
`clap_str_width_seq`, `clap_char_width` helpers).

## 6. Shell completions (AOT)

```pirbaba
let mut out: String = string_new();
let s0: i64 = string_init(&mut out);
let n: i64 = clap_generate_string(CLAP_SHELL_BASH, &cmd, "demo", &mut out);
// clap_generate(shell, &cmd, bin, &mut nijlekha)  Banglish form
// clap_generate_to_file(shell, &cmd, bin, path)   write directly
// clap_shell_from_name("zsh") -> CLAP_SHELL_ZSH or -1
```
bash/zsh/fish/elvish/powershell, subcommands, visible
aliases, possible values with help/hide, value hints.
Byte-identical to clap_complete 4.6.10 on measured harness
trees (90/90); see PARITY for scope. Example:
`examples/generate/` (`--generate bash|...|man`).

## 7. Dynamic completions

Call first in `main`; shells drive it via the upstream
`COMPLETE` env protocol (registration script + callback):

```pirbaba
fn main() -> i64 {
  let mut cmd: Command = build_cmd();
  if cmd.complete_env("demo") { return 0; }
  let mut m: ArgMatches = cmd.get_matches();
  ...
}
```
`COMPLETE=bash ./demo` prints registration; callbacks use
`COMPLETE=<shell> ./demo -- <words...>` +
`_CLAP_COMPLETE_INDEX`/`_CLAP_IFS` (923/923 Step 13 harness
cases byte-exact vs real clap, incl. custom/static/external/
multicall candidates; bin is explicit and used as-is, even
empty). Variants:
`clap_complete_env(&cmd, bin)` (exits 2 on upstream error),
`clap_complete_env_exit` (-1/0/2, never exits), `_with`
(explicit completer path), `_with_nij`, `_var` (custom env
var), `clap_complete_registration[_with]`,
`clap_complete_candidates` (values-only helper).
Custom candidates (free functions, CL36 — no method slots):

```pirbaba
kaj my_fn(ctx: songkhya) -> songkhya {
  dhoro cur: nijlekha = nijlekha_notun();
  dhoro s0: songkhya = nijlekha_shuru(&bodlano cur);
  dhoro n: songkhya = clap_completer_current(ctx, &bodlano cur);
  dhoro i: songkhya = clap_completer_arg_index(ctx);
  ferot clap_completer_push_value(ctx, "candidate");
}
dhoro z: songkhya = clap_arg_value_completer(&bodlano arg, my_fn);
dhoro c: CompletionCandidate = clap_candidate_new("fast");
dhoro h: songkhya = clap_candidate_help(&bodlano c, "fast mode");
dhoro z2: songkhya = clap_arg_add_candidate(&bodlano arg, &c);
dhoro z3: songkhya = clap_arg_path_completer(&bodlano arg, CLAP_HINT_FILE_PATH);
dhoro z4: songkhya = clap_arg_path_extension(&bodlano arg, "txt");
dhoro z5: songkhya = clap_arg_path_stdio(&bodlano arg);
dhoro z6: songkhya = clap_arg_path_current_dir(&bodlano arg, "beta");
dhoro z7: songkhya = clap_candidate_add_prefix(&bodlano c, "pre-");
// external subcommands: clap_command_add_sub_candidate(&mut cmd, &c),
// clap_command_subcommand_completer(&mut cmd, f)
```
Priority: custom > static > possible values > value-hint
path (upstream strict-exclusive). Candidate setters return
`songkhya`, not the candidate — no chaining.

## 8. Man pages

```pirbaba
let mut man: Man = Man::new(&cmd)
  .title("demo").section("1").date("2026-12-21")
  .source("demo 1.0").manual("Demo Manual");
let n: i64 = man.render_string(&mut out);   // bytes appended
let ok: bool = man.get_filename_string(&mut fname);  // "demo.1"
// man_generate_to(&cmd, "man/")        whole subcommand tree
// clap_man_generate_to(&man, "man/")   this page only
// clap_man_render_<section>(&man, &mut out)  per-section roff
```
NAME/SYNOPSIS/DESCRIPTION/OPTIONS/SUBCOMMANDS/EXTRA/
VERSION/AUTHORS; byte-identical to clap_mangen on measured
trees. Per-section calls each emit the preamble (upstream
form); version section returns -1 when no version set.

## 9. Derive (schema codegen)

No native derive yet (CL20); declare a schema, generate
builder code + typed struct with `tools/derive/`, check the
output in (CI drift-checks it). See
[DERIVE_DESIGN.md](DERIVE_DESIGN.md) and
`examples/derive/{schema.toml,generated.prr,main.prr}`.

```toml
name = "greet"
version = "1.0"
about = "Greet a person"
[[arg]]
id = "count"
long = "count"
default = "1"
type = "i64"
min = 1
max = 10
[[arg]]
id = "mode"
long = "mode"
type = "value_enum"
variants = ["normal", "loud"]
rename_all = "kebab-case"
ignore_case = true
[[subcommand]]
name = "add"
[[subcommand.arg]]
id = "file"
required = true
type = "string"
```

```pirbaba
byabohar generated;
kaj mul() -> songkhya {
  dhoro bodlano args: GreetArgs = greet_parse();
  dhoro times: songkhya = greet_args_count(&args);
  jodi greet_args_add_present(&args) {
    dhoro bodlano file: nijlekha = nijlekha_notun();
    dhoro fs: songkhya = nijlekha_shuru(&bodlano file);
    dhoro got: bul = greet_args_add_file(&args, &bodlano file);
  }
  // English twin: GreetArgsEn + greet_args_to_en(&args, &mut en)
  ferot 0;
}
```
Schema covers subcommands, groups, conflicts/requires, env,
aliases, possible values, count/append/flag/set_false,
defaults incl. `default_value_if`/`default_os`, typed
string/i64/u64/f64/bool/count/value_enum/os_string/path_buf,
`rename_all` + per-variant overlays. Generated:
`build_<name>_command()`, typed getters, `<Name>Args` +
`_parse/_try_parse/_try_parse_from` + `_args_<field>`
accessors (chunked past 8 fields, max 56, same accessors),
String twin. Subcommand fields are flattened
(`add_present`, `add_file`).

## 10. Trilingual surface

English, Banglish and Bangla are all first-class (1:1:1);
type names stay clap's (`Command`/`Arg`/`ArgMatches`, CL1).

```pirbaba
// English
let mut cmd: Command = Command::new("demo");
let got: bool = m.get_one_string("name", &mut who);   // who: String
// Banglish
dhoro bodlano cmd: Command = Command::notun("demo");
dhoro got: bul = m.get_one("name", &bodlano who);     // who: nijlekha
dhoro got2: bul = m.ekta_nao("name", &bodlano who);   // Banglish alias
// Bangla
ধরো বদলানো cmd: Command = আদেশ_নতুন("demo");
ধরো got: বুল = m.একটা_নাও("name", &বদলানো who);        // who: নিজলেখা
```
Builder method names are mostly shared English
(`.long/.required/.help`) with Banglish aliases for core
setters (`lomba`, `abosshok`, `sahajjo`, ...); constructors
and getters have Bangla-script forms. Working demos:
`examples/demo_en`, `examples/demo` (Banglish),
`examples/demo_bn` — same program, same `--help` output.
Macros: `command!("demo","1.0","About")`,
`arg!("name","name","help")`, `command_bn!(...)`,
`value_parser!("i64")`.

### Localized help/errors (Step 7, opt-in)

Upstream clap has no i18n. pirbaba-clap can render help
headings and error templates in Bangla or Banglish:

```pirbaba
let s: i64 = clap_set_locale(&mut cmd, CLAP_LOCALE_BANGLA);
// or CLAP_LOCALE_BANGLISH / CLAP_LOCALE_ENGLISH (default)
```

Subcommands inherit the root locale (nearest set ancestor)
unless they set their own — an explicit
`CLAP_LOCALE_ENGLISH` on a subcommand overrides a
Bangla/Banglish root, and `clap_set_locale(&mut sub, -1)`
clears back to inherit. `clap_get_locale` returns the
effective (inherited) locale. Locale lives on the Command,
not in process-global state (Step 13 removed the remaining
render/parse globals the same way: colour, Styles,
sequence-width, long-vs-short help, parse-in-flight state),
so separate Command trees can parse and render help/errors
concurrently — different locales, colour modes, Styles,
long/short formats — without bleeding into each other
(`tests/thread_locale`, `tests/thread_render`). One
Command tree must still not be shared across threads, and
the arena is one process-wide epoch (concurrent parses
need it off) — see API.md thread-safety for the exact
supported/unsupported sharing. Default English is byte-identical to
upstream. User-supplied about/help text is not translated
(a user string containing a template phrase verbatim will
be translated too — documented caveat).

## 11. Introspection and other corners

Count+at accessors (no iterators): `cmd.get_arguments_count/
get_argument_at`, `get_subcommands_*`, `get_groups_*`,
`find_subcommand`, `has_subcommands`, `get_name/get_version/
get_about/get_long_about/get_author/get_bin_name` (+
`_string` twins), `get_aliases_count/at`, `is_hide_set`;
arg `get_id/get_long/get_short/get_help/get_long_help/
get_value_name/get_action/get_possible_values_count/at/
get_aliases_*/get_env/get_default_value/get_num_args_min/max/
get_value_hint/get_display_order/get_help_heading`,
`is_required/is_positional/is_global/is_hide_set/is_last/
is_trailing_var_arg/is_ignore_case/is_os_string`;
matches `ids_count/at`, `index_of`, `contains_id`,
`value_source`, `remove_one/remove_many`, occurrences
family. Handles returned are shared — mutating an
introspected `Arg` mutates the registered one. There is no
`pub` marker in Pirbaba: `cl_*` names are internal by
convention, everything else in API.md is public surface.

Re-parsing in a long-running process leaks memory per
parse by default (measured Step 10 on Pirbaba 0.12.0:
~24 KB/parse reusing one `Command`, ~30 KB/iteration
rebuilding it; 50,000 parses ≈ 1.16 GB peak RSS).
Parse-once CLIs are unaffected. Daemons/REPLs should use
the Step 11 arena: build the `Command`, call
`clap_arena_begin()` once, `clap_arena_reset()` after each
parse (copy out kept values first), `clap_arena_end()`
when done. Epoch handles (`ArgMatches`/`ClapError`, a
`Command` built inside the epoch) are invalid after reset;
the pre-built `Command` survives. Caller-owned `nijlekha`
out-params are outside the arena. Measured flat at
50,000 parses with reset (~11.5 MB peak RSS, root /
subcommand / error / help / rebuild loops) vs linear
growth without. Numbers and method: README "Limits
(honest)"; API: docs/API.md "Arena reset for re-parsers".

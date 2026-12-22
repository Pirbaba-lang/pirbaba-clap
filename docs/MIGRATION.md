# Migrating from Rust clap 4 to pirbaba-clap (Step 12)

pirbaba-clap 0.13.0 is a behaviour/API-shape clone of clap
4.6.10 in Pirbaba. Most builder code transliterates
mechanically; the differences below are the ones that will
actually bite. Parity status per row (DONE/PARTIAL/MISSING,
measured exactness) is in [PARITY.md](PARITY.md); full
signatures are in [API.md](API.md).

## The five structural differences

1. **`.arg(...)` exists since 0.7.0** (Pirbaba 0.12 lifted
   the CL11 reserved name); `arg_new` / `add_arg` remain
   and are what most examples use.
   ```rust
   // Rust
   Command::new("demo").arg(Arg::new("name").long("name").required(true))
   ```
   ```pirbaba
   // Pirbaba (English): create + register + chain in one call
   let mut cmd: Command = Command::new("demo");
   let mut name: Arg = cmd.arg_new("name").long("name").required(true);
   // or build first, then register (handle is shared, later
   // chaining on `name` still mutates the registered arg):
   let mut count: Arg = Arg::new("count").long("count");
   cmd = cmd.add_arg(&count);
   ```
   Same pattern: `.subcommand(sub)` → `cmd.subcommand(&sub)`
   or `cmd.subcommand_new("add")` (returns the subcommand
   handle); `.group(g)` → `cmd.add_group(&g)` or
   `cmd.group_new("output")`. Note `ArgGroup::add_arg(id)`
   takes an id *string*, unlike `Command::add_arg(&Arg)`.
   Pirbaba 0.12 lifted CL11 and 0.7.0 restored `.arg()` per
   [REPIN_0_12.md](REPIN_0_12.md) — `arg_new`/`add_arg` code
   keeps working either way.

2. **Handles are shared, nothing is consumed.** There is no
   `self` move: builder methods mutate the handle and return
   a copy of it. `get_matches` does not consume the command
   (re-parsing the same `Command` works and is tested), which
   is why upstream `get_matches_mut` /
   `try_get_matches_from_mut` are honest aliases here:
   `clap_get_matches_mut(&mut cmd)`,
   `clap_try_get_matches_from_mut(&mut cmd, &argv)`.
   Corollary: keeping an `Arg` handle and chaining on it
   later mutates the already-registered arg — convenient,
   but aliasing bugs are yours to avoid.

3. **Out-params and `_string` variants instead of
   `Option<&String>` / generics.** No overloads and
   `String`/`nijlekha`/`নিজলেখা` are distinct structs (CL12),
   so owned-string results use out-params, with an English
   `_string` twin for every Banglish out-param API:
   ```rust
   let who: &String = m.get_one::<String>("name").unwrap();
   let times: u8 = *m.get_one::<u8>("count").unwrap();
   ```
   ```pirbaba
   let mut who: String = string_new();
   let s0: i64 = string_init(&mut who);
   let got: bool = m.get_one_string("name", &mut who); // false = absent
   let times: i64 = m.get_one_i64("count", 1);         // fallback arg
   ```
   Banglish/Bangla code uses `m.get_one("name", &bodlano who)`
   with `who: nijlekha` / `m.একটা_নাও(...)` with `নিজলেখা`.
   `try_get_one::<T>` → tri-state codes: `try_get_one`
   returns 1 present / 0 absent / -1 unknown id; typed
   `try_get_one_i64/u64/f64/bool/os` add -2 = downcast
   mismatch (message via `clap_matches_error_downcast`).

4. **Enums become `CLAP_*` constants; u64 is a bit pattern.**
   `ArgAction::SetTrue` → `.action_set_true()` or
   `.action(CLAP_ACTION_SET_TRUE)`; `ErrorKind` →
   `e.kind() == CLAP_ERR_INVALID_VALUE`; `ColorChoice` →
   `.color(CLAP_COLOR_AUTO)`; `ValueHint::FilePath` →
   `.value_hint(CLAP_HINT_FILE_PATH)`. There is no u64 type
   (CL19): `value_parser_u64` / `get_one_u64` move values as
   signed-word bit patterns — compare/print accordingly.

5. **Newer surface is free functions, not methods.** The
   library sits exactly at Pirbaba's ~512 total impl-method
   cap incl. std (CL36), so Step 5/6 API ships as `clap_*`
   free functions with the handle first. Upstream
   `cmd.next_display_order(n)` → `clap_next_display_order(&mut cmd, n)`;
   `arg.short_alias('x')` → `clap_arg_short_alias(&mut arg, 120)`
   (byte code, not a char/string); `CompletionCandidate::new(..).help(..)`
   → `clap_candidate_new(..)` + `clap_candidate_help(&mut cand, ..)`
   (setters return `songkhya`, not the candidate — no chaining).

## Mapping table

| Rust clap 4 | pirbaba-clap | Notes |
|---|---|---|
| `Command::new("x")` | `Command::new("x")` / `Command::notun` / `আদেশ_নতুন` | type names stay English (CL1) |
| `.version/.about/.author/.bin_name(..)` | same names | author not in default help (upstream too); man AUTHORS renders it |
| `.long_about/.long_version/.before_help/.after_help` (+long forms) | same | `--help`/`help` = long, `-h` = short |
| `.arg(a)` / `.args([...])` | `cmd.arg_new(id)...` / `cmd.add_arg(&a)` / `cmd.args(&vec)` | CL11, see above; bulk `args` untested |
| `.mut_arg(id, \|a\| ...)` | `cmd.mut_arg(id)` returns handle | no closure; chain on the handle |
| `.subcommand(s)` | `cmd.subcommand(&s)` / `cmd.subcommand_new("add")` | nesting, `help sub` work |
| `.get_matches()` | `cmd.get_matches()` | exits 0 help/version, 2 errors |
| `.try_get_matches()` / `_from(itr)` | `cmd.try_get_matches()` / `cmd.try_get_matches_from(&argv)` | argv[0] = program name; help/version = `bhul(ClapError)` DISPLAY_* |
| `.get_matches_from(itr)` | `cmd.get_matches_from(&argv)` | exiting form |
| `*_mut` entry points | `clap_get_matches_mut`, `clap_try_get_matches_from_mut` | aliases; handles already reusable |
| `.disable_help_flag(true)` etc. | same names (+`disable_help_subcommand`) | |
| `.arg_required_else_help(true)` | same | distinct from `subcommand_required` (real MissingSubcommand error) |
| `.infer_long_args/.infer_subcommands` | same | ambiguous prefix = unknown + similar tip |
| `.override_usage/.help_template` | same | template tokens `{about} {usage} {options} ...` |
| `.color(ColorChoice::Auto)` | `.color(CLAP_COLOR_AUTO)` | NO_COLOR/tty aware |
| `.styles(Styles::styled()...)` | `Styles::new().header("1")...` + `cmd.styles(&s)` | slots are ANSI SGR code strings, not anstyle types; `""` disables a slot |
| `.term_width/.max_term_width` | same | explicit width wins, 0 = no wrap; COLUMNS honoured (COLUMNS=0 deviation, PARITY) |
| `.display_order(n)` / `.next_display_order(n)` | `.display_order(n)` / `clap_next_display_order(&mut cmd, n)` | n<0 disables auto-assignment (unset = 999) |
| `.alias/.visible_alias` (cmd + arg) | same | short aliases: `clap_arg_short_alias(&mut a, byte)` / `..._visible_...` |
| `.propagate_version/.global` (arg) | same | |
| `.multicall/.allow_external_subcommands/.args_conflicts_with_subcommands/.ignore_errors/.no_binary_name` | same names | external raw args stored under `""` |
| `Arg::new(id).long/.short('n')/.help/.value_name` | same, but `.short("n")` takes a string (first char) or `.short_akkhor('n')` | |
| `.required/.default_value/.default_values/.default_missing_value` | same | `default_values(&vektor<nijlekha>)` |
| `.default_value_if(id, val, default)` | `.default_value_if("id=val", default)` | packed condition (CL14); bare `"id"` = present; `default_value_ifs` adds rules, first match wins |
| `.default_value_os/.default_values_os` | same names; append-one = `clap_arg_default_value_os_add(&mut a, &os)` | `default_values_os` takes `vektor<songkhya>` of OsString handles |
| `.action(ArgAction::Count)` | `.action_count()` / `.action(CLAP_ACTION_COUNT)` | presets for all 7 actions |
| positional via `.index(1)` | same (+ `.positional(1)` alias) | no long/short also implies positional |
| `.num_args(2)` / `.num_args(0..=1)` | `.num_args(2)` / `.num_args_range(0,1)` / `num_args_min/max/any` | no range-literal type |
| `.value_delimiter(',')` | `.value_delimiter(",")` | first char is the delimiter; `.value_delimiter_akkhor(',')` char form |
| `.allow_hyphen_values/.allow_negative_numbers/.require_equals/.last/.trailing_var_arg` | same names | |
| `.conflicts_with/.requires` (+`_all`) | same; `_all` takes `&vektor<nijlekha>` | |
| `.required_unless_present[_any/_all]/.exclusive/.overrides_with/.args_override_self` | same names | |
| `ArgGroup::new(id).args([...]).required/.multiple/.conflicts_with/.requires` | `cmd.group_new(id).add_arg("a")...` or `ArgGroup::new(id)` + `cmd.add_group(&g)` | `add_arg` takes id string here |
| `.value_parser(value_parser!(u64))` | `.value_parser_u64()` or `value_parser!("u64")` bound to a `ValueParser`, then `.value_parser(&vp)` | string-name macro (CL28 blocks type token) |
| ranged parser `value_parser!(u64).range(..)` | `.value_parser_ranged_u64(lo, hi)` / `value_parser!("ranged_u64", lo, hi)` | error text `42 is not in 1..=10` |
| `value_parser!(bool)` / boolish | `.value_parser_bool()` / `.value_parser_boolish()` | strict bool = InvalidValue, boolish = ValueValidation (upstream split) |
| custom parser `fn(&str)->Result` | `.value_parser_custom(f)` / `_custom_msg(f, msg)`, `f: fn(ptr,len)->songkhya` nonzero = valid | CL13 |
| `PossibleValuesParser::new([...])` | `.possible_value("red")` per value (+`possible_value_help/hide/alias/visible_alias`, `.ignore_case(true)`) | upstream has no `possible_values` spelling in 4.6 either |
| `#[derive(ValueEnum)]` | `ValueEnum::new("mode").variant("fast")...` + `arg.value_enum(&ve)`; read via `get_value_enum` / `get_value_enum_index` | or derive-schema `type="value_enum"` (below) |
| `value_parser!(OsString/PathBuf)` | `.value_parser_os_string()` / `.value_parser_path_buf()`; read `get_one_os` / `get_many_os_at` | non-UTF8 argv/env preserved; String args reject with InvalidUtf8 |
| `.env("VAR")` | `.env("VAR")` (+`hide_env`, `hide_env_values`) | CLI > env > default; `value_source(id) == CLAP_SOURCE_ENV` |
| `.hide/.hide_default_value/.hide_possible_values/.help_heading/.next_line_help/.long_help` | same names | `next_help_heading` on Command for following args |
| `m.get_one::<String>(id)` | `m.get_one_string(id, &mut out)` -> bool | Banglish `get_one`/`nijlekha` |
| `m.get_one::<i64/u64/f64/bool>(id)` | `m.get_one_i64/u64/f64/bool(id, fallback)` | fallback instead of Option |
| `m.get_flag/.get_count` | same names | |
| `m.get_many::<String>(id)` | `m.get_many(id, &mut vec)` -> count; `get_many_at`, `get_many_count` | caller inits the vektor |
| `m.contains_id/.value_source/.index_of` | same names | source = CLAP_SOURCE_* |
| `m.ids()` | `m.ids_count()` + `m.ids_at(i, &mut out)` | count+at, no iterator |
| `m.get_occurrences(id)` | `m.get_occurrences(id, &mut vec)` (flattened) + `get_occurrences_count/get_occurrence_count/get_occurrence_at` | |
| `m.remove_one/.remove_many` | same names, out-param + bool/count | |
| `m.subcommand()` | `m.has_subcommand()` + `m.subcommand_name(&mut out)` + `m.subcommand_matches()` | canonical name stored |
| `Error::kind/.exit_code/.print/.exit` | `e.kind()` (CLAP_ERR_*), `e.exit_code()`, `e.print()`, `e.exit()`, `e.message(&mut out)`, `e.use_stderr()` | all 17 upstream kinds |
| `cmd.render_help/.render_long_help/.render_usage/.render_version` | same names, out-param | return value is 0 — measure the string |
| `command!()` / `arg!(-n --name <NAME>)` | `command!("demo","1.0","About")` / `arg!("name","name","help")` | literal-token forms blocked (CL28/CL35) |
| introspection `get_arguments/get_subcommands/...` | count+at: `get_arguments_count/get_argument_at`, `get_subcommands_*`, `get_groups_*`, arg `get_id/get_long/get_short/get_help/is_required/get_action/...` | shared handles out |

## Derive: schema codegen instead of `#[derive(Parser)]`

There is no native derive (no proc-macros/attributes in
released Pirbaba, CL20) and it is not faked. The equivalent
is a schema file + the Pirbaba codegen tool in
`tools/derive/` (see [DERIVE_DESIGN.md](DERIVE_DESIGN.md)):

```toml
# schema.toml
name = "greet"
version = "1.0"
about = "Greet a person"

[[arg]]
id = "name"
short = "n"
long = "name"
required = true
type = "string"
env = "GREET_NAME"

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
ignore_case = true
default = "normal"

[[subcommand]]
name = "add"
[[subcommand.arg]]
id = "file"
required = true
type = "string"
positional = true
```

(Step 10: `long` defaults to the kebab-case id like clap
derive, so a positional must say `positional = true`, and a
short-only arg that must stay short-only says
`no_long = true`. Full key reference: [SCHEMA.md](SCHEMA.md).)

Generate, check the output in, consume the typed form:

```sh
pirbaba-clap-derive schema.toml   # emits generated.prr; CI drift-checks it
```

```pirbaba
byabohar generated;
kaj mul() -> songkhya {
  dhoro bodlano args: GreetArgs = greet_parse();       // Parser::parse()
  dhoro bodlano name: nijlekha = nijlekha_notun();
  dhoro s0: songkhya = nijlekha_shuru(&bodlano name);
  dhoro got: bul = greet_args_name(&args, &bodlano name);
  dhoro times: songkhya = greet_args_count(&args);
  jodi greet_args_add_present(&args) { /* subcommand fields are
     flattened: greet_args_add_file(&args, &bodlano file) */ }
  ferot 0;
}
```

Mapping notes: schema keys mirror derive attributes
(`long/short/help/default/required/env/conflicts/requires/
aliases/possible values/action = "append"|"count"|flag/
set_false`, types `string/i64/u64/f64/bool/bool_value/count/
value_enum/os_string/path_buf`, `default_os/defaults_os`,
`rename_all` + `[[arg.variant]]` overlays for ValueEnum
casing). Step 10: values are strictly typed
(`required = "yes"` / `num_args = "two"` are schema errors),
duplicate keys and unknown relation targets error at
codegen, multi-value args (`num_args > 1`, ranges,
`value_delimiter`) generate `vektor` fields, optional
scalar fields get `<field>_present` accessors,
`[[shared]]` + `use_shared` is the `#[command(flatten)]`
equivalent, root/subcommand command keys are at parity,
and nested subcommands are a documented schema limit
(builder API only). See [SCHEMA.md](SCHEMA.md). Generated surface: `build_<name>_command()`, typed
getters `<prefix>_<field>(m, ...)`, struct form
`<Name>Args` + `<prefix>_parse()` / `_try_parse(&mut out)` /
`_try_parse_from(argv, &mut out)` + `<prefix>_args_<field>`
accessors, plus an English `String` twin (`<Name>ArgsEn`,
`<prefix>_args_to_en`). Limits: struct form chunks at 8
fields (max 56, CL26) behind the same accessors; subcommand
fields flattened (CL23); `try_parse` fills `&mut out`
(CL22). The schema is a second source of truth — that is
the honest cost until native derive lands.

## Completions (clap_complete)

AOT generation:
```pirbaba
// shell: CLAP_SHELL_BASH/ZSH/FISH/ELVISH/POWERSHELL, or
// clap_shell_from_name("bash") -> id (-1 unknown)
let n: i64 = clap_generate_string(CLAP_SHELL_BASH, &cmd, "demo", &mut out);
// Banglish out-param: clap_generate(shell, &cmd, "demo", &bodlano out)
// to a file:        clap_generate_to_file(shell, &cmd, "demo", "demo.bash")
```
Byte-identical to clap_complete 4.6.10 on the measured
harness trees (90/90 static outputs, Step 6); not a
universal snapshot claim. Value hints
(`.value_hint(CLAP_HINT_FILE_PATH)` etc.) feed bash/zsh/fish
templates like upstream.

Dynamic completion (upstream `unstable-dynamic` protocol):
```pirbaba
fn main() -> i64 {
  let mut cmd: Command = build_cmd();
  if cmd.complete_env("demo") { return 0; }  // or clap_complete_env(&cmd, "demo")
  let mut m: ArgMatches = cmd.get_matches();
  ...
}
```
`COMPLETE=bash ./demo` prints the registration script;
shells call back with `COMPLETE=<shell> ./demo -- <words...>`
plus `_CLAP_COMPLETE_INDEX`/`_CLAP_IFS`, exactly like
upstream (372/372 dynamic harness cases byte-exact).
Non-exiting variants: `clap_complete_env_exit` (-1/0/2),
`_with` (explicit completer), `_with_nij`, `_var` (custom
env var); registration rendering: `clap_complete_registration[_with]`;
values-only helper: `clap_complete_candidates`.
Custom completers (free functions, CL36):
```pirbaba
kaj my_fn(ctx: songkhya) -> songkhya {
  dhoro i: songkhya = clap_completer_arg_index(ctx);
  ferot clap_completer_push_value(ctx, "candidate");
}
dhoro z: songkhya = clap_arg_value_completer(&bodlano arg, my_fn); // lazy, not prefix-filtered
dhoro c: CompletionCandidate = clap_candidate_new("fast");
dhoro h: songkhya = clap_candidate_help(&bodlano c, "fast mode");
dhoro z2: songkhya = clap_arg_add_candidate(&bodlano arg, &c);     // static, prefix-filtered
dhoro z3: songkhya = clap_arg_path_completer(&bodlano arg, CLAP_HINT_FILE_PATH);
dhoro z4: songkhya = clap_arg_path_extension(&bodlano arg, "txt");
// external subcommands: clap_command_add_sub_candidate /
// clap_command_subcommand_completer
```
Priority is upstream strict-exclusive: custom > static >
possible values > value-hint path.

## Man pages (clap_mangen)

```pirbaba
let mut man: Man = Man::new(&cmd).title("demo").section("1")
  .date("2026-12-21").source("demo 1.0").manual("Demo Manual");
let n: i64 = man.render_string(&mut out);        // bytes appended
let mut fname: String = string_new();
let ok: bool = man.get_filename_string(&mut fname); // "demo.1"
// whole tree:  man_generate_to(&cmd, "man/") -> files written
// one page:    clap_man_generate_to(&man, "man/") -> 1 / negative
// per-section: clap_man_render_title/name_section/synopsis_section/
//   description_section/options_section/subcommands_section/
//   extra_section/version_section/authors_section(&man, &mut out)
```
Each per-section call emits the roff preamble like upstream;
`clap_man_render_version_section` returns -1 with no version
(upstream panics — documented divergence).

## What does not migrate (yet)

- Native `#[derive(Parser/Args/Subcommand/ValueEnum)]` (CL20)
  — schema codegen above.
- Literal-token `arg!(-n --name <NAME> "help")`, type-token
  `value_parser!(u64)`, zero-arg `command!()` (CL28/CL30/CL35).
- Nothing for `.arg()` any more: restored in 0.7.0 (Pirbaba >= 0.12).
- Method-shaped Step 5/6 API until the impl-method cap lifts
  (CL36) — free functions are the supported form.
- Generic typed getters (`get_one::<MyType>`) — only the
  built-in i64/u64/f64/bool/OsString/ValueEnum families.

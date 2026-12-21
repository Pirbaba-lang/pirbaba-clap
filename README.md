# pirbaba-clap

A clone of [clap](https://github.com/clap-rs/clap) (the Rust CLI
argument parser, v4.6) written in [Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Behaviour / API-shape copy with attribution; no Rust source copied.
This repo also dogfoods Pirbaba: every compiler/std problem hit is
logged in [docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 4 (package 0.4.0) — completion/man
byte-exactness on measured trees, derive chunked structs,
exactness residue, OsString/ValueEnum/macros, sequence-width
decision, release hygiene, on top of Steps 1+2+3.** This is not full clap parity. See [docs/PARITY.md](docs/PARITY.md) for the honest
DONE / PARTIAL / MISSING matrix and
[docs/DERIVE_DESIGN.md](docs/DERIVE_DESIGN.md) for the derive
story.

## Quickstart (English)

The library is usable end to end in English Pirbaba. Owned-string
out-params use `_string`-suffixed variants (`get_one_string`)
because Pirbaba has no method overloads and `String` / `nijlekha`
/ `নিজলেখা` are distinct structs (CL12 in the problems log).

```pirbaba
use std;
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
  let mut m: ArgMatches = cmd.get_matches();
  let mut who: String = string_new();
  let s0: i64 = string_init(&mut who);
  let got: bool = m.get_one_string("name", &mut who);
  let times: i64 = m.get_one_i64("count", 1);
  // ... print "Hello <who>!" `times` times
  return 0;
}
```

## Quickstart (Banglish)

```pirbaba
byabohar std;
byabohar clap;

kaj mul() -> songkhya {
  dhoro bodlano cmd: Command = Command::notun("demo")
    .version("0.1.0")
    .author("Pirbaba contributors")
    .about("Simple program to greet a person");
  dhoro bodlano name: Arg = cmd.arg_new("name")
    .short("n").long("name").value_name("NAME")
    .help("Name of the person to greet").required(sotto);
  dhoro bodlano count: Arg = cmd.arg_new("count")
    .short("c").long("count").value_name("COUNT")
    .help("Number of times to greet").default_value("1");
  dhoro bodlano m: ArgMatches = cmd.get_matches();
  dhoro bodlano who: nijlekha = nijlekha_notun();
  dhoro s0: songkhya = nijlekha_shuru(&bodlano who);
  dhoro got: bul = m.get_one("name", &bodlano who);
  dhoro times: songkhya = m.get_one_i64("count", 1);
  // ... print "Hello <who>!" `times` times
  ferot 0;
}
```

Bangla works too: `আদেশ_নতুন`, `m.একটা_নাও("name", &বদলানো who)`
with `who: নিজলেখা` — see
[examples/demo_bn](examples/demo_bn/main.prr). Type names stay
clap's `Command`/`Arg`/`ArgMatches` in all three languages —
Pirbaba has no type alias yet (CL1).

`$ demo --help`

```
Simple program to greet a person

Usage: demo [OPTIONS] --name <NAME>

Options:
  -n, --name <NAME>    Name of the person to greet
  -c, --count <COUNT>  Number of times to greet [default: 1]
  -d, --debug          Turn debugging information on
  -h, --help           Print help
  -V, --version        Print version
```

Consume it as a Pirbaba package dependency (like pirbaba-gui):

```toml
[dependencies]
clap = { path = "../.." }   # or a registry/git source later
```

then `pirbaba fetch && pirbaba build`. Examples:
[examples/demo_en](examples/demo_en/main.prr) (English),
[examples/demo](examples/demo/main.prr) (Banglish, also
[examples/demo.prr](examples/demo.prr), byte-identical),
[examples/demo_bn](examples/demo_bn/main.prr) (Bangla),
[examples/subcommand](examples/subcommand/main.prr),
[examples/generate](examples/generate/main.prr)
(`--generate bash|zsh|fish|elvish|powershell|man`), and
[examples/derive](examples/derive/main.prr) (schema codegen).

## What works (Steps 1+2+3+4, tested)

- **Builder core**: `Command`/`Arg`/`ArgMatches`, long/short
  flags, `--opt=value`, attached/combined shorts, positionals,
  `--`, required/default/possible values,
  Set/SetTrue/SetFalse/Count/Append, subcommands, auto
  help/version (long `--help` vs short `-h`), clap-4-style help,
  did-you-mean errors, exit code 2, `try_get_matches_from`.
  Note: registration is `add_arg(&Arg)` / `arg_new(id)`, not
  clap's `.arg(...)` — released Pirbaba 0.11.0 reserves `arg`
  as a name (CL11).
- **Validation**: `conflicts_with(_all)`, `requires(_all)`,
  `required_unless_present` (+any/all), `exclusive`, `ArgGroup`
  (required/multiple/conflicts/requires), `num_args` exact and
  ranges (`num_args_range(0, 1)`, `num_args_min/max/any`),
  `value_delimiter`, `allow_hyphen_values`, `require_equals`,
  `default_missing_value`, `default_values`.
- **Typed values**: `value_parser_i64/u64/ranged_i64/
  ranged_u64/f64/bool/boolish/non_empty_string/custom(_msg)`,
  typed getters `get_one_i64/u64/f64/bool`, `value_hint`.
  Invalid values are clap-style `InvalidValue` errors with the
  range in the message (`42 is not in 1..=10`). u64 values are
  returned as signed-word bit patterns (Pirbaba has no u64
  type, CL19); the custom validator is
  `fn(ptr, len) -> i64` (CL13).
- **Introspection**: argument/subcommand/group count+at
  accessors, arg id/long/short/help/required/action/possible
  values, command name/version/about/bin_name, `ArgMatches`
  `ids_count/at`, `index_of`, `get_occurrences_count`.
- **Completions** (clap_complete equivalent, AOT):
  `clap_generate(shell, &cmd, bin, &mut out)` for bash, zsh,
  fish, elvish, powershell — subcommands, flags, possible
  values, file/dir hints. `clap_generate_string` and
  `clap_generate_to_file` variants; `clap_shell_from_name`.
- **Man pages** (clap_mangen equivalent): `Man::new(&cmd)`,
  `.title/.section/.date/.source/.manual`, `.render(&mut out)`,
  `.render_string`, `.get_filename`, and
  `man_generate_to(&cmd, dir)` for the whole subcommand tree.
  Roff NAME/SYNOPSIS/DESCRIPTION/OPTIONS/SUBCOMMANDS/EXTRA/
  VERSION/AUTHORS.
- **Polish**: arg/subcommand aliases + visible aliases, global
  args, `propagate_version`, `env("VAR")` fallback
  (CLI > env > default, `value_source == CLAP_SOURCE_ENV`),
  `long_about`/`long_version`, before/after (long) help,
  `long_help`, help headings + `next_help_heading`,
  `display_order`, `disable_help_subcommand`,
  `infer_long_args`/`infer_subcommands`, `override_usage`,
  `help_template`, colour (`color(CLAP_COLOR_AUTO/ALWAYS/
  NEVER)`, ANSI headings/errors, `NO_COLOR`/tty aware), help
  wrapping to terminal width.
- **Derive**: no native derive exists in Pirbaba yet (no
  proc-macros/attributes, CL20), so the schema→code generator
  is a Pirbaba program itself (`tools/derive/`, built in CI;
  the Step 2 Python tool is removed). It validates a wider
  schema (subcommands, groups, conflicts/requires, env,
  aliases, possible values, count/append/flag/set_false,
  defaults, typed string/i64/u64/f64/bool/count) and emits
  builder code + typed getters + a typed struct form
  (`GreetArgs`, `greet_parse()`), drift- and error-path-checked
  in CI. Struct form is capped at 8 fields by the compiler
  (CL26) and subcommand fields are flattened (CL23). Design:
  [docs/DERIVE_DESIGN.md](docs/DERIVE_DESIGN.md).
- **Step 3 builder surface**: `mut_arg`, `default_value_if(s)`
  (packed `"cond=value"`), `last(true)`, `trailing_var_arg`,
  `allow_external_subcommands`, `remove_one/remove_many`,
  `try_get_one/try_get_many` (tri-state), `get_occurrences`,
  debug asserts (panic-style error, exit 101), full `Styles`
  (ANSI SGR code strings), dynamic completions
  (`COMPLETE=bash ./demo`, callback `_PIRBABA_CLAP_COMPLETE=1`),
  `get_matches_from`, `no_binary_name`, `ignore_errors`,
  `args_conflicts_with_subcommands`, `multicall`.
- **Exactness**: exclusive/conflict wording and ordering,
  defaults never trigger/satisfy validation (env does), Jaro
  suggestions, ambiguous inference as unknown + similar tip,
  bool/boolish/Rust parse-error wording, smart usage
  (conflict/missing-required/unknown-long), long-help
  next-line format, deferred value-validation ordering
  (unknown beats invalid value; invalid beats help/missing
  value/conflict), args-conflicts-with-subcommands wording.
- **Possible values / ValueEnum**: per-value
  help/hide/alias/visible-alias + `ignore_case` with
  canonical stored values; `ValueEnum` builder equivalent
  with `get_value_enum` / `get_value_enum_index`.
- **OsString**: `value_parser_os_string()` /
  `value_parser_path_buf()`, `get_one_os` / `get_many_os_at`;
  non-UTF8 argv bytes are preserved, and String-typed args
  reject them with clap's `InvalidUtf8` error.
- **Macros**: `command!("demo", "1.0", "About")` and
  `arg!("name", "name", "The name")` textual macros.
  Upstream's literal `arg!(-n --name <NAME>)` spelling is not
  expressible in Pirbaba macros yet (CL28).
Measured exactness (Step 4 harness, scratch only, not
committed): real clap 4.6.10 vs pirbaba-clap on four command
trees (generate demo, demo_en, gitish, nested+alias+help
contexts), 13 outputs each (short/long help, four errors,
version, man, bash/zsh/fish/elvish/powershell). Diff lines
before Step 4: grand **2084** (bash 652, zsh 549, powershell
307, elvish 271, fish 180, long help 88, short help 16,
man 15, missing-required 6, rest 0). After Step 4: **grand
0 — byte-identical on every measured tree/output pair**
(not a universal snapshot-parity claim beyond those trees).
- **Unicode width**: per-char display width modelled on
  unicode-width (wide/emoji=2, combining/ZWJ=0, Bangla spacing
  vowel signs=1) for help alignment/wrapping; বাংলা=3,
  শিক্ষা=4, 中文=4 tested.
- **Trilingual surface**: Banglish core with Banglish aliases,
  English `_string` out-param variants for every public
  out-param API, Bangla constructors/getters with `নিজলেখা`.
  English, Banglish and Bangla demos all build and run in CI.

## Limits (honest)

Byte-identical to clap_complete/clap_mangen only on the
measured harness trees above; man synopsis with
override_usage/required groups/headings and per-section man
rendering still differ beyond them. Width is per-char
(clap parity), an approximation of unicode-width, not the
full table; sequence/grapheme width was measured in Step 4
and deliberately not modelled (see docs/PARITY.md table).
Missing: native derive (CL20), `*_mut` entry variants,
`default_value_os`, `value_parser!`. `.arg()` is still
blocked — latest Pirbaba release is 0.11.0 (CL11), so
`add_arg`/`arg_new` stay; re-pin checklist in
[docs/REPIN_0_12.md](docs/REPIN_0_12.md).
`possible_value` is a Pirbaba spelling — upstream clap 4.6
spells it `value_parser(PossibleValuesParser::new([...]))`.
Full matrix: [docs/PARITY.md](docs/PARITY.md).

## Tests

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
```

Builds six examples, the derive tool, and the in-binary case
program, then shell assertions on stdout/stderr/exit codes,
dynamic-completion env protocol, derive drift/error paths/
wide schema, and shell-syntax / groff checks where those
tools exist (honest skip otherwise). CI installs the latest
released Pirbaba plus zsh/fish/groff and runs the same script.
See [CHANGELOG.md](CHANGELOG.md).

## Licence

MIT (see [LICENSE](LICENSE)). clap is © its contributors,
MIT OR Apache-2.0; this is an independent reimplementation of
its behaviour/API shape.

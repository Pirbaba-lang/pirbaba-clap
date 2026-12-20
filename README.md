# pirbaba-clap

A clone of [clap](https://github.com/clap-rs/clap) (the Rust CLI
argument parser, v4.6) written in [Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Behaviour / API-shape copy with attribution; no Rust source copied.
This repo also dogfoods Pirbaba: every compiler/std problem hit is
logged in [docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 2 — validation, typed values, introspection,
completions, man pages, polish, derive codegen prototype, and a
full English/Bangla/Banglish surface.** This is not full clap
parity. See [docs/PARITY.md](docs/PARITY.md) for the honest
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

## What works (Steps 1+2, tested)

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
  proc-macros/attributes, CL20), so Step 2 ships a schema→
  builder codegen prototype: `tools/pirbaba-clap-derive.py`
  turns `examples/derive/schema.toml` into checked-in builder
  code + typed getters, drift-checked in CI. Design and the
  exact compiler asks: [docs/DERIVE_DESIGN.md](docs/DERIVE_DESIGN.md).
- **Trilingual surface**: Banglish core with Banglish aliases,
  English `_string` out-param variants for every public
  out-param API, Bangla constructors/getters with `নিজলেখা`.
  English, Banglish and Bangla demos all build and run in CI.

## Limits (honest)

Not byte-identical to clap: completion scripts and man pages
are our rendering of the same information; suggestion matching
is edit-distance, not clap's Jaro-Winkler; help alignment and
wrapping use byte width, not Unicode display width (Bangla
help text may misalign). Missing: native derive, dynamic
completions, `Styles` customisation, `mut_arg`,
`default_value_if`, `last`/`trailing_var_arg`, `remove_*`/
`try_get_*`, debug asserts, OsString values, macros.
`possible_value` is a Pirbaba spelling — upstream clap 4.6
spells it `value_parser(PossibleValuesParser::new([...]))`.
Full matrix: [docs/PARITY.md](docs/PARITY.md).

## Tests

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
```

Builds six examples plus the in-binary case program
(138 assertions), then shell assertions on stdout/stderr/exit
codes, derive-codegen drift, and shell-syntax / groff checks
where those tools exist (honest skip otherwise). CI installs
the latest released Pirbaba plus zsh/fish/groff and runs the
same script.

## Licence

MIT (see [LICENSE](LICENSE)). clap is © its contributors,
MIT OR Apache-2.0; this is an independent reimplementation of
its behaviour/API shape.

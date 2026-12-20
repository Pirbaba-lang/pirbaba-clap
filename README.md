# pirbaba-clap

A clone of [clap](https://github.com/clap-rs/clap) (the Rust CLI
argument parser, v4.6) written in [Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Behaviour / API-shape copy with attribution; no Rust source copied.
This repo also dogfoods Pirbaba: every compiler/std problem hit is
logged in [docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 1 — core builder API.** This is not clap parity.
See [docs/PARITY.md](docs/PARITY.md) for the honest
DONE / PARTIAL / MISSING matrix (derive API, shell completions,
man pages, styling, conflicts/groups, typed parsers, … are later
steps).

## Quickstart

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
[examples/demo](examples/demo/main.prr) (also
[examples/demo.prr](examples/demo.prr), byte-identical) and
[examples/subcommand](examples/subcommand/main.prr).

## What works (Step 1, all tested)

- `Command`: `notun/new`, `version`, `about`, `author`, `bin_name`,
  `add_arg(&Arg)`, `arg_new(id)`, `subcommand(&Command)`,
  `subcommand_new(name)`, `disable_help_flag`,
  `disable_version_flag`, `arg_required_else_help`,
  `subcommand_required`, `get_matches()`, `try_get_matches()`,
  `try_get_matches_from(argv)`, `render_help/usage/version`.
- `Arg`: `notun/new`, `long`, `short`, `help`, `value_name`,
  `required`, `default_value`, `possible_value` (one per call),
  `action_set/set_true/count/append`, `index` (positional),
  `takes_value`, `hide`. An Arg with no `long`/`short` is a
  positional, like clap.
- Lexing: `--opt=value`, `--opt value`, `-oValue`, `-o=value`,
  combined shorts `-dvv`, `--` escape, negative-number values,
  `cmd sub --help`, `cmd help sub`.
- Auto `-h/--help` and `-V/--version`; clap-4-style help
  (about, `Usage:`, `Commands:` / `Arguments:` / `Options:`,
  aligned columns, `[default: …]`, `[possible values: …]`).
- `ArgMatches`: `get_one(id, &mut out)`, `get_one_or`,
  `get_one_i64`, `get_flag`, `get_count`, `get_many`,
  `get_many_count/at`, `contains_id`, `value_source`,
  `subcommand_name`, `subcommand_matches`, `has_subcommand`.
- Errors like clap: unknown argument with did-you-mean tip,
  unrecognized subcommand with tip, missing value, missing
  required, invalid value (possible values + similar-value tip),
  unexpected positional/value. `try_*` returns
  `folafol<ArgMatches, ClapError>` (help/version are
  `bhul(ClapError)` with kind `CLAP_ERR_DISPLAY_*`, exit code 0,
  exactly like clap); `get_matches()` prints and exits
  (0 for help/version, 2 for errors, errors to stderr).
- Banglish aliases for the main entry points (`adesh_notun`,
  `jukti_notun`, `mil_nao`, `ekta_nao`, …) and Bangla
  constructors (`আদেশ_নতুন`, `যুক্তি_নতুন`). Type names stay
  clap's `Command`/`Arg`/`ArgMatches` — Pirbaba has no type
  alias yet (CL1 in the problems log).

## Limits (honest)

String values only (no typed `value_parser`); no derive API,
completions, man pages, colour/styling, env vars,
conflicts/requires/groups, aliases, global args, `num_args`
ranges, value delimiters, help templates, or wrapping.
`possible_value` is a Pirbaba spelling — upstream clap 4.6 spells
it `value_parser(PossibleValuesParser::new([...]))`.
Suggestion matching is edit-distance, not clap's Jaro-Winkler.
Full matrix: [docs/PARITY.md](docs/PARITY.md).

## Tests

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
```

Builds the demo, the subcommand example and the in-binary case
program (41 assertions), then 28 shell assertions on
stdout/stderr/exit codes. CI installs the latest released
Pirbaba and runs the same script.

## Licence

MIT (see [LICENSE](LICENSE)). clap is © its contributors,
MIT OR Apache-2.0; this is an independent reimplementation of
its behaviour/API shape.

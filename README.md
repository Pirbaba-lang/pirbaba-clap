# pirbaba-clap

A clone of [clap](https://github.com/clap-rs/clap) (the Rust CLI
argument parser, v4.6) written in [Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Behaviour / API-shape copy with attribution; no Rust source copied.
This repo also dogfoods Pirbaba: every compiler/std problem hit is
logged in [docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 14 remainder (package 0.16.0,
API-freeze candidate, signed in the hosted registry;
requires Pirbaba >= 0.12) — the three flag-blocked
Step 14 slices landed on the user's plain-words
go-ahead: builder-cost perf (build/error/parse
−36–49% on bench trees; error ratio vs real clap
3.09x→1.82x medium, 3.35x→2.15x large, rebuild
method), fish completion perf (large fish generation
11.86→2.56 ms/it, 7.30x→1.58x real clap,
generation-only; all shells faster, byte-identical),
schema external_subcommand/multicall keys + Vec
positional append inference (old schemas generate
byte-identical output; derive regression 800/800,
new shapes 2113/2400 with residue traced to three
pre-existing library divergences). Fuzz round 3
4200/4200 and regression 5123/5123 stand. 1.0
verdict still NOT_READY
(docs/RELEASE_1_0_GATES.md).** This is
not full clap parity. See
[docs/PARITY.md](docs/PARITY.md) for the honest DONE / PARTIAL /
MISSING matrix, [docs/API.md](docs/API.md) for the API
reference, [docs/GUIDE.md](docs/GUIDE.md) for the tutorial,
[docs/MIGRATION.md](docs/MIGRATION.md) for Rust-clap migration,
and [docs/DERIVE_DESIGN.md](docs/DERIVE_DESIGN.md) for derive.

## Quickstart (English)

The library is usable end to end in English Pirbaba. Owned-string
out-params use `_string`-suffixed variants (`get_one_string`)
because `String` / `nijlekha` / `নিজলেখা` are distinct structs.

**Lean imports (method-cap budget, CL36):** Pirbaba caps total
impl methods at ~512 including std. Import only the std modules
you need (as in the quickstarts: alloc/io/vec/string/unicode/
file/fs/env/process) instead of `use std;` — the lean profile
leaves ~45+ methods of headroom for your own types, while full
`std` leaves none. The library itself uses lean imports since
0.8.0, so std symbols no longer arrive transitively through
clap; import net/thread/http/json/map/regex/box/safety yourself
if you use them.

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
byabohar alloc;
byabohar io;
byabohar vec;
byabohar string;
byabohar unicode;
byabohar file;
byabohar fs;
byabohar env;
byabohar process;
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
clap = { path = "../.." }   # or the signed hosted registry (below)
```

then `pirbaba fetch && pirbaba build`. Or consume the
signed hosted registry build (Ed25519 signature verified
by `pirbaba fetch`):

```sh
export PIRBABA_REGISTRY=https://pirbaba-lang.github.io/pirbaba-registry
pirbaba add clap@0.16.0
pirbaba fetch && pirbaba build
```

Examples:
[examples/demo_en](examples/demo_en/main.prr) (English),
[examples/demo](examples/demo/main.prr) (Banglish, also
[examples/demo.prr](examples/demo.prr), byte-identical),
[examples/demo_bn](examples/demo_bn/main.prr) (Bangla),
[examples/subcommand](examples/subcommand/main.prr),
[examples/generate](examples/generate/main.prr)
(`--generate bash|zsh|fish|elvish|powershell|man`),
[examples/derive](examples/derive/main.prr) (schema codegen),
[examples/os_env](examples/os_env/main.prr) (OsString env), and
[examples/realworld](examples/realworld/main.prr)
(ripgrep-style flags + git-style subcommands, Step 7).

## What works (Steps 1-7, tested)

- **Builder core**: `Command`/`Arg`/`ArgMatches`, long/short
  flags, `--opt=value`, attached/combined shorts, positionals,
  `--`, required/default/possible values,
  Set/SetTrue/SetFalse/Count/Append, subcommands, auto
  help/version (long `--help` vs short `-h`), clap-4-style help,
  did-you-mean errors, exit code 2, `try_get_matches_from`.
  Registration: clap's `.arg(&Arg)` spelling is restored
  (Pirbaba 0.12 unreserved the name, CL11 fixed), alongside
  `add_arg(&Arg)` and the ergonomic `arg_new(id)` which
  registers and returns the Arg handle for chaining.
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
  (ANSI SGR code strings), dynamic completions (Step 5:
  upstream `COMPLETE` protocol, below),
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
  `value_parser_path_buf()`, `get_one_os` / `get_many_os_at`,
  `default_value_os(&os)` / `default_values_os` /
  `clap_arg_default_value_os_add`; non-UTF8 argv and env
  bytes are preserved for OsString args, and String-typed
  args reject them with clap's `InvalidUtf8` error
  (`examples/os_env`). Typed try-getters
  `try_get_one_i64/u64/f64/bool/os` return 1 present /
  0 absent / -1 unknown / -2 downcast mismatch (upstream
  `Could not downcast to X, need to downcast to Y` via
  `clap_matches_error_downcast`).
- **Macros**: `command!("demo", "1.0", "About")`,
  `arg!("name", "name", "The name")` and
  `value_parser!("i64")` / `value_parser!("ranged_i64", 1, 10)`
  (bind to a `ValueParser` variable, then
  `.value_parser(&vp)`) textual macros. Upstream's literal
  `arg!(-n --name <NAME>)`, type-token `value_parser!(u64)`
  and zero-arg `command!()` spellings are not expressible in
  Pirbaba macros yet (CL28/CL30/CL35, re-proved on 0.11.0).
- **Dynamic completions** (Step 5, upstream protocol):
  call `clap_complete_env(&cmd, "demo")` first in `main`
  (returns true when completion was handled — exit 0).
  `COMPLETE=bash ./demo` prints the registration script
  (bash/zsh/fish/elvish/powershell); shells call back with
  `COMPLETE=<shell> ./demo -- <words...>` and
  `_CLAP_COMPLETE_INDEX`/`_CLAP_IFS`, exactly like
  clap_complete's unstable-dynamic. Candidates include
  subcommands, options, possible values (help/hide),
  delimiter re-prefix and value-hint path completion.
  Breaking change from Step 3's `_PIRBABA_CLAP_COMPLETE`
  protocol: re-source registration scripts.
- **Man sections**: `clap_man_render_title/name_section/
  synopsis_section/description_section/options_section/
  subcommands_section/extra_section/version_section/
  authors_section(&man, &mut out)` free functions (each
  emits the roff preamble, like upstream per-section calls);
  synopsis handles `override_usage`, required groups and
  help headings.
- **Sequence width opt-in**: `.sequence_width(true)` /
  `clap_str_width_seq(s)` for terminal-truth widths
  (Bangla conjuncts, ZWJ emoji); default stays per-char
  clap parity.
- **Derive depth** (Step 5): schema `default_os`/
  `defaults_os`, `type = "value_enum"` + `variants` +
  `ignore_case`, `os_string`/`path_buf` types, String-twin
  generated struct (`GreetArgsEn`, `greet_args_to_en`),
  wider schema validation errors.
Measured exactness: Step 4 harness (four trees, 13 outputs)
went grand diff **2084 → 0**. Step 5 committed the harness
(`tools/diff-harness/`) and expanded it to five trees
(demo/headings/groups/override/styled) x 15 outputs (help,
long help, man, version, error, five AOT shells in both
fresh-generate and after-help forms): **75/75 byte-identical,
grand diff 0**, plus **287 dynamic registration/callback/
entry cases, all byte-exact** (stdout+stderr+exit) vs real clap. Not a universal
snapshot-parity claim beyond measured trees/features.
- **Unicode width**: per-char display width modelled on
  unicode-width (wide/emoji=2, combining/ZWJ=0, Bangla spacing
  vowel signs=1) for help alignment/wrapping; বাংলা=3,
  শিক্ষা=4, 中文=4 tested.
- **Trilingual surface**: Banglish core with Banglish aliases,
  English `_string` out-param variants for every public
  out-param API, Bangla constructors/getters with `নিজলেখা`.
  English, Banglish and Bangla demos all build and run in CI.
- **Step 7 hardening**: seeded differential fuzzing vs real
  clap 4.6.10 (4 rich trees, parse/help/error/dynamic;
  divergences fixed or logged as measured residue in
  [docs/PARITY.md](docs/PARITY.md)), malformed-argv robustness
  fuzz (invalid UTF-8, huge/deep/delimiter-storm inputs, no
  crash/hang), memcpy + ASCII-width hot-path optimisation,
  lean-import headroom, and opt-in localization:
  `clap_set_locale(&mut cmd, CLAP_LOCALE_BANGLA)` (or
  `CLAP_LOCALE_BANGLISH`) renders help headings and error
  templates in Bangla/Banglish — upstream clap has no i18n.
  Default English stays byte-identical to upstream.

## Limits (honest)

Byte-identical to clap_complete/clap_mangen only on the
measured harness trees above. Width default is per-char
(clap parity) with the full unicode-width 0.2.3 table
(Step 6); sequence width is opt-in (Step 5).
Missing: native derive (CL20), literal-token `arg!` (CL28),
zero-arg `command!()` (CL35). Step 6 API (custom completers,
static candidates, PathCompleter, external candidates, short
aliases, `next_display_order`, `*_mut` entry variants) is free
functions `clap_*`, not methods: the library is exactly at
released Pirbaba's ~512 total impl-method cap (CL36), so new
method-shaped API cannot be added until the cap lifts.
Secondary API is free
functions, not methods, because Pirbaba caps total impl
methods at ~512 including std (CL36; still present in 0.12,
queued for 0.13). Lean imports (above) regain ~45+ methods of
consumer headroom. Package 0.12.0 requires Pirbaba >= 0.12
(`.arg()` spelling, stricter borrow checking); 0.6.0 remains
the last 0.11-compatible release.
`possible_value` is a Pirbaba spelling — upstream clap 4.6
spells it `value_parser(PossibleValuesParser::new([...]))`.
Full matrix: [docs/PARITY.md](docs/PARITY.md).

**Long-running re-parsers: use the arena reset (Step 11).**
By default nothing is reclaimed, so a process that parses
in a loop leaks linearly (Step 10 measurement, Pirbaba
0.12.0: ~24 KB/parse reusing one `Command` on that tree,
~30 KB/iteration rebuilding it; 50,000 parses ≈ 1.16 GB
peak RSS). Build the `Command` once, then bound the loop:

```pirbaba
dhoro ab: songkhya = clap_arena_begin();
jotokkhon cholche {
  dhoro r: folafol<ArgMatches, ClapError> =
    cmd.try_get_matches_from(&argv);
  // copy out the values you keep, then:
  dhoro ar: songkhya = clap_arena_reset();
}
dhoro ae: songkhya = clap_arena_end();
```

All clap-owned epoch storage (matches, errors, tokens,
scratch) bump-allocates in retained 64 KiB chunks that
reset rewinds. Handles from an epoch (`ArgMatches`,
`ClapError`, a `Command` built inside) are invalid after
reset; a `Command` built before `clap_arena_begin()`
survives every reset. Caller-owned `nijlekha` out-params
stay outside the arena (`nijlekha_mukto` as usual).
Measured Step 11 (consumer in /tmp, path dep, Pirbaba
0.12.0, peak RSS of the child; 5 args incl. append +
subcommand defined, root argv `--name World --count 2 -d
-t alpha -t beta input.txt`, one `get_one` copied out and
freed per iteration): reusing one `Command` without the
arena 1,000/10,000/50,000 parses = 11,484 / 36,376 /
179,480 KB; with reset each iteration = 11,748 / 11,812 /
11,456 KB (flat; epoch footprint 3,520 bytes by
`clap_arena_used()`). Rebuilding the `Command` inside the
epoch: 11,424 / 11,600 / 11,656 KB vs 612 MB at 50,000
without. Subcommand, unknown-arg-error and `--help` loops
are likewise flat with reset (~11.5 MB at 50,000; without:
166 MB / 91 MB / 98 MB). Parse-once CLIs need none of
this and pay nothing: with the arena off, allocation is
exactly as before. Banglish/Bangla spellings:
`clap_arena_shuru/khali/shesh`,
`ক্ল্যাপ_অ্যারেনা_শুরু/খালি/শেষ`; see docs/API.md.

## Tests

```sh
PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
  sh scripts/run_tests.sh
```

Builds eight examples, the derive tool, and the in-binary case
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

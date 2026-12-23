# pirbaba-clap API reference (Step 25)

Complete public surface of `src/lib.prr` + `src/clap/*.prr`
at package 0.30.0 (Step 25) (requires
Pirbaba >= 0.13.1): **1055 names** per
`scripts/check_api_docs.sh` (unique public method/free-
function names, which enforces missing=0; 936 at Step 24,
+119 unique names in the Step 25 MISSING-21 slice
below). Historical per-step sections
keep their own counts.
Thread-safety (Step 13): concurrent use of *separate*
Command trees is supported for parse, help/version/error
rendering and completion generation; sharing handles is
not. There is no render/parse-in-flight process-global
state left: locale (Step 12), colour choice, Styles and
sequence-width mode resolve from the Command being
rendered/parsed (a parent's colour/Styles/width settings
propagate into a subcommand at parse time, as before;
rendering a subcommand directly uses the subcommand's own
settings, and an Auto-colour Command no longer picks up
another parse's Always mode, nor a Styles-less Command
another Command's Styles, nor an error another Command's
styling); long-vs-short help is threaded explicitly
through the renderers; parse-in-flight state (innermost
matches, only-positional flag, remaining tokens) lives in
a per-parse context; dynamic-completion arg index and the
static-completion canonical list are explicit parameters;
suggestion search (jaro) uses local state. Evidence:
`tests/thread_locale` (9 threads, 5400 renders, ~17%
wrong-locale before Step 12, 0 after) and
`tests/thread_render` (9 threads x 600 help renders + 600
error parses, kinds cycling Always+Styles+long-help+
sequence-width / Never+short / Auto+short: before Step 13
822-971 of 5400 help renders and 689-760 of 5400 errors
carried another thread's colour/Styles/long/width markers,
0 of 10800 after). Still **unsupported**: (1) sharing one
Command (or an Arg/Styles handle registered in two trees)
across threads — parse/render mutate the Command buffer
(bin name, usage prefix, built flag, injected globals,
display-order finalize, lookup index) and builder /
`clap_set_locale` calls race with renders of the same
Command; the type system does not prevent this
(`&Command` is Sync), so don't. (2) The arena: one
process-wide epoch by design — `clap_arena_begin/reset/end`
and any parse/render while it is on must be serialized
with every other clap call; concurrent parses need the
arena off (the default). (3) Mutating the std env overlay
(`poribesh_bosao`/`poribesh_muchho`) concurrently with
renders. The only remaining process-global state is the
env/tty cache (cached COLUMNS width and NO_COLOR/tty
colour result): both are pure functions of the immutable
base environment and tty-ness, bypassed whenever the env
overlay has an entry for the name, so concurrent first
renders store the same value; accepted staleness is
terminal resize / fd redirection after the first render.
Safe patterns: build each Command tree before spawning,
one tree per thread, arena off; or serialize all clap
calls behind a mutex; or one process per parse.
Sequential reuse of one Command (parse/render repeatedly,
locale changed between renders) is supported and tested. Handles are raw word buffers;
forging a handle is undefined behaviour. Dynamic
completion is triggered by the `COMPLETE` env var via
`complete_env`. Semver policy: docs/RELEASE_1_0_GATES.md. Signatures are copied as written in source;
semantics are one line each. Generated from source by awk
extraction and hand-checked — if this file and `src/lib.prr`
disagree, the source wins. Parity status per feature is in
[PARITY.md](PARITY.md); this file only says what exists and
what it does.

## Conventions (read first)

- **Handles, shared mutation.** `Command`, `Arg`, `ArgMatches`,
  `ClapError`, `ArgGroup`, `Man`, `Styles`, `ValueEnum`,
  `OsString`, `CompletionCandidate`, `ValueParser` are handle
  structs (one word = address of a buffer). Builder methods
  mutate the shared handle and return a copy of it, so chaining
  works, but there is no move/consume semantics: the same
  `Command` can be parsed repeatedly, and a handle obtained
  from `arg_new`/`subcommand_new`/`mut_arg`/`get_argument_at`
  mutates the registered original.
- **Types in signatures** are Banglish as written: `songkhya`
  = i64, `bul` = bool, `lekha` = string view (`&str`),
  `nijlekha` = owned string (Banglish `String`), `bodlano` =
  `mut`, `ami` = `self`, `vektor<T>` = `Vec<T>`,
  `folafol<T, E>` = `Result<T, E>`, `doshomik64` = f64,
  `akkhor` = char. English code uses the English spellings of
  the same types (`i64`, `bool`, `String`, `Vec`, `Result`).
- **Out-params instead of returns.** Owned strings come back
  through `&bodlano nijlekha` out-params with a `bul` presence
  return (no `Option<String>` payloads, CL3). English code
  uses the `_string`-suffixed variants with `&mut String`
  (32 of them; no overloads, CL12). Bangla code uses
  Bangla-script names with `নিজলেখা`.
- **Trilingual names.** Most entry points exist in English
  (`Command::new`, `get_one_string`), Banglish
  (`Command::notun`, `ekta_nao`) and, for core getters,
  Bangla script (`আদেশ_নতুন`, `একটা_নাও`). Type names stay
  clap's in all three (no type aliases, CL1). Alias rows below
  say so explicitly.
- **Registration: `.arg(&Arg)` restored in 0.7.0** (Pirbaba
  0.12 unreserved the name, CL11 fixed), alongside
  `cmd.arg_new("name").long("name")...` (create + register +
  chain) and `cmd.add_arg(&arg)` / `cmd.jukti(&arg)`.
  Same pattern for subcommands (`subcommand_new` /
  `subcommand(&sub)`) and groups (`group_new` / `add_group`).
- **Free functions are first-class.** The library is exactly
  at released Pirbaba's ~512 total impl-method cap incl. std
  (CL36; this file's 410 methods + std), so Step 5/6 surface
  ships as `clap_*` free functions taking the handle first:
  `clap_next_display_order(&mut cmd, n)`,
  `clap_arg_short_alias(&mut arg, byte)`,
  `clap_candidate_new("fast")`. They are not second-class;
  there is simply no method slot for them.
- **Return-value traps.** `Command::render_*` returns 0 (or a
  template length) — measure the out string. `Man::render`
  and `clap_generate` return bytes appended. `print_*`
  returns bytes written. `clap_candidate_*` setters return a
  `songkhya` slot value, **not** the candidate — no chaining.
  `try_get_*` returns 1 present / 0 absent / -1 unknown id /
  -2 downcast mismatch (typed forms). Dynamic-completion
  `*_env_exit` forms return -1 not-completion / 0 handled /
  2 upstream error.
- **Constants instead of enums.** Actions, error kinds,
  colour choice, shells, value hints, parser kinds, value
  sources and style slots are `CLAP_*` `songkhya` constants
  (listed at the end). u64 values travel as signed-word bit
  patterns (no u64 type, CL19).

## Command (116 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `Command::notun(name: &lekha) -> Command` | Banglish constructor: new command named `name`. |
| `Command::new(name: &lekha) -> Command` | English constructor: new command named `name` (same as `notun`). |
| `Command::version(&bodlano ami, v: &lekha) -> Command` | Builder: set version; mutates the shared handle and returns it for chaining. |
| `Command::shongskoron(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `version`. |
| `Command::about(&bodlano ami, v: &lekha) -> Command` | Builder: set about; mutates the shared handle and returns it for chaining. |
| `Command::somporke(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `about`. |
| `Command::author(&bodlano ami, v: &lekha) -> Command` | Builder: set author; mutates the shared handle and returns it for chaining. |
| `Command::lekhok(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `author`. |
| `Command::bin_name(&bodlano ami, v: &lekha) -> Command` | Builder: set bin name; mutates the shared handle and returns it for chaining. |
| `Command::add_arg(&bodlano ami, a: &Arg) -> Command` | Register an existing Arg handle on the command; returns the command handle. |
| `Command::arg(&bodlano ami, a: &Arg) -> Command` | Upstream `.arg()` spelling, restored in 0.7.0 (Pirbaba 0.12, CL11 fixed). |
| `Command::jukti(&bodlano ami, a: &Arg) -> Command` | Banglish alias of `arg`. |
| `Command::jukti_dao(&bodlano ami, a: &Arg) -> Command` | Banglish alias of `add_arg`. |
| `Command::arg_new(&bodlano ami, id: &lekha) -> Arg` | Create an Arg with this id, register it on the command, and return its handle for chaining (the ergonomic replacement for upstream `.arg(Arg::new(..))`; see add_arg caveat). |
| `Command::jukti_notun(&bodlano ami, id: &lekha) -> Arg` | Banglish alias of `arg_new`. |
| `Command::subcommand(&bodlano ami, sub: &Command) -> Command` | Register an existing Command handle as a subcommand; returns the parent handle. |
| `Command::upo_adesh(&bodlano ami, sub: &Command) -> Command` | Banglish alias of `subcommand`. |
| `Command::subcommand_new(&bodlano ami, name: &lekha) -> Command` | Create + register a subcommand and return the *subcommand* handle for chaining its own args. |
| `Command::upo_adesh_notun(&bodlano ami, name: &lekha) -> Command` | Banglish alias of `subcommand_new`. |
| `Command::disable_help_flag(&bodlano ami, v: bul) -> Command` | Builder: set disable help flag; mutates the shared handle and returns it for chaining. |
| `Command::disable_version_flag(&bodlano ami, v: bul) -> Command` | Builder: set disable version flag; mutates the shared handle and returns it for chaining. |
| `Command::arg_required_else_help(&bodlano ami, v: bul) -> Command` | Builder: set arg required else help; mutates the shared handle and returns it for chaining. |
| `Command::subcommand_required(&bodlano ami, v: bul) -> Command` | Builder: set subcommand required; mutates the shared handle and returns it for chaining. |
| `Command::get_name(&ami, out: &bodlano nijlekha) -> bul` | Copy name into `out`; true if set/present. |
| `Command::try_get_matches_from(&bodlano ami, argv: &vektor<nijlekha>) -> folafol<ArgMatches, ClapError>` | Parse `argv` (argv[0] = program name) without exiting; help/version and errors come back as bhul(ClapError) (DISPLAY_* exit 0, parse errors exit_code 2). |
| `Command::chesta_mil_nao_hote(&bodlano ami, argv: &vektor<nijlekha>) -> folafol<ArgMatches, ClapError>` | Banglish alias of `try_get_matches_from`. |
| `Command::try_get_matches(&bodlano ami) -> folafol<ArgMatches, ClapError>` | try_get_matches_from over the real process argv; never exits. |
| `Command::get_matches(&bodlano ami) -> ArgMatches` | Parse real argv; on help/version prints to stdout and exits 0, on error prints to stderr and exits 2 (upstream Error::exit behaviour). |
| `Command::mil_nao(&bodlano ami) -> ArgMatches` | Banglish alias of `get_matches`. |
| `Command::render_help(&ami, out: &bodlano nijlekha) -> songkhya` | Render short help (-h form) into `out` (cleared first). Return value is not a reliable length (0 on the normal path) — measure `out` instead. |
| `Command::sahajjo_banao(&ami, out: &bodlano nijlekha) -> songkhya` | Banglish alias of `render_help`. |
| `Command::print_help(&ami) -> songkhya` | Print short help to stdout; returns bytes written. |
| `Command::render_version(&ami, out: &bodlano nijlekha) -> songkhya` | Render `<name> <version>` + newline into `out` (cleared first); returns 0. |
| `Command::render_usage(&ami, out: &bodlano nijlekha) -> songkhya` | Render just the usage line into `out` (cleared first); returns 0. |
| `Command::long_about(&bodlano ami, v: &lekha) -> Command` | Builder: set long about; mutates the shared handle and returns it for chaining. |
| `Command::lomba_somporke(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `long_about`. |
| `Command::long_version(&bodlano ami, v: &lekha) -> Command` | Builder: set long version; mutates the shared handle and returns it for chaining. |
| `Command::lomba_shongskoron(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `long_version`. |
| `Command::before_help(&bodlano ami, v: &lekha) -> Command` | Builder: set before help; mutates the shared handle and returns it for chaining. |
| `Command::after_help(&bodlano ami, v: &lekha) -> Command` | Builder: set after help; mutates the shared handle and returns it for chaining. |
| `Command::before_long_help(&bodlano ami, v: &lekha) -> Command` | Builder: set before long help; mutates the shared handle and returns it for chaining. |
| `Command::after_long_help(&bodlano ami, v: &lekha) -> Command` | Builder: set after long help; mutates the shared handle and returns it for chaining. |
| `Command::sahajjo_age(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `before_help`. |
| `Command::sahajjo_pore(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `after_help`. |
| `Command::propagate_version(&bodlano ami, v: bul) -> Command` | Builder: set propagate version; mutates the shared handle and returns it for chaining. |
| `Command::disable_help_subcommand(&bodlano ami, v: bul) -> Command` | Builder: set disable help subcommand; mutates the shared handle and returns it for chaining. |
| `Command::infer_long_args(&bodlano ami, v: bul) -> Command` | Builder: set infer long args; mutates the shared handle and returns it for chaining. |
| `Command::infer_subcommands(&bodlano ami, v: bul) -> Command` | Builder: set infer subcommands; mutates the shared handle and returns it for chaining. |
| `Command::onuman_lomba(&bodlano ami, v: bul) -> Command` | Banglish alias of `infer_long_args`. |
| `Command::onuman_upo(&bodlano ami, v: bul) -> Command` | Banglish alias of `infer_subcommands`. |
| `Command::override_usage(&bodlano ami, v: &lekha) -> Command` | Builder: set override usage; mutates the shared handle and returns it for chaining. |
| `Command::color(&bodlano ami, choice: songkhya) -> Command` | Set colour choice: CLAP_COLOR_AUTO / ALWAYS / NEVER (NO_COLOR/tty aware in auto). |
| `Command::rong(&bodlano ami, choice: songkhya) -> Command` | Banglish alias of `color`. |
| `Command::term_width(&bodlano ami, n: songkhya) -> Command` | Set explicit help wrap width (0 = no wrap; explicit width ignores max_term_width; propagates to subcommands). |
| `Command::max_term_width(&bodlano ami, n: songkhya) -> Command` | Cap the detected/COLUMNS/default wrap width (does not cap an explicit term_width). |
| `Command::next_help_heading(&bodlano ami, v: &lekha) -> Command` | Builder: set next help heading; mutates the shared handle and returns it for chaining. |
| `Command::hide(&bodlano ami, v: bul) -> Command` | Builder: set hide; mutates the shared handle and returns it for chaining. |
| `Command::lukao(&bodlano ami, v: bul) -> Command` | Banglish alias of `hide`. |
| `Command::display_order(&bodlano ami, n: songkhya) -> Command` | Builder: set display order; mutates the shared handle and returns it for chaining. |
| `Command::alias(&bodlano ami, v: &lekha) -> Command` | Add alias entry; builder, returns handle for chaining. |
| `Command::onno_nam(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `alias`. |
| `Command::visible_alias(&bodlano ami, v: &lekha) -> Command` | Add visible alias entry; builder, returns handle for chaining. |
| `Command::dekha_onno_nam(&bodlano ami, v: &lekha) -> Command` | Banglish alias of `visible_alias`. |
| `Command::help_template(&bodlano ami, v: &lekha) -> Command` | Builder: set help template; mutates the shared handle and returns it for chaining. |
| `Command::args_conflicts_with_subcommands(&bodlano ami, v: bul) -> Command` | Builder: set args conflicts with subcommands; mutates the shared handle and returns it for chaining. |
| `Command::subcommand_value_name(&bodlano ami, v: &lekha) -> Command` | Builder: set subcommand value name; mutates the shared handle and returns it for chaining. |
| `Command::add_group(&bodlano ami, g: &ArgGroup) -> Command` | Register an existing ArgGroup handle; returns the command handle. |
| `Command::dol_dao(&bodlano ami, g: &ArgGroup) -> Command` | Banglish alias of `add_group`. |
| `Command::group_new(&bodlano ami, id: &lekha) -> ArgGroup` | Create + register an ArgGroup and return its handle for chaining. |
| `Command::dol_notun(&bodlano ami, id: &lekha) -> ArgGroup` | Banglish alias of `group_new`. |
| `Command::args(&bodlano ami, list: &vektor<Arg>) -> Command` | Bulk-register a vektor<Arg> (upstream `.args([...])` shape; PARITY notes bulk form untested). |
| `Command::get_arguments_count(&ami) -> songkhya` | Introspection: number of arguments. |
| `Command::get_argument_at(&ami, idx: songkhya) -> Arg` | Introspection: i-th registered Arg handle (shared; empty handle if out of range). |
| `Command::get_subcommands_count(&ami) -> songkhya` | Introspection: number of subcommands. |
| `Command::get_subcommand_at(&ami, idx: songkhya) -> Command` | Introspection: i-th registered subcommand handle (empty handle if out of range). |
| `Command::get_groups_count(&ami) -> songkhya` | Introspection: number of groups. |
| `Command::get_group_at(&ami, idx: songkhya) -> ArgGroup` | Introspection: i-th registered ArgGroup handle (empty handle if out of range). |
| `Command::find_subcommand(&ami, name: &lekha) -> Command` | Look up a direct subcommand by name/alias; empty handle (st 0) if none. |
| `Command::has_subcommands(&ami) -> bul` | Predicate: true iff it has subcommands. |
| `Command::get_version(&ami, out: &bodlano nijlekha) -> bul` | Copy version into `out`; true if set/present. |
| `Command::get_version_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_version`. |
| `Command::get_about(&ami, out: &bodlano nijlekha) -> bul` | Copy about into `out`; true if set/present. |
| `Command::get_about_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_about`. |
| `Command::get_long_about(&ami, out: &bodlano nijlekha) -> bul` | Copy long about into `out`; true if set/present. |
| `Command::get_long_about_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_long_about`. |
| `Command::get_author(&ami, out: &bodlano nijlekha) -> bul` | Copy author into `out`; true if set/present. |
| `Command::get_bin_name(&ami, out: &bodlano nijlekha) -> bul` | Copy the bin name (plain space chain assigned at build, else bin_name override, else command name; never usage braces) into `out`; always true. |
| `Command::get_bin_name_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_bin_name`. |
| `Command::get_name_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_name`. |
| `Command::নাম_নাও(&আমি, out: &বদলানো নিজলেখা) -> বুল` | Bangla alias of `get_name` (নিজলেখা out-param). |
| `Command::get_display_name(&ami, out: &bodlano nijlekha) -> bul` | Copy the display name (plain hyphen chain assigned at build, else command name; a root bin_name override does not reach it) into `out`; always true. |
| `Command::get_aliases_count(&ami) -> songkhya` | Introspection: number of aliases. |
| `Command::get_alias_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Introspection: copy alias at idx into `out`; true if in range. |
| `Command::is_hide_set(&ami) -> bul` | Predicate: true iff hide set is set/true. |
| `Command::render_long_help(&ami, out: &bodlano nijlekha) -> songkhya` | Render long help (--help form, long_about/long_help/next-line) into `out`. Return value not a reliable length. |
| `Command::render_help_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render_help`. |
| `Command::render_long_help_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render_long_help`. |
| `Command::render_usage_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render_usage`. |
| `Command::render_version_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render_version`. |
| `Command::সাহায্য_বানাও(&আমি, out: &বদলানো নিজলেখা) -> সংখ্যা` | Bangla alias of `render_help` (নিজলেখা out-param). |
| `Command::print_long_help(&ami) -> songkhya` | Print long help to stdout; returns bytes written. |
| `Command::mut_arg(&bodlano ami, id: &lekha) -> Arg` | Return the already-registered Arg handle for `id` so chaining mutates it in place (upstream takes a closure); the arg moves to the end of the registration list (Step 23, upstream remove+push); unknown id yields an empty Arg handle. |
| `Command::jukti_bodlao(&bodlano ami, id: &lekha) -> Arg` | Banglish alias of `mut_arg`. |
| `Command::no_binary_name(&bodlano ami, v: bul) -> Command` | Builder: set no binary name; mutates the shared handle and returns it for chaining. |
| `Command::ignore_errors(&bodlano ami, v: bul) -> Command` | Builder: set ignore errors; mutates the shared handle and returns it for chaining. |
| `Command::allow_external_subcommands(&bodlano ami, v: bul) -> Command` | Builder: set allow external subcommands; mutates the shared handle and returns it for chaining. |
| `Command::multicall(&bodlano ami, v: bul) -> Command` | Builder: set multicall; mutates the shared handle and returns it for chaining. |
| `Command::styles(&bodlano ami, s: &Styles) -> Command` | Attach a Styles handle (ANSI SGR slot codes) for help/error rendering. |
| `Command::rong_dhoron(&bodlano ami, s: &Styles) -> Command` | Banglish alias of `styles`. |
| `Command::debug_asserts(&bodlano ami, v: bul) -> Command` | Enable/disable builder-misuse debug asserts (panic-style error, exit 101, when on). Step 23: includes `short('-')` (``short option name cannot be `-` ``), arg/subcommand short aliases `'-'` (``short alias name cannot be `-` ``) and subcommand name/alias `help` colliding with the auto help subcommand; primary subcommand `short_flag('-')` and any `short('=')` do not assert upstream and do not assert here. With asserts off, `short('-')` keeps the upstream release shape (`--, --aaa` in help, `--` stays the separator). |
| `Command::get_matches_from(&bodlano ami, argv: &vektor<nijlekha>) -> ArgMatches` | Exiting form of try_get_matches_from over supplied argv. |
| `Command::mil_nao_hote(&bodlano ami, argv: &vektor<nijlekha>) -> ArgMatches` | Banglish alias of `get_matches_from`. |
| `Command::complete_env(&bodlano ami, bin: &lekha) -> bul` | Dynamic-completion entry point (method form of clap_complete_env): call first in main; true = completion handled, caller exits 0. |
| `Command::render_long_version(&ami, out: &bodlano nijlekha) -> songkhya` | Render long version (long_version if set) into `out`; returns 0. |
| `Command::render_long_version_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render_long_version`. |
| `Command::print_long_version(&ami) -> songkhya` | Print long version line to stdout; returns bytes written. |
| `Command::print_version(&ami) -> songkhya` | Print version line to stdout; returns bytes written. |
| `Command::sequence_width(&bodlano ami, v: bul) -> Command` | Opt-in sequence-aware (ZWJ/skin-tone/keycap/Bangla-syllable) help width; default false = per-char clap parity. |

| `Command::chhoto_potaka(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_akkhor(&bodlano ami, c: akkhor) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_muchho(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_nao(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_onno_nam(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_onno_nam_gulo(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::chhoto_potaka_onno_nam_gulo_muchho(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_chhoto_potaka_onno_nam(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_chhoto_potaka_onno_nam_gulo(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_chhoto_potaka_onno_nam_nao(&ami, idx: songkhya) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_chhoto_potaka_onno_nam_sonkha(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_lomba_potaka_onno_nam(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_lomba_potaka_onno_nam_gulo(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_lomba_potaka_onno_nam_nao(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::dekha_lomba_potaka_onno_nam_sonkha(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_all_long_flag_alias_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_all_long_flag_aliases_count(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_all_short_flag_alias_at(&ami, idx: songkhya) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_all_short_flag_aliases_count(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_long_flag(&ami, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_long_flag_string(&ami, out: &bodlano String) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_short_flag(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_visible_long_flag_alias_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_visible_long_flag_aliases_count(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_visible_short_flag_alias_at(&ami, idx: songkhya) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::get_visible_short_flag_aliases_count(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::lomba_potaka(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::lomba_potaka_nao(&ami, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::lomba_potaka_onno_nam(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::lomba_potaka_onno_nam_gulo(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::lomba_potaka_onno_nam_gulo_muchho(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::long_flag(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::long_flag_alias(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::long_flag_aliases(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::long_flag_aliases_clear(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag_akkhor(&bodlano ami, c: akkhor) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag_alias(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag_aliases(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag_aliases_clear(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::short_flag_clear(&bodlano ami) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::sob_chhoto_potaka_onno_nam_nao(&ami, idx: songkhya) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::sob_chhoto_potaka_onno_nam_sonkha(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::sob_lomba_potaka_onno_nam_nao(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::sob_lomba_potaka_onno_nam_sonkha(&ami) -> songkhya` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::visible_long_flag_alias(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::visible_long_flag_aliases(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::visible_short_flag_alias(&bodlano ami, v: &lekha) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::visible_short_flag_aliases(&bodlano ami, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_অক্ষর(&বদলানো আমি, c: অক্ষর) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_অন্য_নাম(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_অন্য_নামগুলো(&বদলানো আমি, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_অন্য_নামগুলো_মুছো(&বদলানো আমি) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_নাও(&আমি) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::ছোট_পতাকা_মুছো(&বদলানো আমি) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_ছোট_পতাকা_অন্য_নাম(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_ছোট_পতাকা_অন্য_নাম_নাও(&আমি, idx: সংখ্যা) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_ছোট_পতাকা_অন্য_নাম_সংখ্যা(&আমি) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_ছোট_পতাকা_অন্য_নামগুলো(&বদলানো আমি, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_লম্বা_পতাকা_অন্য_নাম(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_লম্বা_পতাকা_অন্য_নাম_নাও(&আমি, idx: সংখ্যা, out: &বদলানো নিজলেখা) -> বুল` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_লম্বা_পতাকা_অন্য_নাম_সংখ্যা(&আমি) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::দেখা_লম্বা_পতাকা_অন্য_নামগুলো(&বদলানো আমি, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::লম্বা_পতাকা(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::লম্বা_পতাকা_অন্য_নাম(&বদলানো আমি, v: &লেখা) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::লম্বা_পতাকা_অন্য_নামগুলো(&বদলানো আমি, vals: &vektor<nijlekha>) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::লম্বা_পতাকা_অন্য_নামগুলো_মুছো(&বদলানো আমি) -> Command` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::লম্বা_পতাকা_নাও(&আমি, out: &বদলানো নিজলেখা) -> বুল` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::সব_ছোট_পতাকা_অন্য_নাম_নাও(&আমি, idx: সংখ্যা) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::সব_ছোট_পতাকা_অন্য_নাম_সংখ্যা(&আমি) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::সব_লম্বা_পতাকা_অন্য_নাম_নাও(&আমি, idx: সংখ্যা, out: &বদলানো নিজলেখা) -> বুল` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |
| `Command::সব_লম্বা_পতাকা_অন্য_নাম_সংখ্যা(&আমি) -> সংখ্যা` | Step 18 remainder subcommand-flag surface (see PARITY Step 18 remainder). |

| `Command::build(&bodlano ami) -> Command` | Step 18 remainder: upstream `Command::build` — prepare the tree (recursive allow_negative build mark); returns handle. |
| `Command::banao(&bodlano ami) -> Command` | Banglish alias of `build`. |
| `Command::বানাও(&বদলানো আমি) -> Command` | Bangla alias of `build`. |

## Arg (154 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `Arg::notun(id: &lekha) -> Arg` | Banglish constructor: new Arg with this id (positional until long/short is set). |
| `Arg::new(id: &lekha) -> Arg` | English constructor: new Arg with this id (same as `notun`). |
| `Arg::notun_jukti(id: &lekha) -> Arg` | Banglish constructor alias of `notun`/`new`. |
| `Arg::long(&bodlano ami, v: &lekha) -> Arg` | Builder: set long; mutates the shared handle and returns it for chaining. Step 19: `long("")` is set-but-empty (option `--`, parse `--=v`), not positional. |
| `Arg::lomba(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `long`. |
| `Arg::short(&bodlano ami, v: &lekha) -> Arg` | Set short flag from the first char of `v` (Step 19: unicode codepoint, extra chars ignored) (e.g. "n" for -n); builder, returns handle. |
| `Arg::chhoto(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `short`. |
| `Arg::short_akkhor(&bodlano ami, c: akkhor) -> Arg` | Set short flag from a char (akkhor) value; builder, returns handle. |
| `Arg::help(&bodlano ami, v: &lekha) -> Arg` | Builder: set help; mutates the shared handle and returns it for chaining. |
| `Arg::sahajjo(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `help`. |
| `Arg::value_name(&bodlano ami, v: &lekha) -> Arg` | Builder: set value name; mutates the shared handle and returns it for chaining. |
| `Arg::maner_nam(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `value_name`. |
| `Arg::required(&bodlano ami, v: bul) -> Arg` | Builder: set required; mutates the shared handle and returns it for chaining. |
| `Arg::abosshok(&bodlano ami, v: bul) -> Arg` | Banglish alias of `required`. |
| `Arg::default_value(&bodlano ami, v: &lekha) -> Arg` | Builder: set default value; mutates the shared handle and returns it for chaining. |
| `Arg::purbo_man(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `default_value`. |
| `Arg::action(&bodlano ami, v: songkhya) -> Arg` | Set ArgAction by CLAP_ACTION_* constant (SET/SET_TRUE/SET_FALSE/COUNT/APPEND/HELP/VERSION); builder. |
| `Arg::kajer_dhoron(&bodlano ami, v: songkhya) -> Arg` | Banglish alias of `action`. |
| `Arg::action_set(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_SET (store one value, last wins). |
| `Arg::action_set_true(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_SET_TRUE (flag, present = true). |
| `Arg::action_count(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_COUNT (count occurrences, e.g. -vvv). |
| `Arg::action_append(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_APPEND (collect repeated values). |
| `Arg::index(&bodlano ami, n: songkhya) -> Arg` | Set positional index; builder. Step 19: explicit `index(0)` is distinct from auto and asserts upstream-exact. |
| `Arg::suchok(&bodlano ami, n: songkhya) -> Arg` | Banglish alias of `index`. |
| `Arg::positional(&bodlano ami, n: songkhya) -> Arg` | Alias of `index` (mark positional slot n). |
| `Arg::possible_value(&bodlano ami, v: &lekha) -> Arg` | Add one allowed value (Pirbaba spelling of upstream value_parser(PossibleValuesParser::new([..]))); repeat per value. |
| `Arg::sombhobbo_man(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `possible_value`. |
| `Arg::takes_value(&bodlano ami, v: bul) -> Arg` | Force whether the arg consumes a value (default: inferred from action). |
| `Arg::hide(&bodlano ami, v: bul) -> Arg` | Builder: set hide; mutates the shared handle and returns it for chaining. |
| `Arg::lukao(&bodlano ami, v: bul) -> Arg` | Banglish alias of `hide`. |
| `Arg::get_id(&ami, out: &bodlano nijlekha) -> bul` | Copy id into `out`; true if set/present. |
| `Arg::conflicts_with(&bodlano ami, id: &lekha) -> Arg` | Add conflicts with entry; builder, returns handle for chaining. |
| `Arg::birodh(&bodlano ami, id: &lekha) -> Arg` | Banglish alias of `conflicts_with`. |
| `Arg::conflicts_with_all(&bodlano ami, ids: &vektor<nijlekha>) -> Arg` | Add conflicts with all entry; builder, returns handle for chaining. |
| `Arg::requires(&bodlano ami, id: &lekha) -> Arg` | Add requires entry; builder, returns handle for chaining. |
| `Arg::dorkar(&bodlano ami, id: &lekha) -> Arg` | Banglish alias of `requires`. |
| `Arg::requires_all(&bodlano ami, ids: &vektor<nijlekha>) -> Arg` | Add requires all entry; builder, returns handle for chaining. |
| `Arg::required_unless_present(&bodlano ami, id: &lekha) -> Arg` | Builder: set required unless present; mutates the shared handle and returns it for chaining. |
| `Arg::required_unless_present_any(&bodlano ami, ids: &vektor<nijlekha>) -> Arg` | Builder: set required unless present any; mutates the shared handle and returns it for chaining. |
| `Arg::required_unless_present_all(&bodlano ami, ids: &vektor<nijlekha>) -> Arg` | Builder: set required unless present all; mutates the shared handle and returns it for chaining. |
| `Arg::exclusive(&bodlano ami, v: bul) -> Arg` | Builder: set exclusive; mutates the shared handle and returns it for chaining. |
| `Arg::ekmatro(&bodlano ami, v: bul) -> Arg` | Banglish alias of `exclusive`. |
| `Arg::num_args(&bodlano ami, n: songkhya) -> Arg` | Require exactly n values per occurrence; builder. |
| `Arg::maner_sonkha(&bodlano ami, n: songkhya) -> Arg` | Banglish alias of `num_args`. |
| `Arg::num_args_range(&bodlano ami, lo: songkhya, hi: songkhya) -> Arg` | Require lo..=hi values per occurrence (no range-literal type; spelled as two ints). |
| `Arg::num_args_min(&bodlano ami, lo: songkhya) -> Arg` | Require at least lo values per occurrence. |
| `Arg::num_args_max(&bodlano ami, hi: songkhya) -> Arg` | Require at most hi values per occurrence. |
| `Arg::num_args_any(&bodlano ami) -> Arg` | Allow any number of values (0..) per occurrence. |
| `Arg::value_delimiter(&bodlano ami, c: &lekha) -> Arg` | Split each value on the first char of `c` (e.g. ","); builder. Step 19: unicode delimiter splits on the full UTF-8 sequence. |
| `Arg::man_bhag(&bodlano ami, c: &lekha) -> Arg` | Banglish alias of `value_delimiter`. |
| `Arg::value_delimiter_akkhor(&bodlano ami, c: akkhor) -> Arg` | Step 19: set value delimiter from a char (akkhor) value; builder. |
| `Arg::man_bhag_akkhor(&bodlano ami, c: akkhor) -> Arg` | Banglish alias of `value_delimiter_akkhor`. |
| `Arg::মান_ভাগ_অক্ষর(&বদলানো আমি, c: অক্ষর) -> Arg` | Bangla alias of `value_delimiter_akkhor`. |
| `Arg::allow_hyphen_values(&bodlano ami, v: bul) -> Arg` | Builder: set allow hyphen values; mutates the shared handle and returns it for chaining. |
| `Arg::hyphen_man(&bodlano ami, v: bul) -> Arg` | Banglish alias of `allow_hyphen_values`. |
| `Arg::allow_negative_numbers(&bodlano ami, v: bul) -> Arg` | Builder: set allow negative numbers; mutates the shared handle and returns it for chaining. |
| `Arg::rinattok_sonkha_onumoti(&bodlano ami, v: bul) -> Arg` | Banglish alias of `allow_negative_numbers`. |
| `Arg::ঋণাত্মক_সংখ্যা_অনুমতি(&বদলানো আমি, v: বুল) -> Arg` | Bangla alias of `allow_negative_numbers`. |
| `Arg::is_allow_negative_numbers_set(&ami) -> bul` | True if allow_negative_numbers is set on this arg (Step 17). |
| `Arg::rinattok_sonkha_onumoti_ache(&ami) -> bul` | Banglish alias of `is_allow_negative_numbers_set`. |
| `Arg::ঋণাত্মক_সংখ্যা_অনুমতি_আছে(&আমি) -> বুল` | Bangla alias of `is_allow_negative_numbers_set`. |
| `Command::allow_negative_numbers(&bodlano ami, v: bul) -> Command` | Upstream `Command::allow_negative_numbers` (deprecated upstream, still functional): at parse/help entry every takes-value arg of this command gains arg-level allow_negative_numbers; subcommands do not inherit (Step 17). |
| `Command::rinattok_sonkha_onumoti(&bodlano ami, v: bul) -> Command` | Banglish alias of `Command::allow_negative_numbers`. |
| `Command::ঋণাত্মক_সংখ্যা_অনুমতি(&বদলানো আমি, v: বুল) -> Command` | Bangla alias of `Command::allow_negative_numbers`. |
| `Command::is_allow_negative_numbers_set(&ami) -> bul` | True if command-level allow_negative_numbers is enabled (Step 17). |
| `Command::rinattok_sonkha_onumoti_ache(&ami) -> bul` | Banglish alias of `Command::is_allow_negative_numbers_set`. |
| `Command::ঋণাত্মক_সংখ্যা_অনুমতি_আছে(&আমি) -> বুল` | Bangla alias of `Command::is_allow_negative_numbers_set`. |
| `Arg::value_terminator(&bodlano ami, v: &lekha) -> Arg` | Upstream `Arg::value_terminator` as a real method (Step 17): token that ends this arg's values and is consumed, not stored. |
| `Arg::man_shesh_chinho(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `value_terminator`. |
| `Arg::মান_শেষ_চিহ্ন(&বদলানো আমি, v: &লেখা) -> Arg` | Bangla alias of `value_terminator`. |
| `Arg::value_terminator_clear(&bodlano ami) -> Arg` | Upstream `value_terminator(None)` spelling (Step 17): clear the terminator back to unset. |
| `Arg::man_shesh_chinho_muchho(&bodlano ami) -> Arg` | Banglish alias of `value_terminator_clear`. |
| `Arg::মান_শেষ_চিহ্ন_মুছো(&বদলানো আমি) -> Arg` | Bangla alias of `value_terminator_clear`. |
| `Arg::get_value_terminator(&ami, out: &bodlano nijlekha) -> bul` | Copy the value terminator into `out`; false if unset (Step 17). |
| `Arg::man_shesh_chinho_nao(&ami, out: &bodlano nijlekha) -> bul` | Banglish alias of `get_value_terminator`. |
| `Arg::মান_শেষ_চিহ্ন_নাও(&আমি, out: &বদলানো নিজলেখা) -> বুল` | Bangla alias of `get_value_terminator`. |
| `Arg::require_equals(&bodlano ami, v: bul) -> Arg` | Builder: set require equals; mutates the shared handle and returns it for chaining. |
| `Arg::soman_chai(&bodlano ami, v: bul) -> Arg` | Banglish alias of `require_equals`. |
| `Arg::default_missing_value(&bodlano ami, v: &lekha) -> Arg` | Builder: set default missing value; mutates the shared handle and returns it for chaining. |
| `Arg::na_thakle_man(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `default_missing_value`. |
| `Arg::default_value_add(&bodlano ami, v: &lekha) -> Arg` | Append one value to the default-values list; builder. |
| `Arg::default_values(&bodlano ami, vals: &vektor<nijlekha>) -> Arg` | Set the default-values list from a vektor<nijlekha>; builder. |
| `Arg::action_set_false(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_SET_FALSE (flag, absent = true, present = false). |
| `Arg::action_help(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_HELP (display help when present). |
| `Arg::action_sahajjo(&bodlano ami) -> Arg` | Banglish alias of `action_help`. |
| `Arg::সাহায্য_দেখাও(&বদলানো আমি) -> Arg` | Bangla alias of `action_help`. |
| `Arg::action_help_short(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_HELP_SHORT (always display short help, whatever spelling invoked it; Step 17). |
| `Arg::action_sahajjo_chhoto(&bodlano ami) -> Arg` | Banglish alias of `action_help_short`. |
| `Arg::ছোট_সাহায্য_দেখাও(&বদলানো আমি) -> Arg` | Bangla alias of `action_help_short`. |
| `Arg::action_help_long(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_HELP_LONG (always display long help, whatever spelling invoked it; Step 17). |
| `Arg::action_sahajjo_lomba(&bodlano ami) -> Arg` | Banglish alias of `action_help_long`. |
| `Arg::লম্বা_সাহায্য_দেখাও(&বদলানো আমি) -> Arg` | Bangla alias of `action_help_long`. |
| `Arg::action_version(&bodlano ami) -> Arg` | Preset: action = CLAP_ACTION_VERSION (display version when present). |
| `Arg::action_shongskoron(&bodlano ami) -> Arg` | Banglish alias of `action_version`. |
| `Arg::সংস্করণ_দেখাও(&বদলানো আমি) -> Arg` | Bangla alias of `action_version`. |
| `Arg::value_parser_i64(&bodlano ami) -> Arg` | Typed parser: values must parse as i64 or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_u64(&bodlano ami) -> Arg` | Typed parser: values must parse as u64 or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_ranged_i64(&bodlano ami, lo: songkhya, hi: songkhya) -> Arg` | Typed parser: values must parse as ranged i64 or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_ranged_u64(&bodlano ami, lo: songkhya, hi: songkhya) -> Arg` | Typed parser: values must parse as ranged u64 or parsing fails with InvalidValue/ValueValidation; builder. `lo`/`hi` are signed-word bit patterns, so the full range is `value_parser_ranged_u64(0, 0 - 1)` and a lower bound of `9223372036854775808` is `0 - 9223372036854775807 - 1` (Step 23 verified: accepts `18446744073709551615`, rejects `18446744073709551616`). |
| `Arg::value_parser_f64(&bodlano ami) -> Arg` | Typed parser: values must parse as f64 or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_bool(&bodlano ami) -> Arg` | Typed parser: values must parse as bool or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_boolish(&bodlano ami) -> Arg` | Typed parser: values must parse as boolish or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::value_parser_non_empty_string(&bodlano ami) -> Arg` | English `String` out-param variant of `value_parser_non_empty`. |
| `Arg::value_parser_custom(&bodlano ami, f: fn(songkhya, songkhya) -> songkhya) -> Arg` | Custom validator fn(ptr,len)->songkhya, nonzero = valid (CL13; not upstream fn(&str)->Result). |
| `Arg::value_parser_custom_msg(&bodlano ami, f: fn(songkhya, songkhya) -> songkhya, msg: &lekha) -> Arg` | Custom validator with a custom error message. |
| `Arg::man_jachai(&bodlano ami, f: fn(songkhya, songkhya) -> songkhya) -> Arg` | Banglish alias of `value_parser_custom`. |
| `Arg::value_hint(&bodlano ami, hint: songkhya) -> Arg` | Builder: set value hint; mutates the shared handle and returns it for chaining. |
| `Arg::maner_ingit(&bodlano ami, hint: songkhya) -> Arg` | Banglish alias of `value_hint`. |
| `Arg::alias(&bodlano ami, v: &lekha) -> Arg` | Add alias entry; builder, returns handle for chaining. |
| `Arg::onno_nam(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `alias`. |
| `Arg::visible_alias(&bodlano ami, v: &lekha) -> Arg` | Add visible alias entry; builder, returns handle for chaining. |
| `Arg::dekha_onno_nam(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `visible_alias`. |
| `Arg::global(&bodlano ami, v: bul) -> Arg` | Builder: set global; mutates the shared handle and returns it for chaining. |
| `Arg::sorbotro(&bodlano ami, v: bul) -> Arg` | Banglish alias of `global`. |
| `Arg::env(&bodlano ami, v: &lekha) -> Arg` | Builder: set env; mutates the shared handle and returns it for chaining. |
| `Arg::poribesh(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `env`. |
| `Arg::hide_env(&bodlano ami, v: bul) -> Arg` | Builder: set hide env; mutates the shared handle and returns it for chaining. |
| `Arg::hide_env_values(&bodlano ami, v: bul) -> Arg` | Builder: set hide env values; mutates the shared handle and returns it for chaining. |
| `Arg::hide_default_value(&bodlano ami, v: bul) -> Arg` | Builder: set hide default value; mutates the shared handle and returns it for chaining. |
| `Arg::hide_possible_values(&bodlano ami, v: bul) -> Arg` | Builder: set hide possible values; mutates the shared handle and returns it for chaining. |
| `Arg::long_help(&bodlano ami, v: &lekha) -> Arg` | Builder: set long help; mutates the shared handle and returns it for chaining. |
| `Arg::lomba_sahajjo(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `long_help`. |
| `Arg::help_heading(&bodlano ami, v: &lekha) -> Arg` | Builder: set help heading; mutates the shared handle and returns it for chaining. |
| `Arg::sahajjo_shironam(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `help_heading`. |
| `Arg::display_order(&bodlano ami, n: songkhya) -> Arg` | Builder: set display order; mutates the shared handle and returns it for chaining. |
| `Arg::dekhanor_krom(&bodlano ami, n: songkhya) -> Arg` | Banglish alias of `display_order`. |
| `Arg::next_line_help(&bodlano ami, v: bul) -> Arg` | Builder: set next line help; mutates the shared handle and returns it for chaining. |
| `Arg::overrides_with(&bodlano ami, id: &lekha) -> Arg` | Declare that this arg overrides (replaces) the named arg when both are present; builder. |
| `Arg::args_override_self(&bodlano ami, v: bul) -> Arg` | Allow later occurrences of this arg to override earlier ones; builder. |
| `Arg::get_long(&ami, out: &bodlano nijlekha) -> bul` | Copy long into `out`; true if set/present. |
| `Arg::get_long_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_long`. |
| `Arg::get_short(&ami) -> songkhya` | Introspection: short-flag char codepoint, 0 if none. |
| `Arg::get_value_delimiter(&ami) -> songkhya` | Step 19 introspection: value-delimiter char codepoint, 0 if none. |
| `Arg::man_bhag_nao(&ami) -> songkhya` | Banglish alias of `get_value_delimiter`. |
| `Arg::মান_ভাগ_নাও(&আমি) -> সংখ্যা` | Bangla alias of `get_value_delimiter`. |
| `Arg::get_index(&ami) -> songkhya` | Step 19 introspection: explicit positional index (0 stays 0), -1 if unset/auto. |
| `Arg::suchok_nao(&ami) -> songkhya` | Banglish alias of `get_index`. |
| `Arg::সূচক_নাও(&আমি) -> সংখ্যা` | Bangla alias of `get_index`. |
| `Arg::get_help(&ami, out: &bodlano nijlekha) -> bul` | Copy help into `out`; true if set/present. |
| `Arg::get_help_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_help`. |
| `Arg::get_long_help(&ami, out: &bodlano nijlekha) -> bul` | Copy long help into `out`; true if set/present. |
| `Arg::is_required(&ami) -> bul` | Predicate: true iff required is set/true. |
| `Arg::is_positional(&ami) -> bul` | Predicate: true iff positional is set/true. |
| `Arg::is_global(&ami) -> bul` | Predicate: true iff global is set/true. |
| `Arg::is_hide_set(&ami) -> bul` | Predicate: true iff hide set is set/true. |
| `Arg::get_action(&ami) -> songkhya` | Introspection: current CLAP_ACTION_* value. |
| `Arg::get_value_name(&ami, out: &bodlano nijlekha) -> bul` | Copy value name into `out`; true if set/present. |
| `Arg::get_value_name_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_value_name`. |
| `Arg::get_possible_values_count(&ami) -> songkhya` | Introspection: number of possible values. |
| `Arg::get_possible_value_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Introspection: copy possible value at idx into `out`; true if in range. |
| `Arg::get_possible_value_at_string(&ami, idx: songkhya, out: &bodlano String) -> bul` | English `String` out-param variant of `get_possible_value_at`. |
| `Arg::get_aliases_count(&ami) -> songkhya` | Introspection: number of aliases. |
| `Arg::get_alias_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Introspection: copy alias at idx into `out`; true if in range. |
| `Arg::get_alias_at_string(&ami, idx: songkhya, out: &bodlano String) -> bul` | English `String` out-param variant of `get_alias_at`. |
| `Arg::get_env(&ami, out: &bodlano nijlekha) -> bul` | Copy env into `out`; true if set/present. |
| `Arg::get_env_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_env`. |
| `Arg::get_default_value(&ami, out: &bodlano nijlekha) -> bul` | Copy default value into `out`; true if set/present. |
| `Arg::get_num_args_min(&ami) -> songkhya` | Introspection: minimum values per occurrence (-1 = unset internally; check before trusting). |
| `Arg::get_num_args_max(&ami) -> songkhya` | Introspection: maximum values per occurrence (-1 unset / -2 unbounded internally). |
| `Arg::get_value_hint(&ami) -> songkhya` | Introspection: current CLAP_HINT_* value hint. |
| `Arg::get_display_order(&ami) -> songkhya` | Introspection: effective display order (explicit, auto-assigned, or 999 when auto-assignment disabled). |
| `Arg::get_help_heading(&ami, out: &bodlano nijlekha) -> bul` | Copy help heading into `out`; true if set/present. |
| `Arg::get_id_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_id`. |
| `Arg::আইডি_নাও(&আমি, out: &বদলানো নিজলেখা) -> বুল` | Bangla alias of `get_id` (নিজলেখা out-param). |
| `Arg::last(&bodlano ami, v: bul) -> Arg` | Positional only accepted after `--` (usage `[-- <NAME>]`); builder. |
| `Arg::shesh(&bodlano ami, v: bul) -> Arg` | Banglish alias of `last`. |
| `Arg::trailing_var_arg(&bodlano ami, v: bul) -> Arg` | Capture all remaining argv verbatim as values (implies allow_hyphen_values + num_args 1..); builder. |
| `Arg::default_value_if(&bodlano ami, cond: &lekha, value: &lekha) -> Arg` | Conditional default: cond is packed "id=value" (or bare "id" = present), value is the default applied when it matches (CL14 packing; upstream takes 3 args). |
| `Arg::default_value_ifs(&bodlano ami, cond: &lekha, value: &lekha) -> Arg` | Add another conditional-default rule (same packed form; first matching rule wins). |
| `Arg::is_last(&ami) -> bul` | Predicate: true iff last is set/true. |
| `Arg::is_trailing_var_arg(&ami) -> bul` | Predicate: true iff trailing var arg is set/true. |
| `Arg::possible_value_help(&bodlano ami, v: &lekha, help: &lekha) -> Arg` | Add possible value help entry; builder, returns handle for chaining. |
| `Arg::sombhobbo_man_sahajjo(&bodlano ami, v: &lekha, help: &lekha) -> Arg` | Banglish alias of `possible_value_help`. |
| `Arg::possible_value_hide(&bodlano ami, v: &lekha) -> Arg` | Add possible value hide entry; builder, returns handle for chaining. |
| `Arg::sombhobbo_man_lukao(&bodlano ami, v: &lekha) -> Arg` | Banglish alias of `possible_value_hide`. |
| `Arg::possible_value_alias(&bodlano ami, v: &lekha, alias: &lekha) -> Arg` | Add possible value alias entry; builder, returns handle for chaining. |
| `Arg::possible_value_visible_alias(&bodlano ami, v: &lekha, alias: &lekha) -> Arg` | Add possible value visible alias entry; builder, returns handle for chaining. |
| `Arg::ignore_case(&bodlano ami, v: bul) -> Arg` | Builder: set ignore case; mutates the shared handle and returns it for chaining. |
| `Arg::boro_chhoto_ek(&bodlano ami, v: bul) -> Arg` | Banglish alias of `ignore_case`. |
| `Arg::value_enum(&bodlano ami, e: &ValueEnum) -> Arg` | Attach a ValueEnum: copies its variants/help/hide/aliases/ignore_case into this arg as possible values. |
| `Arg::maner_prokar(&bodlano ami, e: &ValueEnum) -> Arg` | Banglish alias of `value_enum`. |
| `Arg::value_parser_os_string(&bodlano ami) -> Arg` | English `String` out-param variant of `value_parser_os`. |
| `Arg::value_parser_path_buf(&bodlano ami) -> Arg` | Typed parser: values must parse as path buf or parsing fails with InvalidValue/ValueValidation; builder. |
| `Arg::os_man(&bodlano ami) -> Arg` | Banglish alias of `value_parser_os_string`. |
| `Arg::is_ignore_case(&ami) -> bul` | Predicate: true iff ignore case is set/true. |
| `Arg::is_os_string(&ami) -> bul` | English `String` out-param variant of `is_os`. |
| `Arg::সম্ভাব্য_মান_সাহায্য(&বদলানো আমি, v: &লেখা, help: &লেখা) -> Arg` | Bangla alias of `possible_value_help`. |
| `Arg::সম্ভাব্য_মান_লুকাও(&বদলানো আমি, v: &লেখা) -> Arg` | Bangla alias of `possible_value_hide`. |
| `Arg::মানের_প্রকার(&বদলানো আমি, e: &ValueEnum) -> Arg` | Bangla alias of `value_enum`. |
| `Arg::ওএস_মান(&বদলানো আমি) -> Arg` | Bangla alias of `value_parser_os_string`. |
| `Arg::default_value_os(&bodlano ami, v: &OsString) -> Arg` | Builder: set default value os; mutates the shared handle and returns it for chaining. |
| `Arg::default_values_os(&bodlano ami, vals: &vektor<songkhya>) -> Arg` | Set raw-byte default values; note vals is vektor<songkhya> of OsString handles-as-words, not vektor<OsString>. |
| `Arg::value_parser(&bodlano ami, vp: &ValueParser) -> Arg` | Attach a ValueParser handle (built directly or via value_parser! macro); builder. |

## ArgMatches (57 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `ArgMatches::get_one(&ami, id: &lekha, out: &bodlano nijlekha) -> bul` | Copy the (last) value for id into `out`; true if present (incl. default/env), false if absent. No unknown-id error — see try_get_one. |
| `ArgMatches::ekta_nao(&ami, id: &lekha, out: &bodlano nijlekha) -> bul` | Banglish alias of `get_one`. |
| `ArgMatches::get_one_or(&ami, id: &lekha, fallback: &lekha, out: &bodlano nijlekha) -> bul` | Like get_one, but copies `fallback` into `out` when absent; return still reports presence. |
| `ArgMatches::contains_id(&ami, id: &lekha) -> bul` | True iff id has any stored value (default/env count as present). |
| `ArgMatches::ache_ki(&ami, id: &lekha) -> bul` | Banglish alias of `contains_id`. |
| `ArgMatches::get_flag(&ami, id: &lekha) -> bul` | True iff id is present with value "true" (SetTrue/SetFalse flags). |
| `ArgMatches::potaka_nao(&ami, id: &lekha) -> bul` | Banglish alias of `get_flag`. |
| `ArgMatches::get_count(&ami, id: &lekha) -> songkhya` | Stored `u8` count of an `ArgAction::Count` arg (Step 23): first stored value, CLI occurrences saturate at 255, default/env/`default_missing_value(s)` values validate `0..=255`; absent known Count arg reads 0. Upstream panics on a non-Count arg, group id or unknown id — Pirbaba returns `-1` instead (documented divergence). Not a digit sum: `default_values(["5","7"])` reads 5. |
| `ArgMatches::gona_nao(&ami, id: &lekha) -> songkhya` | Banglish alias of `get_count`. |
| `ArgMatches::get_many_count(&ami, id: &lekha) -> songkhya` | Number of stored values for id (not `get_count`: a Count arg stores one accumulated value). |
| `ArgMatches::get_many_at(&ami, id: &lekha, idx: songkhya, out: &bodlano nijlekha) -> bul` | Copy the idx-th value for id into `out`; true if it exists. |
| `ArgMatches::get_many(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Append all values for id to `out` vektor (caller inits/clears); returns count appended. |
| `ArgMatches::onek_nao(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Banglish alias of `get_many`. |
| `ArgMatches::get_one_i64(&ami, id: &lekha, fallback: songkhya) -> songkhya` | Typed getter: parse stored value as i64 (u64 = signed-word bit pattern, CL19), `fallback` if absent/unparseable. |
| `ArgMatches::value_source(&ami, id: &lekha) -> songkhya` | CLAP_SOURCE_* for id: NONE / COMMAND_LINE / DEFAULT / ENV. |
| `ArgMatches::maner_utso(&ami, id: &lekha) -> songkhya` | Banglish alias of `value_source`. |
| `ArgMatches::subcommand_name(&ami, out: &bodlano nijlekha) -> bul` | Copy the matched subcommand canonical name into `out`; true if a subcommand matched. |
| `ArgMatches::upo_adesher_nam(&ami, out: &bodlano nijlekha) -> bul` | Banglish alias of `subcommand_name`. |
| `ArgMatches::has_subcommand(&ami) -> bul` | Predicate: true iff it has subcommand. |
| `ArgMatches::subcommand_matches(&ami) -> ArgMatches` | The matched subcommand ArgMatches handle (empty handle if none — check has_subcommand first). |
| `ArgMatches::upo_adesher_mil(&ami) -> ArgMatches` | Banglish alias of `subcommand_matches`. |
| `ArgMatches::get_one_string(&ami, id: &lekha, out: &bodlano String) -> bul` | English `String` out-param variant of `get_one`. |
| `ArgMatches::একটা_নাও(&আমি, id: &লেখা, out: &বদলানো নিজলেখা) -> বুল` | Bangla alias of `get_one` (নিজলেখা out-param). |
| `ArgMatches::get_one_or_string(&ami, id: &lekha, fallback: &lekha, out: &bodlano String) -> bul` | English `String` out-param variant of `get_one_or`. |
| `ArgMatches::get_many_at_string(&ami, id: &lekha, idx: songkhya, out: &bodlano String) -> bul` | English `String` out-param variant of `get_many_at`. |
| `ArgMatches::get_many_string(&ami, id: &lekha, out: &bodlano Vec<String>) -> songkhya` | English `String` out-param variant of `get_many`. |
| `ArgMatches::অনেক_নাও(&আমি, id: &লেখা, out: &বদলানো ভেক্টর<নিজলেখা>) -> সংখ্যা` | Bangla alias of `get_many` (ভেক্টর<নিজলেখা> out-param). |
| `ArgMatches::subcommand_name_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `subcommand_name`. |
| `ArgMatches::get_one_u64(&ami, id: &lekha, fallback: songkhya) -> songkhya` | Typed getter: parse stored value as u64 (u64 = signed-word bit pattern, CL19), `fallback` if absent/unparseable. |
| `ArgMatches::get_one_f64(&ami, id: &lekha, fallback: doshomik64) -> doshomik64` | Typed getter: parse stored value as f64 (u64 = signed-word bit pattern, CL19), `fallback` if absent/unparseable. |
| `ArgMatches::get_one_bool(&ami, id: &lekha, fallback: bul) -> bul` | Typed getter: parse stored value as bool (u64 = signed-word bit pattern, CL19), `fallback` if absent/unparseable. |
| `ArgMatches::ids_count(&ami) -> songkhya` | Number of distinct ids present (upstream ids() iterator, count+at form). |
| `ArgMatches::ids_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Copy the idx-th present id into `out`; true if in range. |
| `ArgMatches::ids_at_string(&ami, idx: songkhya, out: &bodlano String) -> bul` | English `String` out-param variant of `ids_at`. |
| `ArgMatches::index_of(&ami, id: &lekha) -> songkhya` | Sequence index of id first indexed value in argv order; -1 if absent or present with no indexed values (group id, external `""`, valueless occurrence) — upstream `index_of` None. |
| `clap_indices_of_count(m: &ArgMatches, id: &lekha) -> songkhya` | Number of upstream `indices_of(id)` entries; 0 if absent/no indexed values. Free function (CL36 method cap). |
| `clap_indices_of_at(m: &ArgMatches, id: &lekha, idx: songkhya) -> songkhya` | idx-th upstream `indices_of(id)` entry, -1 if out of range. Free function (CL36 method cap). |
| `ArgMatches::suchok(&ami, id: &lekha) -> songkhya` | Banglish alias of `index_of`. |
| `ArgMatches::get_occurrences_count(&ami, id: &lekha) -> songkhya` | Number of occurrences (flag repetitions) recorded for id. |
| `ArgMatches::get_occurrence_count(&ami, id: &lekha, occ_idx: songkhya) -> songkhya` | Number of values in occurrence occ_idx of id. |
| `ArgMatches::get_occurrence_at(&ami, id: &lekha, occ_idx: songkhya, val_idx: songkhya, out: &bodlano nijlekha) -> bul` | Copy value val_idx of occurrence occ_idx of id into `out`; true if it exists. |
| `ArgMatches::remove_one(&bodlano ami, id: &lekha, out: &bodlano nijlekha) -> bul` | Copy last value for id to `out` and remove all its entries; true if something was present (upstream remove_one -> Option). |
| `ArgMatches::remove_one_string(&bodlano ami, id: &lekha, out: &bodlano String) -> bul` | English `String` out-param variant of `remove_one`. |
| `ArgMatches::remove_many(&bodlano ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Copy all values for id to `out` and remove its entries; returns count removed. |
| `ArgMatches::try_get_one(&ami, id: &lekha, out: &bodlano nijlekha) -> songkhya` | Tri-state get_one: 1 present (copied), 0 absent, -1 unknown id (upstream Result<Option<T>>; CL3). |
| `ArgMatches::try_get_one_string(&ami, id: &lekha, out: &bodlano String) -> songkhya` | English `String` out-param variant of `try_get_one`. |
| `ArgMatches::try_get_many(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Count copied to `out`, or -1 for unknown id. |
| `ArgMatches::get_occurrences(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Flattened all-values form: same as get_many (per-occurrence detail via get_occurrence_*). |
| `ArgMatches::get_one_os(&ami, id: &lekha, out: &bodlano OsString) -> bul` | Copy one os into `out`; true if set/present. |
| `ArgMatches::ekta_os_nao(&ami, id: &lekha, out: &bodlano OsString) -> bul` | Banglish alias of `get_one_os`. |
| `ArgMatches::get_many_os_at(&ami, id: &lekha, idx: songkhya, out: &bodlano OsString) -> bul` | Introspection: copy many os at idx into `out`; true if in range. |
| `ArgMatches::get_value_enum(&ami, id: &lekha, out: &bodlano nijlekha) -> bul` | Copy value enum into `out`; true if set/present. |
| `ArgMatches::get_value_enum_index(&ami, id: &lekha) -> songkhya` | Index of the stored value within the arg possible-values/variants, -1 if absent/unknown. |
| `ArgMatches::একটা_ওএস_নাও(&আমি, id: &লেখা, out: &বদলানো OsString) -> বুল` | Bangla alias of `get_one_os`. |
| `ArgMatches::try_get_one_i64(&ami, id: &lekha, out: &bodlano songkhya) -> songkhya` | Typed tri-state getter (i64): 1 present (written to out), 0 absent, -1 unknown id, -2 downcast mismatch. |
| `ArgMatches::try_get_one_u64(&ami, id: &lekha, out: &bodlano songkhya) -> songkhya` | Typed tri-state getter (u64): 1 present (written to out), 0 absent, -1 unknown id, -2 downcast mismatch. |
| `ArgMatches::try_get_one_f64(&ami, id: &lekha, out: &bodlano doshomik64) -> songkhya` | Typed tri-state getter (f64): 1 present (written to out), 0 absent, -1 unknown id, -2 downcast mismatch. |
| `ArgMatches::try_get_one_bool(&ami, id: &lekha, out: &bodlano bul) -> songkhya` | Typed tri-state getter (bool): 1 present (written to out), 0 absent, -1 unknown id, -2 downcast mismatch. |
| `ArgMatches::try_get_one_os(&ami, id: &lekha, out: &bodlano OsString) -> songkhya` | Typed tri-state getter (os): 1 present (written to out), 0 absent, -1 unknown id, -2 downcast mismatch. |

## ClapError (12 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `ClapError::kind(&ami) -> songkhya` | CLAP_ERR_* kind constant for this error/help/version display. |
| `ClapError::dhoron(&ami) -> songkhya` | Banglish alias of `kind`. |
| `ClapError::exit_code(&ami) -> songkhya` | Process exit code for this error (0 help/version, 2 parse errors, 101 debug asserts). |
| `ClapError::beronor_code(&ami) -> songkhya` | Banglish alias of `exit_code`. |
| `ClapError::message(&ami, out: &bodlano nijlekha) -> bul` | Copy the fully rendered message into `out`; always true. |
| `ClapError::barta(&ami, out: &bodlano nijlekha) -> bul` | Banglish alias of `message`. |
| `ClapError::print(&ami) -> songkhya` | Print message to stdout or stderr per use_stderr; returns bytes written. |
| `ClapError::chhapao(&ami) -> songkhya` | Banglish alias of `print`. |
| `ClapError::exit(&ami) -> songkhya` | Print message and exit the process with exit_code (never returns). |
| `ClapError::message_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `message`. |
| `ClapError::বার্তা(&আমি, out: &বদলানো নিজলেখা) -> বুল` | Bangla alias of `message` (নিজলেখা out-param). |
| `ClapError::use_stderr(&ami) -> bul` | True if the message belongs on stderr (errors), false for stdout (help/version). |

## ArgGroup (16 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `ArgGroup::notun(id: &lekha) -> ArgGroup` | Banglish constructor: new ArgGroup with this id. |
| `ArgGroup::new(id: &lekha) -> ArgGroup` | English constructor: new ArgGroup with this id (same as `notun`). |
| `ArgGroup::add_arg(&bodlano ami, id: &lekha) -> ArgGroup` | Add one member arg id to the group; builder (note: takes an id string, unlike Command::add_arg which takes an Arg handle). |
| `ArgGroup::jukti_dao(&bodlano ami, id: &lekha) -> ArgGroup` | Banglish alias of `add_arg`. |
| `ArgGroup::args(&bodlano ami, ids: &vektor<nijlekha>) -> ArgGroup` | Add member arg ids from a vektor<nijlekha>; builder. |
| `ArgGroup::required(&bodlano ami, v: bul) -> ArgGroup` | Builder: set required; mutates the shared handle and returns it for chaining. |
| `ArgGroup::abosshok(&bodlano ami, v: bul) -> ArgGroup` | Banglish alias of `required`. |
| `ArgGroup::multiple(&bodlano ami, v: bul) -> ArgGroup` | Builder: set multiple; mutates the shared handle and returns it for chaining. |
| `ArgGroup::onek(&bodlano ami, v: bul) -> ArgGroup` | Banglish alias of `multiple`. |
| `ArgGroup::conflicts_with(&bodlano ami, id: &lekha) -> ArgGroup` | Add conflicts with entry; builder, returns handle for chaining. |
| `ArgGroup::requires(&bodlano ami, id: &lekha) -> ArgGroup` | Add requires entry; builder, returns handle for chaining. |
| `ArgGroup::get_id(&ami, out: &bodlano nijlekha) -> bul` | Copy id into `out`; true if set/present. |
| `ArgGroup::is_required(&ami) -> bul` | Predicate: true iff required is set/true. |
| `ArgGroup::is_multiple(&ami) -> bul` | Predicate: true iff multiple is set/true. |
| `ArgGroup::get_args_count(&ami) -> songkhya` | Introspection: number of args. |
| `ArgGroup::get_arg_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Introspection: copy arg at idx into `out`; true if in range. |

## Man (12 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `Man::notun(cmd: &Command) -> Man` | Banglish constructor: man page for `cmd` (title defaults to command name, section 1). |
| `Man::new(cmd: &Command) -> Man` | English constructor: same as `notun`. |
| `Man::title(&bodlano ami, v: &lekha) -> Man` | Builder: set title; mutates the shared handle and returns it for chaining. |
| `Man::section(&bodlano ami, v: &lekha) -> Man` | Builder: set section; mutates the shared handle and returns it for chaining. |
| `Man::date(&bodlano ami, v: &lekha) -> Man` | Builder: set date; mutates the shared handle and returns it for chaining. |
| `Man::source(&bodlano ami, v: &lekha) -> Man` | Builder: set source; mutates the shared handle and returns it for chaining. |
| `Man::manual(&bodlano ami, v: &lekha) -> Man` | Builder: set manual; mutates the shared handle and returns it for chaining. |
| `Man::render(&ami, out: &bodlano nijlekha) -> songkhya` | Render the full roff man page, appending to `out`; returns bytes appended. |
| `Man::banao(&ami, out: &bodlano nijlekha) -> songkhya` | Banglish alias of `render`. |
| `Man::render_string(&ami, out: &bodlano String) -> songkhya` | English `String` out-param variant of `render`. |
| `Man::get_filename(&ami, out: &bodlano nijlekha) -> bul` | Copy `<title>.<section>` filename into `out` (ignores title override, like upstream); always true. |
| `Man::get_filename_string(&ami, out: &bodlano String) -> bul` | English `String` out-param variant of `get_filename`. |

## Styles (13 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `Styles::notun() -> Styles` | Banglish constructor: Styles with clap default SGR codes per slot. |
| `Styles::new() -> Styles` | English constructor: same defaults as `notun`. |
| `Styles::header(&bodlano ami, code: &lekha) -> Styles` | Builder: set header; mutates the shared handle and returns it for chaining. |
| `Styles::usage(&bodlano ami, code: &lekha) -> Styles` | Builder: set usage; mutates the shared handle and returns it for chaining. |
| `Styles::literal(&bodlano ami, code: &lekha) -> Styles` | Builder: set literal; mutates the shared handle and returns it for chaining. |
| `Styles::placeholder(&bodlano ami, code: &lekha) -> Styles` | Builder: set placeholder; mutates the shared handle and returns it for chaining. |
| `Styles::error(&bodlano ami, code: &lekha) -> Styles` | Builder: set error; mutates the shared handle and returns it for chaining. |
| `Styles::valid(&bodlano ami, code: &lekha) -> Styles` | Builder: set valid; mutates the shared handle and returns it for chaining. |
| `Styles::invalid(&bodlano ami, code: &lekha) -> Styles` | Builder: set invalid; mutates the shared handle and returns it for chaining. |
| `Styles::context(&bodlano ami, code: &lekha) -> Styles` | Builder: set context; mutates the shared handle and returns it for chaining. |
| `Styles::context_value(&bodlano ami, code: &lekha) -> Styles` | Builder: set context_value; mutates the shared handle and returns it for chaining. |
| `Styles::shironam(&bodlano ami, code: &lekha) -> Styles` | Banglish alias of `header`. |
| `Styles::bhul_rong(&bodlano ami, code: &lekha) -> Styles` | Banglish alias of `error`. |

## ValueEnum (16 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `ValueEnum::notun(name: &lekha) -> ValueEnum` | Banglish constructor: named value-enum builder (attach with Arg::value_enum). |
| `ValueEnum::new(name: &lekha) -> ValueEnum` | English constructor: same as `notun`. |
| `ValueEnum::variant(&bodlano ami, v: &lekha) -> ValueEnum` | Add variant entry; builder, returns handle for chaining. |
| `ValueEnum::dhoron(&bodlano ami, v: &lekha) -> ValueEnum` | Banglish alias of `variant`. |
| `ValueEnum::variant_help(&bodlano ami, v: &lekha, help: &lekha) -> ValueEnum` | Add variant help entry; builder, returns handle for chaining. |
| `ValueEnum::variant_hide(&bodlano ami, v: &lekha) -> ValueEnum` | Add variant hide entry; builder, returns handle for chaining. |
| `ValueEnum::variant_alias(&bodlano ami, v: &lekha, alias: &lekha) -> ValueEnum` | Add variant alias entry; builder, returns handle for chaining. |
| `ValueEnum::variant_visible_alias(&bodlano ami, v: &lekha, alias: &lekha) -> ValueEnum` | Add variant visible alias entry; builder, returns handle for chaining. |
| `ValueEnum::ignore_case(&bodlano ami, v: bul) -> ValueEnum` | Builder: set ignore case; mutates the shared handle and returns it for chaining. |
| `ValueEnum::boro_chhoto_ek(&bodlano ami, v: bul) -> ValueEnum` | Banglish alias of `ignore_case`. |
| `ValueEnum::get_name(&ami, out: &bodlano nijlekha) -> bul` | Copy name into `out`; true if set/present. |
| `ValueEnum::variant_count(&ami) -> songkhya` | Number of variants declared so far. |
| `ValueEnum::নতুন(name: &লেখা) -> ValueEnum` | Bangla alias of `ValueEnum::notun`. |
| `ValueEnum::ধরন(&বদলানো আমি, v: &লেখা) -> ValueEnum` | Bangla alias of `variant`. |
| `ValueEnum::ধরন_সাহায্য(&বদলানো আমি, v: &লেখা, help: &লেখা) -> ValueEnum` | Bangla alias of `variant_help`. |
| `ValueEnum::ধরন_লুকাও(&বদলানো আমি, v: &লেখা) -> ValueEnum` | Bangla alias of `variant_hide`. |

## OsString (13 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `OsString::notun() -> OsString` | Banglish constructor: empty owned byte string. |
| `OsString::new() -> OsString` | English constructor: empty OsString (alias of `notun`). |
| `OsString::from_lekha(v: &lekha) -> OsString` | Constructor from a string literal/view (copies bytes). |
| `OsString::len(&ami) -> songkhya` | Byte length. |
| `OsString::doirgho(&ami) -> songkhya` | Banglish alias of `len`. |
| `OsString::byte_at(&ami, idx: songkhya) -> songkhya` | Byte at idx, or -1 if out of range. |
| `OsString::bait_e(&ami, idx: songkhya) -> songkhya` | Banglish alias of `byte_at`. |
| `OsString::is_valid_utf8(&ami) -> bul` | Predicate: true iff valid utf8 is set/true. |
| `OsString::to_nijlekha(&ami, out: &bodlano nijlekha) -> bul` | Copy raw bytes into `out` nijlekha (may be invalid UTF-8); always true. |
| `OsString::eq_lekha(&ami, v: &lekha) -> bul` | Byte-equality against a string literal/view. |
| `OsString::নতুন() -> OsString` | Bangla alias of `OsString::notun`. |
| `OsString::দৈর্ঘ্য(&আমি) -> সংখ্যা` | Bangla alias of `len`. |
| `OsString::বাইট_এ(&আমি, idx: সংখ্যা) -> সংখ্যা` | Bangla alias of `byte_at`. |

## CompletionCandidate (0 methods)

No methods (CL36 cap): use the `clap_candidate_*` / `clap_completer_*` free functions below.

## ValueParser (3 methods)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `ValueParser::notun(k: songkhya) -> ValueParser` | Banglish constructor from a CLAP_PARSER_* kind constant. |
| `ValueParser::from_name(name: &lekha) -> ValueParser` | Constructor from a type name ("i64","u64","f64","bool","boolish","string","non_empty_string","os_string","path_buf","ranged_i64","ranged_u64"); unknown name falls back to string parser. |
| `ValueParser::from_name_range(name: &lekha, lo: songkhya, hi: songkhya) -> ValueParser` | Ranged constructor from type name + lo/hi (i64/u64 promote to ranged kinds; unknown name falls back to ranged_i64). |

## Free functions `clap_*` (73)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `clap_str_width(s: &lekha) -> songkhya` | Per-char unicode-width 0.2.3 display width of s (clap parity default). |
| `clap_str_width_seq(s: &lekha) -> songkhya` | Sequence-aware display width of s (ZWJ/skin-tone/keycap/Bangla syllables); opt-in, deviates from clap. |
| `clap_char_width(cp: songkhya) -> songkhya` | Display width of one codepoint (unicode-width 0.2.3 table). |
| `clap_shell_from_name(name: &lekha) -> songkhya` | Map "bash"/"zsh"/"fish"/"elvish"/"powershell" to CLAP_SHELL_*; -1 if unknown. |
| `clap_generate(shell: songkhya, cmd: &Command, bin: &lekha, out: &bodlano nijlekha) -> songkhya` | AOT shell completions (clap_complete generate): append script for shell/bin to `out`; returns bytes appended, -1 bad shell. |
| `clap_generate_string(shell: songkhya, cmd: &Command, bin: &lekha, out: &bodlano String) -> songkhya` | English String out-param variant of `clap_generate`. |
| `clap_generate_to_file(shell: songkhya, cmd: &Command, bin: &lekha, path: &lekha) -> songkhya` | Generate AOT completions and write them to `path`; returns bytes written / negative on error. |
| `clap_complete_candidates(cmd: &Command, words: &vektor<nijlekha>, out: &bodlano vektor<nijlekha>) -> songkhya` | Values-only dynamic candidate helper: words after bin name, last word = current prefix; fills `out` with candidate values (help dropped), returns count. |
| `clap_complete_registration(shell: songkhya, cmd: &Command, bin: &lekha, out: &bodlano nijlekha) -> songkhya` | Render the dynamic-completion registration script for shell/bin into `out` (bin explicit, used as-is incl. empty); 0 ok, -1 bad shell. |
| `clap_complete_registration_with(shell: songkhya, cmd: &Command, completer: &lekha, out: &bodlano nijlekha) -> songkhya` | Registration script with explicit completer path (bin defaults to command bin_name/name); 0 ok, -1 bad shell. |
| `clap_complete_env_exit(cmd: &Command, bin: &lekha) -> songkhya` | Non-exiting form: -1 not completion, 0 handled, 2 upstream error printed to stderr. Bin is explicit (upstream CompleteEnv::bin), used as-is incl. empty. |
| `clap_complete_env_with(cmd: &Command, bin: &lekha, completer: &lekha) -> songkhya` | clap_complete_env_exit with explicit completer path (used as-is, incl. empty). |
| `clap_complete_env_with_nij(cmd: &Command, bin: &nijlekha, completer: &nijlekha) -> songkhya` | clap_complete_env_with for dynamically built nijlekha bin/completer strings. |
| `clap_complete_env_var(cmd: &Command, var: &lekha, bin: &lekha) -> songkhya` | clap_complete_env_exit with a custom env var name instead of COMPLETE (upstream CompleteEnv::var). |
| `clap_complete_env(cmd: &Command, bin: &lekha) -> bul` | Dynamic completion entry (upstream CompleteEnv::complete): false = not a completion call (run app), true = handled (exit 0); upstream errors print to stderr and exit 2. |
| `clap_value_parser_kind(name: &lekha) -> songkhya` | Map a type name to CLAP_PARSER_* kind; -1 if unknown. |
| `clap_matches_error_downcast(expected_fam: songkhya, actual_fam: songkhya, out: &bodlano nijlekha) -> songkhya` | Write upstream downcast message ("Could not downcast to X, need to downcast to Y") for family codes into `out`; returns 0. |
| `clap_matches_error_unknown(out: &bodlano nijlekha) -> songkhya` | Write upstream unknown-id MatchesError message into `out`. |
| `clap_is_sequence_width(cmd: &Command) -> bul` | True if sequence_width is enabled on cmd (free fn, CL36). |
| `clap_arg_is_default_os(a: &Arg) -> bul` | True if the arg default came from default_value_os/default_values_os. |
| `clap_arg_default_value_os_add(a: &bodlano Arg, v: &OsString) -> Arg` | Append one OsString default value to arg; returns the Arg handle (free fn, CL36). |
| `clap_value_parser_ranged_i64(lo: songkhya, hi: songkhya) -> ValueParser` | Build a ranged-i64 ValueParser handle directly (lo..=hi). |
| `clap_value_parser_ranged_u64(lo: songkhya, hi: songkhya) -> ValueParser` | Build a ranged-u64 ValueParser handle directly (lo..=hi, signed-word bit patterns). |
| `clap_value_parser_kind_of(vp: &ValueParser) -> songkhya` | CLAP_PARSER_* kind stored in a ValueParser handle. |
| `clap_value_family(m: &ArgMatches, id: &lekha) -> songkhya` | Stored value family code for id (for downcast messages); -1 unknown id. |
| `clap_man_render_title(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man title section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_name_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man name section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_synopsis_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man synopsis section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_description_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man description section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_options_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man options section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_subcommands_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man subcommands section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_extra_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man extra section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_render_version_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man version section (roff, with preamble, upstream per-section form) into `out`; -1 if no version (upstream panics). |
| `clap_man_render_authors_section(man: &Man, out: &bodlano nijlekha) -> songkhya` | Render man authors section (roff, with preamble, upstream per-section form) into `out`. |
| `clap_man_generate_to(man: &Man, dir: &lekha) -> songkhya` | Write this one Man page into dir as <title>.<section>; 1 on success, negative on error. |
| `clap_subcommand_help_heading(cmd: &bodlano Command, v: &lekha) -> Command` | Set subcommands-section heading / synopsis subcommand word; returns Command handle (free fn, CL36). |
| `clap_next_display_order(cmd: &bodlano Command, n: songkhya) -> Command` | Reseed auto display-order counter to n, or disable auto-assignment with n<0 (unset = 999); returns Command handle (free fn, CL36). |
| `clap_poroborti_dekhanor_krom(cmd: &bodlano Command, n: songkhya) -> Command` | Banglish alias of `clap_next_display_order`. |
| `clap_try_get_matches_from_mut(cmd: &bodlano Command, argv: &vektor<nijlekha>) -> folafol<ArgMatches, ClapError>` | Alias of Command::try_get_matches_from (handles are already shared/reusable; free fn, CL36). |
| `clap_chesta_mil_nao_hote_bodlano(cmd: &bodlano Command, argv: &vektor<nijlekha>) -> folafol<ArgMatches, ClapError>` | Banglish alias of `clap_try_get_matches_from_mut`. |
| `clap_get_matches_mut(cmd: &bodlano Command) -> ArgMatches` | Alias of Command::get_matches (free fn, CL36). |
| `clap_mil_nao_bodlano(cmd: &bodlano Command) -> ArgMatches` | Banglish alias of `clap_get_matches_mut`. |
| `clap_command_display_order(cmd: &Command) -> songkhya` | Effective display order of cmd (finalizes parent counter first if registered). |
| `clap_candidate_new(v: &lekha) -> CompletionCandidate` | New CompletionCandidate with this value (no methods on the type — CL36; use clap_candidate_* setters). |
| `clap_candidate_help(cand: &bodlano CompletionCandidate, v: &lekha) -> songkhya` | Set candidate help text; returns songkhya slot value, NOT the candidate (no chaining). |
| `clap_candidate_id(cand: &bodlano CompletionCandidate, v: &lekha) -> songkhya` | Set candidate id (dedup key); returns songkhya, not the candidate. |
| `clap_candidate_tag(cand: &bodlano CompletionCandidate, v: &lekha) -> songkhya` | Set candidate tag/group heading; returns songkhya, not the candidate. |
| `clap_candidate_display_order(cand: &bodlano CompletionCandidate, n: songkhya) -> songkhya` | Set candidate display order (n<0 unsets); returns songkhya, not the candidate. |
| `clap_candidate_hide(cand: &bodlano CompletionCandidate, v: bul) -> songkhya` | Hide candidate from completion output; returns songkhya, not the candidate. |
| `clap_arg_add_candidate(jarg: &bodlano Arg, cand: &CompletionCandidate) -> songkhya` | Add a static completion candidate to arg (prefix-filtered); returns candidate count. |
| `clap_arg_value_completer(jarg: &bodlano Arg, f: fn(songkhya) -> songkhya) -> songkhya` | Register lazy custom completer fn(ctx)->songkhya for arg values (output not prefix-filtered); returns 0. |
| `clap_arg_path_completer(jarg: &bodlano Arg, hint: songkhya) -> songkhya` | PathCompleter for arg: hint = CLAP_HINT_ANY_PATH/FILE_PATH/DIR_PATH/EXECUTABLE_PATH, 0 clears; returns stored hint. |
| `clap_arg_path_extension(jarg: &bodlano Arg, ext: &lekha) -> songkhya` | Add a PathCompleter file extension (no leading dot); returns extension count. |
| `clap_candidate_add_prefix(cand: &bodlano CompletionCandidate, prefix: &lekha) -> songkhya` | Prepend prefix to candidate value (upstream CompletionCandidate::add_prefix); returns 0. |
| `clap_arg_path_stdio(jarg: &bodlano Arg) -> songkhya` | PathCompleter::stdio: add `-` candidate (help `stdio`) when current value is empty; returns 1. |
| `clap_arg_path_current_dir(jarg: &bodlano Arg, dir: &lekha) -> songkhya` | PathCompleter::current_dir override for relative path completion; returns dir length. |
| `clap_command_subcommand_completer(cmd: &bodlano Command, f: fn(songkhya) -> songkhya) -> songkhya` | Register lazy external-subcommand completer fn(ctx)->songkhya on cmd; returns 0. |
| `clap_command_add_sub_candidate(cmd: &bodlano Command, cand: &CompletionCandidate) -> songkhya` | Add a static external-subcommand candidate to cmd; returns candidate count. |
| `clap_completer_arg_index(ctx: songkhya) -> songkhya` | Inside a completer fn: index of the arg being completed, from ctx. |
| `clap_completer_current(ctx: songkhya, out: &bodlano nijlekha) -> songkhya` | Inside a completer fn: copy the current word/prefix from ctx into `out`. |
| `clap_completer_push(ctx: songkhya, cand: &CompletionCandidate) -> songkhya` | Inside a completer fn: push a CompletionCandidate into the result list. |
| `clap_completer_push_value(ctx: songkhya, v: &lekha) -> songkhya` | Inside a completer fn: push a plain value candidate. |
| `clap_arg_short_alias(jarg: &bodlano Arg, c: songkhya) -> songkhya` | Add a hidden short alias (byte code c, e.g. 120 for x) to arg; returns short-alias count (free fn, CL36). |
| `clap_arg_visible_short_alias(jarg: &bodlano Arg, c: songkhya) -> songkhya` | Add a visible short alias (byte code c) to arg; returns short-alias count (free fn, CL36). |
| `clap_command_allow_missing_positional(cmd: &bodlano Command, v: bul) -> Command` | Upstream `Command::allow_missing_positional`: skip the second-to-last positional when the next token is a flag/subcommand/absent, reserving the value for the last positional (free fn, CL36; Step 16 residue A). |
| `clap_adeshe_harano_obosthan_onumoti(cmd: &bodlano Command, v: bul) -> Command` | Banglish alias of `clap_command_allow_missing_positional`. |
| `clap_command_is_allow_missing_positional_set(cmd: &Command) -> bul` | True if allow_missing_positional is enabled on cmd (free fn, CL36). |
| `clap_adeshe_harano_obosthan_onumoti_ache(cmd: &Command) -> bul` | Banglish alias of `clap_command_is_allow_missing_positional_set`. |
| `clap_arg_value_terminator(jarg: &bodlano Arg, v: &lekha) -> Arg` | Upstream `Arg::value_terminator`: token that ends this arg's values and is consumed, not stored (free fn, CL36; Step 16 residue A). Clearing: `clap_arg_value_terminator_clear` (Step 17). |
| `clap_juktir_man_shesh_chinho(jarg: &bodlano Arg, v: &lekha) -> Arg` | Banglish alias of `clap_arg_value_terminator`. |
| `clap_arg_value_terminator_clear(jarg: &bodlano Arg) -> Arg` | Upstream `value_terminator(None)`: clear the terminator back to unset (Step 17). |
| `clap_juktir_man_shesh_chinho_muchho(jarg: &bodlano Arg) -> Arg` | Banglish alias of `clap_arg_value_terminator_clear`. |
| `clap_arg_get_value_terminator(jarg: &Arg, out: &bodlano nijlekha) -> bul` | Copy the value terminator into `out`; false if unset (free fn, CL36). |
| `clap_juktir_man_shesh_chinho_nao(jarg: &Arg, out: &bodlano nijlekha) -> bul` | Banglish alias of `clap_arg_get_value_terminator`. |
| `clap_command_args_override_self(cmd: &bodlano Command, v: bul) -> Command` | Upstream `Command::args_override_self`: later occurrences of any arg override earlier ones (free fn, CL36; Step 16 residue A). |
| `clap_adeshe_jukti_nijeke_bodlay(cmd: &bodlano Command, v: bul) -> Command` | Banglish alias of `clap_command_args_override_self`. |
| `clap_command_is_args_override_self(cmd: &Command) -> bul` | True if command-level args_override_self is enabled (free fn, CL36). |
| `clap_adeshe_jukti_nijeke_bodlay_ache(cmd: &Command) -> bul` | Banglish alias of `clap_command_is_args_override_self`. |

## Free functions, other public (13)

| Signature (as in src/lib.prr) | Semantics |
|---|---|
| `lekhar_prostho_krom(s: &lekha) -> songkhya` | Banglish alias of `clap_str_width_seq`. |
| `lekhar_prostho(s: &lekha) -> songkhya` | Banglish alias of `clap_str_width`. |
| `jukti_notun(id: &lekha) -> Arg` | Free-function alias of `Arg::notun`. |
| `যুক্তি_নতুন(id: &লেখা) -> Arg` | Bangla alias of `Arg::notun`. |
| `adesh_notun(name: &lekha) -> Command` | Free-function alias of `Command::notun`. |
| `আদেশ_নতুন(name: &লেখা) -> Command` | Bangla alias of `Command::notun`. |
| `dol_notun(id: &lekha) -> ArgGroup` | Free-function alias of `ArgGroup::notun`. |
| `man_generate_to(cmd: &Command, dir: &lekha) -> songkhya` | Write man pages for cmd + all (visible) subcommands into dir; returns files written, negative on error. |
| `lekha_mil_lekha(a: &lekha, b: &lekha) -> bul` | String equality helper (lekha == lekha); leaked utility, not clap API — candidate for cl_ rename/internalising. |
| `sompurno_banao(shell: songkhya, cmd: &Command, bin: &lekha, out: &bodlano nijlekha) -> songkhya` | Banglish alias of `clap_generate`. |
| `styles_notun() -> Styles` | Free-function alias of `Styles::notun`. |
| `value_enum_notun(name: &lekha) -> ValueEnum` | Free-function alias of `ValueEnum::notun`. |
| `os_string_notun() -> OsString` | Free-function alias of `OsString::notun`. |

## Macros (4)

Textual macros; arguments are expressions, expanded once each.
Upstream literal-token forms (`arg!(-n --name <NAME>)`,
`value_parser!(u64)`, zero-arg `command!()` from Cargo env)
are not expressible yet (CL28/CL30/CL35).

| Macro | Expands to |
|---|---|
| `command!()` | `Command::new("prog")` |
| `command!($name)` | `Command::new($name)` |
| `command!($name, $ver)` | `Command::new($name).version($ver)` |
| `command!($name, $ver, $about)` | `Command::new($name).version($ver).about($about)` |
| `arg!($id)` | `Arg::new($id)` |
| `arg!($id, $long)` | `Arg::new($id).long($long)` |
| `arg!($id, $long, $help)` | `Arg::new($id).long($long).help($help)` |
| `command_bn!($name[, $ver])` | Banglish `Command::notun(...)` form |
| `value_parser!($t)` | `ValueParser::from_name($t)` — bind to a variable, then `.value_parser(&vp)` |
| `value_parser!($t, $lo, $hi)` | `ValueParser::from_name_range($t, $lo, $hi)` |

## Constants (83)

All `songkhya` (i64). Groups: `CLAP_ACTION_*` (SET, SET_TRUE,
COUNT, APPEND, SET_FALSE, HELP, VERSION, HELP_SHORT,
HELP_LONG; + Banglish `kaj_*` and Bangla `কাজ_*` spellings
for all of them),
`CLAP_ERR_*` (17 upstream ErrorKinds; EMPTY_VALUE,
VALUE_PARSER, TOO_MANY_OCCURRENCES are documented aliases of
INVALID_VALUE, VALUE_VALIDATION, ARGUMENT_CONFLICT),
`CLAP_COLOR_*` (AUTO/ALWAYS/NEVER), `CLAP_SHELL_*`
(BASH/ZSH/FISH/ELVISH/POWERSHELL), `CLAP_HINT_*` (13 value
hints), `CLAP_PARSER_*` (13 parser kinds), `CLAP_SOURCE_*`
(NONE/COMMAND_LINE/DEFAULT/ENV; + `utso_poribesh`),
`CLAP_STYLE_*` (HEADER/USAGE/LITERAL/PLACEHOLDER/ERROR/VALID/
INVALID slot ids). Exact names/values: see `src/lib.prr`
lines 27–153 (also reproduced in `api-inventory.txt`).

## Step 22 additions (API-shape gaps, worker B)

Measured against real clap 4.6.10 (upstream source +
scratch probe) before implementing; in-binary assertions
in `tests/cases` (`s22 ...` labels). Packed list spellings
follow the existing `vektor<nijlekha>` convention.
`check_api_docs.sh` names total after this step: 687.

### Arg

| Method | Semantics |
|---|---|
| `hide_short_help(&bodlano ami, v: bul) -> Arg` / `chhoto_sahajjo_lukao` / `ছোট_সাহায্য_লুকাও` | Hide from short help only (upstream `should_show_arg`); usage and completions unaffected; `next_line_help` overrides; counts toward long-help availability ("see more with '--help'"). |
| `hide_long_help(&bodlano ami, v: bul) -> Arg` / `lomba_sahajjo_lukao` / `লম্বা_সাহায্য_লুকাও` | Hide from long help only; man body falls back to short help. Both hides set: man lists the option with no body. |
| `is_hide_short_help_set(&ami) -> bul` / `chhoto_sahajjo_lukano_ache` / `ছোট_সাহায্য_লুকানো_আছে` | Getter. |
| `is_hide_long_help_set(&ami) -> bul` / `lomba_sahajjo_lukano_ache` / `লম্বা_সাহায্য_লুকানো_আছে` | Getter. |
| `required_if_eq(&bodlano ami, id: &lekha, val: &lekha) -> Arg` / `man_mille_abosshok` / `মান_মিললে_আবশ্যক` | Required when arg `id` has a non-default (CLI/env) value equal to `val`; a default condition value does not trigger, a group id never triggers, and this arg's own default does not satisfy it. Debug-asserts: unknown condition id, `required` conflict (upstream messages). |
| `required_if_eq_any(&bodlano ami, pairs: &vektor<nijlekha>) -> Arg` / `man_mille_abosshok_ekta` | Packed `"id=value"` entries; any one hit triggers. Entries without `=` are ignored (packed convention). |
| `required_if_eq_all(&bodlano ami, pairs: &vektor<nijlekha>) -> Arg` / `man_mille_abosshok_sob` | Packed `"id=value"`; all must hit. |
| `requires_if(&bodlano ami, val: &lekha, id: &lekha) -> Arg` / `man_mille_dorkar` / `মান_মিললে_দরকার` | Upstream argument order: when this arg's own non-default value equals `val`, `id` (arg or group) is required; transitive `requires` unroll. |
| `requires_if_present(&bodlano ami, id: &lekha) -> Arg` / `thakle_dorkar` / `থাকলে_দরকার` | `ArgPredicate::IsPresent` spelling: own non-default presence requires `id`. |
| `requires_ifs(&bodlano ami, pairs: &vektor<nijlekha>) -> Arg` / `man_mille_dorkar_gulo` | Packed `"value=id"` entries (last `=` splits, so the value may contain `=`). |
| `default_missing_values(&bodlano ami, vals: &vektor<nijlekha>) -> Arg` / `na_thakle_man_gulo` | Values stored when the flag is present without values; last setter wins vs `default_missing_value` in both orders; works under `require_equals`. |
| `overrides_with_all(&bodlano ami, ids: &vektor<nijlekha>) -> Arg` / `bodle_dao_sob` | Bulk `overrides_with`. |
| `use_value_delimiter(&bodlano ami, v: bul) -> Arg` / `man_bhag_byabohar` / `মান_ভাগ_ব্যবহার` | Upstream-exact: `sotto` sets the delimiter to `,` (overwriting any prior `value_delimiter`), `mittha` clears it (`get_value_delimiter` then reports none). |
| `get_default_values_count(&ami) -> songkhya` / `purbo_man_sonkha` | `get_default_values` count/at spelling; a singular default counts 1. |
| `get_default_value_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` / `purbo_man_nao` | One default value by index. |
| `get_default_value_at_string(&ami, idx: songkhya) -> nijlekha` | String-returning form. |

### Command

| Method | Semantics |
|---|---|
| `subcommand_precedence_over_arg(&bodlano ami, v: bul) -> Command` / `upo_adesh_age` / `উপ_আদেশ_আগে` | A possible subcommand (name/alias/help/inferred prefix) interrupts an open positional run or option value consumption; an exact-arity option/positional interrupted this way errors missing-value / wrong-number-of-values as upstream. |
| `is_subcommand_precedence_over_arg_set(&ami) -> bul` / `upo_adesh_age_ache` | Getter. |
| `dont_delimit_trailing_values(&bodlano ami, v: bul) -> Command` / `shesh_man_bhag_na` / `শেষ_মান_ভাগ_না` | Global: values after `--` are not delimiter-split — the whole occurrence when it starts after `--`, only the first trailing value when the occurrence started before `--`; `trailing_var_arg` captures unsplit. Propagates to subcommands. |
| `is_dont_delimit_trailing_values_set(&ami) -> bul` / `shesh_man_bhag_na_ache` | Getter. |
| `disable_colored_help(&bodlano ami, v: bul) -> Command` / `rong_sahajjo_bondho` / `রঙ_সাহায্য_বন্ধ` | Global. Measured upstream scope: only `print_help`/`print_long_help` go uncoloured; `render_help` and error rendering keep colour. |
| `is_disable_colored_help_set(&ami) -> bul` / `rong_sahajjo_bondho_ache` | Getter. |
| `get_before_help(&ami, out: &bodlano nijlekha) -> bul` / `age_sahajjo_nao` / `get_before_help_string(&ami) -> nijlekha` | Introspection; `mittha`/empty when unset. |
| `get_after_help(&ami, out: &bodlano nijlekha) -> bul` / `pore_sahajjo_nao` / `get_after_help_string(&ami) -> nijlekha` | Introspection. |
| `get_before_long_help(&ami, out: &bodlano nijlekha) -> bul` / `age_lomba_sahajjo_nao` / `get_before_long_help_string(&ami) -> nijlekha` | Introspection. |
| `get_after_long_help(&ami, out: &bodlano nijlekha) -> bul` / `pore_lomba_sahajjo_nao` / `get_after_long_help_string(&ami) -> nijlekha` | Introspection. |
| `get_long_version(&ami, out: &bodlano nijlekha) -> bul` / `lomba_shongskoron_nao` / `get_long_version_string(&ami) -> nijlekha` | Introspection. |
| `get_overridden_usage(&ami, out: &bodlano nijlekha) -> bul` / `override_babohar_nao` / `get_overridden_usage_string(&ami) -> nijlekha` | Introspection. |
| `get_subcommand_value_name(&ami, out: &bodlano nijlekha) -> bul` / `upo_adesher_maner_nam_nao` / `get_subcommand_value_name_string(&ami) -> nijlekha` | Introspection. |
| `get_next_help_heading(&ami, out: &bodlano nijlekha) -> bul` / `poroborti_sahajjo_shironam_nao` / `get_next_help_heading_string(&ami) -> nijlekha` | Introspection. |
| `get_color(&ami) -> songkhya` / `rong_nao` / `রঙ_নাও` | `CLAP_COLOR_*` value. |

### ArgMatches / ArgGroup

| Method | Semantics |
|---|---|
| `args_present(&ami) -> bul` / `jukti_ache` / `যুক্তি_আছে` | True when any arg has a non-default (CLI/env) value; default-only and subcommand-only are `mittha`. |
| `is_valid_subcommand(&ami, name: &lekha) -> bul` / `upo_adesh_thik_ache` | Canonical names only (aliases `mittha`); `""` and `"help"` (when the help subcommand exists) are `sotto`, as upstream. |
| `remove_subcommand(&bodlano ami, out_name: &bodlano nijlekha) -> ArgMatches` / `upo_adesh_sorao` / `উপ_আদেশ_সরাও` | Removes and returns the subcommand matches, name in `out_name`; returned handle has `st == 0` when there was none (upstream `Option` spelling). |
| `remove_occurrences(&bodlano ami, id: &lekha) -> songkhya` / `ghotona_sorao` / `ঘটনা_সরাও` | Removes every entry for `id`, returns the occurrence count removed, `-1` when absent (upstream `Option<Occurrences>` spelling; read values first with `get_occurrences`). |
| `is_required_set(&ami) -> bul` / `abosshok_ache` | ArgGroup getter. |
| `get_id_string(&ami) -> nijlekha` | ArgGroup string form. |
| `get_arg_at_string(&ami, idx: songkhya) -> nijlekha` | ArgGroup string form. |

## Step 23 additions (deferred API, worker A)

Measured against real clap 4.6.10 (upstream source +
scratch probe) before implementing; in-binary assertions
in `tests/cases` (`s23 ...` labels, 44 new). Claims below
cover the measured shapes only, not universal parity.
`check_api_docs.sh` names total after this slice: 752.

### Command

| Method | Semantics |
|---|---|
| `flatten_help(&bodlano ami, v: bul) -> Command` / `sahajjo_chapta_koro` / `সাহায্য_চ্যাপ্টা_করো` | Help/usage render slice: usage becomes one line per visible subcommand (declaration order, recursive through nested `flatten_help`, help subcommand last per level; own line dropped under `subcommand_required` without `args_conflicts_with_subcommands`), and the Commands section is replaced by one `<chain>:` section per visible subcommand (display-order sorted) listing its shown non-global args interleaved with auto `-h`/`-V`. Template `{all-args}` carries the flat sections, `{subcommands}` stays normal; smart usage is unaffected; full error usage is the flattened form. Rendering propagates globals/settings and recomputes usage prefixes, like upstream build. Override usage still wins the usage block; sections still flatten. Step 24: flatten wins over `multicall` (empty-chain applet lines/sections ` ls`, own line dropped, explicit `bin_name` spells the chain, nested applet flatten, template `{usage}`/`{all-args}`/`{subcommands}`, error usage; byte-exact vs clap 4.6.10 on measured trees incl. man/completions, which flatten does not affect). |
| `is_flatten_help_set(&ami) -> bul` / `sahajjo_chapta_ache` / `সাহায্য_চ্যাপ্টা_আছে` | Getter. |
| `get_styles(&ami) -> Styles` / `rong_dhoron_nao` / `রঙ_ধরন_নাও` | Upstream returns `&Styles` (the default when unset). Attached Styles comes back as the same shared buffer (mutating it restyles the command); unset returns a fresh default Styles each call, so mutating it does not affect the command. |
| `mut_args(&bodlano ami, f: fn(songkhya) -> songkhya) -> Command` / `sob_jukti_bodlao` / `সব_যুক্তি_বদলাও` | Apply `f` to every registered arg in declaration order, preserving order; built-in `-h`/`-V` are never visited. Pirbaba shape (CL5: no by-value struct parameters, so upstream `FnMut(Arg) -> Arg` is impossible): `f` receives the Arg handle word and returns a handle word — `0` keeps the original, the same word means mutated in place, any other word replaces the entry. Use `clap_arg_handle` inside the callback. |
| `mut_group(&bodlano ami, id: &lekha, f: fn(songkhya) -> songkhya) -> Command` / `dol_bodlao` / `দল_বদলাও` | Mutate one group by id; the group moves to the end of the group list (upstream remove+push). Same callback shape as `mut_args` with `clap_group_handle`. Unknown id is a no-op (upstream panics; documented deviation, as `mut_arg`). |
| `mut_subcommand(&bodlano ami, name: &lekha, f: fn(songkhya) -> songkhya) -> Command` / `upo_adesh_bodlao` / `উপ_আদেশ_বদলাও` | Step 24: mutate one subcommand by exact name (aliases do not match, measured); it moves to the end of the registration list (upstream remove+push) while display order is kept. Same callback shape as `mut_args` with `clap_command_handle` (`0` keeps, same word in place, other word replaces and the old name stops dispatching). Unknown name is a no-op and `f` is not called (upstream panics `Command \`x\` is undefined`; documented deviation, as `mut_group`). |
| `mut_subcommands(&bodlano ami, f: fn(songkhya) -> songkhya) -> Command` / `sob_upo_adesh_bodlao` / `সব_উপ_আদেশ_বদলাও` | Step 24: apply `f` to every registered subcommand in declaration order, preserving order; the built-in help subcommand is never visited. Same callback shape as `mut_subcommand`. |
| `যুক্তি_বদলাও(&বদলানো আমি, id: &লেখা) -> Arg` | Bangla alias of `mut_arg`. Step 23: `mut_arg` now also moves the arg to the end of the registration list, matching upstream remove+push. |

| Function | Semantics |
|---|---|
| `clap_arg_handle(w: songkhya) -> Arg` / `jukti_handle_nao` / `যুক্তি_হ্যান্ডেল_নাও` | Turn a `mut_args` callback word back into the typed Arg handle. |
| `clap_group_handle(w: songkhya) -> ArgGroup` / `dol_handle_nao` / `দল_হ্যান্ডেল_নাও` | Turn a `mut_group` callback word back into the typed ArgGroup handle. |
| `clap_command_handle(w: songkhya) -> Command` / `adesh_handle_nao` / `আদেশ_হ্যান্ডেল_নাও` | Step 24: turn a `mut_subcommand`/`mut_subcommands` callback word back into the typed Command handle. |

### Arg (`_os` family)

Upstream `env_os`/`default_value_os` are deprecated OsStr
spellings of `env`/`default_value`; the rest delegate to
the plain setters. Bytes are duplicated raw, invalid
UTF-8 included. `default_missing_values_os` takes a
`vektor<songkhya>` of OsString handle words, as
`default_values_os` already did. Last setter wins between
singular and plural default-missing in both orders,
across the plain and `_os` spellings.

| Method | Semantics |
|---|---|
| `env_os(&bodlano ami, v: &OsString) -> Arg` / `poribesh_os` / `পরিবেশ_ওএস` | `env` with an OsString variable name. |
| `default_missing_value_os(&bodlano ami, v: &OsString) -> Arg` / `na_thakle_man_os` / `না_থাকলে_মান_ওএস` | `default_missing_value` with OsString bytes. |
| `default_missing_values_os(&bodlano ami, vals: &vektor<songkhya>) -> Arg` / `na_thakle_man_gulo_os` / `না_থাকলে_মান_গুলো_ওএস` | `default_missing_values` with OsString handle words. |
| `default_value_if_os(&bodlano ami, cond: &lekha, value: &OsString) -> Arg` / `sorto_purbo_man_os` / `শর্ত_পূর্ব_মান_ওএস` | Packed `"id=value"` condition as `default_value_if`; default bytes from the OsString. |
| `default_value_ifs_os(&bodlano ami, cond: &lekha, value: &OsString) -> Arg` / `sorto_purbo_man_gulo_os` / `শর্ত_পূর্ব_মান_গুলো_ওএস` | Repeated-rule spelling of `default_value_if_os`. |
| `purbo_man_os(&bodlano ami, v: &OsString) -> Arg` / `পূর্ব_মান_ওএস` | Banglish/Bangla aliases of `default_value_os`. |
| `purbo_man_gulo_os(&bodlano ami, vals: &vektor<songkhya>) -> Arg` / `পূর্ব_মান_গুলো_ওএস` | Banglish/Bangla aliases of `default_values_os`. |

### Styles

Slot getters copy the slot's ANSI SGR code to `out` and
return whether the slot is styled (upstream returns
`&Style`; the Pirbaba spelling is the code string).
Defaults match upstream: header/usage `1;4`, literal `1`,
error `1;31`, valid `32`, invalid `33`, placeholder/
context/context_value empty.

| Method | Semantics |
|---|---|
| `Styles::plain() -> Styles` / `shada_mata` / `সাদামাটা` | Every slot empty. |
| `Styles::styled() -> Styles` / `rongin` / `রঙিন` | The clap defaults, same as `notun`/`new`. |
| `get_header(&ami, out: &bodlano nijlekha) -> bul` / `shironam_nao` | Header slot code. |
| `get_usage(&ami, out: &bodlano nijlekha) -> bul` / `byabohar_nao` | Usage slot code. |
| `get_literal(&ami, out: &bodlano nijlekha) -> bul` / `akkhorik_nao` | Literal slot code. |
| `get_placeholder(&ami, out: &bodlano nijlekha) -> bul` / `jaiga_dhari_nao` | Placeholder slot code. |
| `get_error(&ami, out: &bodlano nijlekha) -> bul` / `bhul_rong_nao` | Error slot code. |
| `get_valid(&ami, out: &bodlano nijlekha) -> bul` / `thik_rong_nao` | Valid slot code. |
| `get_invalid(&ami, out: &bodlano nijlekha) -> bul` / `oboidho_rong_nao` | Invalid slot code. |
| `get_context(&ami, out: &bodlano nijlekha) -> bul` / `prosongo_nao` | Context slot code. |
| `get_context_value(&ami, out: &bodlano nijlekha) -> bul` / `prosongo_man_nao` | Context-value slot code. |

## Step 24 additions (API/docs completeness audit, worker D)

Oracle-measured against clap 4.6.10 (upstream source +
scratch probe) before implementing; in-binary assertions
in `tests/cases` (`s24 ...` labels, 45 new). Callback
shapes follow Step 23 (CL5 handle word in/out, `0` =
keep, same word = mutated in place, other word =
replace; `clap_command_handle` / `adesh_handle_nao` /
`আদেশ_হ্যান্ডেল_নাও` turn a word back into a Command).

### Command

| Method | Semantics |
|---|---|
| `mut_subcommand(name, f)` / `upo_adesh_bodlao` / `উপ_আদেশ_বদলাও` | Mutate one subcommand by name; moves to end (upstream remove+push). Unknown name no-op (upstream panics; documented deviation). |
| `mut_subcommands(f)` / `sob_upo_adesh_bodlao` / `সব_উপ_আদেশ_বদলাও` | Apply `f` to every subcommand, order preserved. |
| `override_help(v)` / `sahajjo_bodli` / `সাহায্য_বদলি` | Replaces generated help, short and long; trim + final newline (empty renders as one newline). |
| `display_name(v)` / `dekhanor_nam` / `দেখানোর_নাম` | Version/template `{name}` override; usage keeps bin/name; subcommands inherit `<display>-<sub>` chain. `get_display_name` prefers it. |
| `subcommand_negates_reqs(v)` / `upo_adesh_abosshok_batil`, `is_subcommand_negates_reqs_set()` / `upo_adesh_abosshok_batil_ache` / `উপ_আদেশ_আবশ্যক_বাতিল_আছে` | Present subcommand negates this command's required set (also implied by `args_conflicts_with_subcommands`, reflected in the getter). |
| `help_expected(v)` / `sahajjo_asha` / `সাহায্য_আশা`, `is_help_expected_set()` / `sahajjo_asha_ache` / `সাহায্য_আশা_আছে` | Global: every arg needs `help`/`long_help`, else debug-assert error (exit 101) listing missing ids; propagates to subcommands. |
| `defer(f)` / `pore_banao` / `পরে_বানাও` | Delay definition until first build/parse/render of this command (not when a parent lists it); applied once. |
| `dont_collapse_args_in_usage(v)` / `babohar_jukti_guchhao_na` / `ব্যবহার_যুক্তি_গুছাও_না`, `is_dont_collapse_args_in_usage_set()` / `babohar_jukti_guchhao_na_ache` / `ব্যবহার_যুক্তি_গুছাও_না_আছে` | Deprecated upstream no-op; getter always true. |
| `external_subcommand_value_parser(&vp)` / `bairer_upo_man_jachai` / `বাইরের_উপ_মান_যাচাই`, `get_external_subcommand_value_parser_kind()` / `bairer_upo_man_jachai_nao` / `বাইরের_উপ_মান_যাচাই_নাও` | Implies `allow_external_subcommands`; each raw arg validated by parser kind (error name `'...'`); getter -1 = unset. |
| `next_line_help(v)` / `porer_line_sahajjo` / `পরের_লাইন_সাহায্য`, `is_next_line_help_set()` / `porer_line_sahajjo_ache` / `পরের_লাইন_সাহায্য_আছে` | Global next-line help (Commands/Arguments/Options), propagates. |
| `hide_possible_values(v)` / `sombhobbo_man_lukao` / `সম্ভাব্য_মান_লুকাও` | Global hide of possible-values suffix/block, propagates. |
| `aliases(vals)` / `onno_nam_gulo` / `অন্য_নামগুলো`, `visible_aliases(vals)` / `dekha_onno_nam_gulo` / `দেখা_অন্য_নামগুলো` | Bulk aliases. |
| `groups(list)` / `dol_gulo` / `দলগুলো`, `subcommands(list)` / `upo_adesh_gulo` / `উপ_আদেশগুলো` | Bulk registration (`vektor<ArgGroup>` / `vektor<Command>`). |
| `name(v)` / `nam_bodlao` / `নাম_বদলাও` | Rename. |
| `write_help(out)` / `sahajjo_lekho` / `সাহায্য_লেখো`, `write_long_help(out)` / `lomba_sahajjo_lekho` / `লম্বা_সাহায্য_লেখো` | Append help to `out` (upstream `io::Write` spelling). |
| `find_subcommand_mut(name)` / `upo_adesh_khujo_bodlano` / `উপ_আদেশ_খুঁজো_বদলানো` | Shared-handle form of `find_subcommand`. |
| `allow_hyphen_values(v)` / `hyphen_man_sob` / `হাইফেন_মান_সব`, `is_allow_hyphen_values_set()` / `hyphen_man_sob_ache` / `হাইফেন_মান_সব_আছে` | Deprecated command form: applies to every takes-value arg at build/parse/render. |
| `trailing_var_arg(v)` / `shesh_man_gulo` / `শেষ_মানগুলো` | Deprecated command form: applies to highest-index positional at build/parse/render. |
| `error(kind, message)` / `bhul_banao` / `ভুল_বানাও` | Formatted `ClapError` for this command (usage + help tail; display kinds exit 0/stdout, others 2/stderr). |
| `get_opts_count()` / `get_opt_at(idx)`, `get_positionals_count()` / `get_positional_at(idx)` | `get_opts`/`get_positionals` count+at spelling (Arg handle, `st` 0 past end). |
| `get_arg_conflicts_with_count(&arg)` / `get_arg_conflicts_with_at(&arg, idx)` | Direct conflicts resolved to registered args. |
| `get_visible_aliases_count()` / `get_visible_alias_at(idx, out)` | Visible-alias count+at. |
| `is_allow_external_subcommands_set()`, `is_arg_required_else_help_set()`, `is_args_conflicts_with_subcommands_set()`, `is_args_override_self()`, `is_disable_help_flag_set()`, `is_disable_help_subcommand_set()`, `is_disable_version_flag_set()` (true when no version, as upstream), `is_multicall_set()`, `is_no_binary_name_set()`, `is_propagate_version_set()`, `is_subcommand_required_set()`, `is_trailing_var_arg_set()` | Introspection getters. |

### Arg

| Method | Semantics |
|---|---|
| `aliases(vals)` / `onno_nam_gulo` / `অন্য_নামগুলো`, `visible_aliases(vals)` / `dekha_onno_nam_gulo` / `দেখা_অন্য_নামগুলো` | Bulk aliases. |
| `short_alias(v)` / `chhoto_onno_nam` / `ছোট_অন্য_নাম`, `visible_short_alias(v)` / `dekha_chhoto_onno_nam` / `দেখা_ছোট_অন্য_নাম`, `short_aliases(vals)` / `chhoto_onno_nam_gulo` / `ছোট_অন্য_নামগুলো`, `visible_short_aliases(vals)` / `dekha_chhoto_onno_nam_gulo` / `দেখা_ছোট_অন্য_নামগুলো` | Method forms of the Step 6 free functions. |
| `value_names(vals)` / `maner_nam_gulo` / `মানের_নামগুলো`, `get_value_names_count()` / `maner_nam_sonkha` / `মানের_নাম_সংখ্যা`, `get_value_name_at(idx, out)` / `maner_nam_at` / `মানের_নাম_এ` | Per-value names: `<K> <V>`, overflow `<K> <V>...`, single name repeats; `value_name` sets a one-element list. |
| `default_values_if(cond, vals)` / `sorto_purbo_man_gulo` / `শর্ত_পূর্ব_মানগুলো`, `default_values_ifs(cond, vals)` / `sorto_purbo_man_gulo_abar` / `শর্ত_পূর্ব_মানগুলো_আবার` | Packed `"id=value"` condition (CL14); first hit wins. Mixed singular/plural rule order is PARTIAL (singular checked first; upstream interleaves). |
| `raw(v)` / `kacha_man` / `কাঁচা_মান` | `num_args(1..)` if unset + `allow_hyphen_values(v)` + `last(v)`. |
| `number_of_values(n)` / `maner_sonkha_bosao` / `মানের_সংখ্যা_বসাও` | Deprecated alias of `num_args(n)`. |
| `group(id)` / `dole_dao` / `দলে_দাও`, `groups(ids)` / `dol_gulote_dao` / `দলগুলোতে_দাও` | Group membership; groups materialise at build/parse/render (explicit group reused, declaration order). |
| `id(v)` / `id_bodlao` / `আইডি_বদলাও` | Rename. |
| `get_value_parser_kind()` / `man_jachai_dhoron_nao` / `মান_যাচাই_ধরন_নাও` | `CLAP_PARSER_*` kind word. |
| `get_visible_aliases_count()` / `get_visible_alias_at(idx, out)` | Visible-alias count+at. |
| `is_allow_hyphen_values_set()`, `is_exclusive_set()`, `is_global_set()`, `is_hide_default_value_set()`, `is_hide_env_set()`, `is_hide_env_values_set()`, `is_hide_possible_values_set()`, `is_ignore_case_set()`, `is_last_set()`, `is_next_line_help_set()`, `is_require_equals_set()`, `is_trailing_var_arg_set()` | Introspection getters. |

### ArgGroup / ArgMatches / ValueParser

| Method | Semantics |
|---|---|
| ArgGroup `arg(id)` / `jukti` / `যুক্তি`, `id(v)` / `id_bodlao` / `আইডি_বদলাও`, `conflicts_with_all(ids)` / `birodh_sob` / `বিরোধ_সব`, `requires_all(ids)` / `dorkar_sob` / `দরকার_সব` | Builder completion. |
| ArgMatches `try_contains_id(id)` / `ache_ki_chesta` / `আছে_কি_চেষ্টা` | 1 present, 0 known-but-absent, -1 unknown id (upstream `Result<bool, MatchesError>`). |
| ArgMatches `get_raw_count(id)` / `kacha_sonkha` / `কাঁচা_সংখ্যা`, `get_raw_at(id, idx, out)` / `kacha_at` / `কাঁচা_এ` | Raw values count+at (byte-exact storage). |
| `ValueParser::bool_parser()` / `bul_dhoron` / `বুল_ধরন`, `ValueParser::string_parser()` / `lekha_dhoron` / `লেখা_ধরন` | Exact upstream `::bool`/`::string` are reserved words in Pirbaba 0.13.1 (probed compile error) — `_parser` suffix spelling. |
| `ValueParser::os_string()` / `os_lekha_dhoron` / `ওএস_লেখা_ধরন`, `ValueParser::path_buf()` / `poth_dhoron` / `পথ_ধরন`, `ValueParser::possible_values(vals)` / `sombhobbo_man_gulo` / `সম্ভাব্য_মানগুলো`, `type_id()` / `dhoron_id` / `ধরন_আইডি` | Constructors; `type_id` returns the `CLAP_PARSER_*` kind. |

## Step 25 additions (MISSING-21 API, worker A)

The 21 shapes the Step 24 audit counted MISSING: ArgMatches
`try_*` (7), Error context/format (8), PossibleValue handle
(6, plus its 4 PARTIAL construction shapes). Semantics
probed against real clap_builder 4.6.10 (debug + release)
before implementing; see docs/PARITY.md Step 25 for the
audit movement and deviations. Bangla vec-param forms are
absent (the `ভেক্টর<নিজলেখা>` type is distinct from
`vektor<nijlekha>`, the existing vec-out convention).

### ArgMatches `try_*`

Tri-state codes, the existing `try_get_one` spelling of
upstream `Result<_, MatchesError>`: -1 unknown id (upstream
debug-build `UnknownArgument`; release builds return
`Ok(None/false)` — documented divergence), 0 known-but-
absent, otherwise the count / 1.

| Method | Semantics |
|---|---|
| `ArgMatches::try_clear_id(&bodlano ami, id: &lekha) -> songkhya` | 1 values present and cleared, 0 known absent, -1 unknown. Clearing a group id drops only group entries; members stay. |
| `ArgMatches::id_muchho_chesta` / `আইডি_মুছো_চেষ্টা` | Banglish/Bangla aliases of `try_clear_id`. |
| `ArgMatches::try_get_occurrences(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Flattened values copied to `out`; value count, -1 unknown. |
| `ArgMatches::ghotona_nao_chesta` | Banglish alias of `try_get_occurrences`. |
| `ArgMatches::try_get_occurrences_count(&ami, id: &lekha) -> songkhya` | Occurrence count, -1 unknown, 0 absent (present valueless occurrence counts 1). Structure via `get_occurrence_count/at`. |
| `ArgMatches::ghotona_sonkha_chesta` / `ঘটনা_সংখ্যা_চেষ্টা` | Banglish/Bangla aliases of `try_get_occurrences_count`. |
| `ArgMatches::try_get_raw(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Raw (OsString) values as bytes into `out`; count, -1 unknown. Typed values read back as their raw spelling. |
| `ArgMatches::kacha_nao_chesta` | Banglish alias of `try_get_raw`. |
| `ArgMatches::try_get_raw_occurrences(&ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Flattened raw values; count, -1 unknown. |
| `ArgMatches::kacha_ghotona_nao_chesta` | Banglish alias of `try_get_raw_occurrences`. |
| `ArgMatches::try_get_raw_occurrences_count(&ami, id: &lekha) -> songkhya` | Raw occurrence count, -1 unknown, 0 absent. |
| `ArgMatches::kacha_ghotona_sonkha_chesta` / `কাঁচা_ঘটনা_সংখ্যা_চেষ্টা` | Banglish/Bangla aliases of `try_get_raw_occurrences_count`. |
| `ArgMatches::try_remove_one(&bodlano ami, id: &lekha, out: &bodlano nijlekha) -> songkhya` | 1 removed (last value to `out`), 0 absent, -1 unknown. |
| `ArgMatches::ekta_sorao_chesta` / `একটা_সরাও_চেষ্টা` | Banglish/Bangla aliases of `try_remove_one`. |
| `ArgMatches::try_remove_many(&bodlano ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Values to `out` and removed; count, -1 unknown, 0 absent (present valueless also 0). |
| `ArgMatches::onek_sorao_chesta` | Banglish alias of `try_remove_many`. |
| `ArgMatches::try_remove_occurrences(&bodlano ami, id: &lekha, out: &bodlano vektor<nijlekha>) -> songkhya` | Flattened values to `out`, entries removed; occurrence count, -1 unknown, 0 absent. |
| `ArgMatches::ghotona_sorao_chesta` | Banglish alias of `try_remove_occurrences`. |
| `ArgMatches::try_remove_one_i64(&bodlano ami, id: &lekha, out: &bodlano songkhya) -> songkhya` | Typed `try_remove_one`: 1 removed, 0 absent, -1 unknown, -2 downcast (values kept on downcast). |
| `ArgMatches::try_remove_one_u64` | u64 form of `try_remove_one_i64`. |
| `ArgMatches::try_remove_one_f64` | f64 form (`out: &bodlano doshomik64`). |
| `ArgMatches::try_remove_one_bool` | bool form (`out: &bodlano bul`). |
| `ArgMatches::try_remove_one_os` | OsString form (`out: &bodlano OsString`). |

### ClapError context / format

Context kinds are `CLAP_CTX_*` words (17, upstream
`ContextKind` order), value types `CLAP_CTXVAL_*`
(None/Bool/String/Strings/Styled/Styleds/Number),
formatters `CLAP_FORMATTER_RICH`/`CLAP_FORMATTER_KIND`.
User-built errors (`new`/`raw`) render from context/raw
exactly as upstream Rich/Kind formatters (plain text).
Parse errors keep their preformatted message until context
or formatter is mutated, then re-render from context as
upstream; their context starts empty here (upstream also
populates it during parsing — PARTIAL residue).

| Method | Semantics |
|---|---|
| `ClapError::new(kind: songkhya) -> ClapError` | Upstream `Error::new`: context-driven, no message/help flag until `with_cmd`. |
| `ClapError::notun` / `নতুন` | Banglish/Bangla aliases of `new`. |
| `ClapError::raw(kind: songkhya, message: &lekha) -> ClapError` | Upstream `Error::raw`: renders `error: <message>` (no trailing newline) until `format`. |
| `ClapError::kacha_bhul` / `কাঁচা_ভুল` | Banglish/Bangla aliases of `raw`. |
| `ClapError::with_cmd(&bodlano ami, cmd: &Command) -> ClapError` | Adopt the command's help flag (`--help`, user help arg, or `help` subcommand). |
| `ClapError::adesh_diye` / `আদেশ_দিয়ে` | Banglish/Bangla aliases of `with_cmd`. |
| `ClapError::format(&bodlano ami, cmd: &bodlano Command) -> ClapError` | Raw message gains usage + help tail; other errors only adopt cmd formatting. |
| `ClapError::sajao` / `সাজাও` | Banglish/Bangla aliases of `format`. |
| `ClapError::apply(&bodlano ami, formatter: songkhya) -> ClapError` | Upstream `apply::<EF>` as a formatter word (custom formatters have no Pirbaba spelling). |
| `ClapError::lagao` / `লাগাও` | Banglish/Bangla aliases of `apply`. |
| `ClapError::apply_kind(&bodlano ami) -> ClapError` | `apply(CLAP_FORMATTER_KIND)`: renders `error: <kind as_str>` (raw message still wins). |
| `ClapError::dhoron_lagao` / `ধরন_লাগাও` | Banglish/Bangla aliases of `apply_kind`. |
| `ClapError::apply_rich(&bodlano ami) -> ClapError` | `apply(CLAP_FORMATTER_RICH)` (the default). |
| `ClapError::somriddho_lagao` / `সমৃদ্ধ_লাগাও` | Banglish/Bangla aliases of `apply_rich`. |
| `ClapError::render(&ami, out: &bodlano nijlekha) -> bul` | Upstream `render()` as plain text into `out` (same as `message`). |
| `ClapError::sajiye_nao` / `সাজিয়ে_নাও` | Banglish/Bangla aliases of `render`. |
| `ClapError::context_count(&ami) -> songkhya` | Number of context entries (insertion order). |
| `ClapError::prosongo_sonkha` / `প্রসঙ্গ_সংখ্যা` | Banglish/Bangla aliases of `context_count`. |
| `ClapError::context_at(&ami, idx: songkhya, out_kind: &bodlano songkhya, out_val: &bodlano nijlekha) -> songkhya` | Value type or -1; kind word + Display form to out-params. |
| `ClapError::prosongo_e` / `প্রসঙ্গ_এ` | Banglish/Bangla aliases of `context_at`. |
| `ClapError::get(&ami, kind: songkhya, out: &bodlano nijlekha) -> songkhya` | Upstream `get(kind)`: value type or -1 absent; Display form into `out`. |
| `ClapError::prosongo_nao` / `প্রসঙ্গ_নাও` | Banglish/Bangla aliases of `get`. |
| `ClapError::get_strings(&ami, kind: songkhya, out: &bodlano vektor<nijlekha>) -> songkhya` | List-typed context into `out`: count, -1 absent, -2 not a list. |
| `ClapError::prosongo_lekha_gulo` | Banglish alias of `get_strings`. |
| `ClapError::get_number(&ami, kind: songkhya, out: &bodlano songkhya) -> bul` | Number-typed context into `out`. |
| `ClapError::prosongo_sonkha_nao` / `প্রসঙ্গ_সংখ্যা_নাও` | Banglish/Bangla aliases of `get_number`. |
| `ClapError::insert_string(&bodlano ami, kind: songkhya, value: &lekha, old_out: &bodlano nijlekha) -> songkhya` | Upstream `insert`: old value type or -1, old Display form into `old_out`; replacing keeps position. |
| `ClapError::prosongo_boshao_lekha` / `প্রসঙ্গ_বসাও_লেখা` | Banglish/Bangla aliases of `insert_string`. |
| `ClapError::insert_strings(&bodlano ami, kind: songkhya, values: &vektor<nijlekha>, old_out: &bodlano nijlekha) -> songkhya` | Strings-typed insert. |
| `ClapError::prosongo_boshao_lekha_gulo` | Banglish alias of `insert_strings`. |
| `ClapError::insert_number(&bodlano ami, kind: songkhya, value: songkhya, old_out: &bodlano nijlekha) -> songkhya` | Number-typed insert. |
| `ClapError::prosongo_boshao_sonkha` / `প্রসঙ্গ_বসাও_সংখ্যা` | Banglish/Bangla aliases of `insert_number`. |
| `ClapError::insert_bool(&bodlano ami, kind: songkhya, value: bul, old_out: &bodlano nijlekha) -> songkhya` | Bool-typed insert. |
| `ClapError::prosongo_boshao_bul` / `প্রসঙ্গ_বসাও_বুল` | Banglish/Bangla aliases of `insert_bool`. |
| `ClapError::insert_none(&bodlano ami, kind: songkhya, old_out: &bodlano nijlekha) -> songkhya` | None-typed insert. |
| `ClapError::prosongo_boshao_kichu_na` / `প্রসঙ্গ_বসাও_কিছু_না` | Banglish/Bangla aliases of `insert_none`. |
| `ClapError::insert_styled(&bodlano ami, kind: songkhya, value: &lekha, old_out: &bodlano nijlekha) -> songkhya` | StyledStr-typed insert (Usage renders only from this type; plain text carried). |
| `ClapError::prosongo_boshao_sajano` / `প্রসঙ্গ_বসাও_সাজানো` | Banglish/Bangla aliases of `insert_styled`. |
| `ClapError::insert_styleds(&bodlano ami, kind: songkhya, values: &vektor<nijlekha>, old_out: &bodlano nijlekha) -> songkhya` | StyledStrs-typed insert (Suggested tips). |
| `ClapError::prosongo_boshao_sajano_gulo` | Banglish alias of `insert_styleds`. |
| `ClapError::remove(&bodlano ami, kind: songkhya, old_out: &bodlano nijlekha) -> songkhya` | Upstream `remove(kind)`: old value type or -1. |
| `ClapError::prosongo_sorao` / `প্রসঙ্গ_সরাও` | Banglish/Bangla aliases of `remove`. |
| `clap_context_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul` | `ContextKind::as_str`; false for Usage/Custom. |
| `prosongo_dhoron_nam` / `প্রসঙ্গ_ধরন_নাম` | Banglish/Bangla aliases of `clap_context_kind_name`. |
| `clap_error_kind_name(kind: songkhya, out: &bodlano nijlekha) -> bul` | `ErrorKind::as_str`; false for help/version/io/format kinds. |
| `bhul_dhoron_nam` / `ভুল_ধরন_নাম` | Banglish/Bangla aliases of `clap_error_kind_name`. |

### PossibleValue

| Method | Semantics |
|---|---|
| `PossibleValue::new(name: &lekha) -> PossibleValue` | Upstream `PossibleValue::new`. |
| `PossibleValue::notun` / `নতুন` | Banglish/Bangla aliases of `new`. |
| `possible_value_notun(name: &lekha) -> PossibleValue` | Free-function constructor. |
| `PossibleValue::help(&bodlano ami, help: &lekha) -> PossibleValue` | Set help text (`help("")` is a real help). |
| `PossibleValue::sahajjo` / `সাহায্য` | Banglish/Bangla aliases of `help`. |
| `PossibleValue::help_reset(&bodlano ami) -> PossibleValue` | Upstream `help(None)`: clear help. |
| `PossibleValue::sahajjo_muchho` / `সাহায্য_মুছো` | Banglish/Bangla aliases of `help_reset`. |
| `PossibleValue::hide(&bodlano ami, v: bul) -> PossibleValue` | Hide from help/completions. |
| `PossibleValue::lukao` / `লুকাও` | Banglish/Bangla aliases of `hide`. |
| `PossibleValue::alias(&bodlano ami, alias: &lekha) -> PossibleValue` | Add a hidden alias. |
| `PossibleValue::uponam` / `উপনাম` | Banglish/Bangla aliases of `alias`. |
| `PossibleValue::alias_reset(&bodlano ami) -> PossibleValue` | Upstream `alias(None)`: clear every alias. |
| `PossibleValue::uponam_muchho` / `উপনাম_মুছো` | Banglish/Bangla aliases of `alias_reset`. |
| `PossibleValue::aliases(&bodlano ami, names: &vektor<nijlekha>) -> PossibleValue` | Append every name as a hidden alias. |
| `PossibleValue::uponam_gulo` | Banglish alias of `aliases`. |
| `PossibleValue::get_name(&ami, out: &bodlano nijlekha) -> bul` | Name into `out`. |
| `PossibleValue::nam_nao` / `নাম_নাও` | Banglish/Bangla aliases of `get_name`. |
| `PossibleValue::get_help(&ami, out: &bodlano nijlekha) -> bul` | Help into `out`; false when unset. |
| `PossibleValue::sahajjo_nao` / `সাহায্য_নাও` | Banglish/Bangla aliases of `get_help`. |
| `PossibleValue::is_hide_set(&ami) -> bul` | Whether `hide` is set. |
| `PossibleValue::lukano_ache` / `লুকানো_আছে` | Banglish/Bangla aliases of `is_hide_set`. |
| `PossibleValue::get_name_and_aliases_count(&ami) -> songkhya` | 1 + alias count (index 0 is the name). |
| `PossibleValue::nam_uponam_sonkha` / `নাম_উপনাম_সংখ্যা` | Banglish/Bangla aliases of `get_name_and_aliases_count`. |
| `PossibleValue::get_name_and_aliases_at(&ami, idx: songkhya, out: &bodlano nijlekha) -> bul` | Name/alias at `idx` into `out`. |
| `PossibleValue::nam_uponam_e` / `নাম_উপনাম_এ` | Banglish/Bangla aliases of `get_name_and_aliases_at`. |
| `PossibleValue::matches(&ami, value: &lekha, ignore_case: bul) -> bul` | Name or any alias equals `value` (ASCII fold when `ignore_case`). |
| `PossibleValue::mile_ki` / `মেলে_কি` | Banglish/Bangla aliases of `matches`. |
| `Arg::possible_value_handle(&bodlano ami, pv: &PossibleValue) -> Arg` | Attach a handle (upstream `value_parser([PossibleValue…])`): name/help/hide/aliases copy into arg storage. |
| `Arg::sombhobbo_man_handle` / `সম্ভাব্য_মান_হ্যান্ডেল` | Banglish/Bangla aliases of `possible_value_handle`. |
| `Arg::get_possible_value_handle(&ami, idx: songkhya) -> PossibleValue` | Possible value `idx` as a handle; `st` 0 when out of range. |
| `Arg::sombhobbo_man_handle_nao` / `সম্ভাব্য_মান_হ্যান্ডেল_নাও` | Banglish/Bangla aliases of `get_possible_value_handle`. |

## Localization (Step 7 G, opt-in)

Upstream clap has no i18n; pirbaba-clap adds opt-in template
localization. Default English is byte-identical to upstream.

| Function | Semantics |
|---|---|
| `clap_set_locale(cmd: &bodlano Command, locale: songkhya) -> songkhya` | Set this command's render locale: `CLAP_LOCALE_ENGLISH` (0, default), `CLAP_LOCALE_BANGLA` (1), `CLAP_LOCALE_BANGLISH` (2); `-1` clears back to inherit. Subcommands inherit the nearest set ancestor at render/parse time unless set themselves — an explicit English on a subcommand overrides a Bangla/Banglish root. Locale is per-Command state (Step 12, no global), so separate Commands render concurrently in different locales without bleeding. Returns the locale. |
| `clap_get_locale(cmd: &Command) -> songkhya` | Effective locale for this command: own setting, else inherited from the nearest set ancestor, else 0 (English). |
| `clap_bhasha_bosao(cmd: &bodlano Command, locale: songkhya) -> songkhya` | Banglish alias of `clap_set_locale`. Constants: `bhasha_ingreji`/`bhasha_bangla`/`bhasha_banglish`. |

Help headings (Usage/Commands/Arguments/Options, Print
help/version, [default:]/[possible values:]) and the main error
templates (error:, unexpected argument, unrecognized
subcommand, required-not-provided, invalid value, similar-arg
tip, try-'--help' footer) are translated. User-supplied text
(about/help strings, values) is not translated; a user string
containing a template phrase verbatim will be translated too
(documented caveat). Colour styling of the `error:`/`Usage:`
prefixes applies to the English forms only.

| `clap_vec_str_copy(v: &vektor<nijlekha>, i: songkhya, out: &bodlano nijlekha) -> bul` | Copy element `i` without disturbing the vec (Pirbaba 0.12 `vektor_nao_dhar` moves out). |
| `clap_vec_word_copy(v: &vektor<songkhya>, i: songkhya, out: &bodlano songkhya) -> bul` | Word-element version of the above. |

| `get_value_enum_string(id, out: &bodlano String) -> bul` | Canonical variant name into a String (Step 7). |

## Arena reset for re-parsers (Step 11, opt-in)

Long-running processes that parse in a loop leak per parse by
default (nothing is reclaimed). The arena bounds that: build
the `Command` first, then `clap_arena_begin()` once and
`clap_arena_reset()` after each parse (copy out any values you
keep first). All clap-owned storage for the epoch (matches,
errors, tokens, scratch) bump-allocates in retained 64 KiB
chunks that reset rewinds for reuse. Handles allocated inside
an epoch — `ArgMatches`, `ClapError`, a `Command` built inside,
builder mutations of a pre-existing handle — are invalid after
reset/end and must not be read (use-after-reset is undefined,
like reading a freed handle). A `Command` built before
`begin` survives every reset. Caller-owned `nijlekha`/`vektor`
out-params are std allocations outside the arena
(`nijlekha_mukto` as usual). One process-global arena:
while it is on, every clap call must be serialized with
every other (see thread-safety at the top); concurrent
parses of separate Commands require the arena off. Chunks
are retained
at the epoch's peak footprint, not returned to the OS.

| Function | Semantics |
|---|---|
| `clap_arena_begin() -> songkhya` | Start an epoch. 1 if newly begun, 0 if already on (nested begin is a no-op). |
| `clap_arena_reset() -> songkhya` | Rewind the epoch; arena stays on for the next parse. 0, or -1 if off. Fresh/double reset is a harmless no-op. |
| `clap_arena_end() -> songkhya` | Rewind and switch off (later allocations are plain `boraddo` again). 0, or -1 if already off. |
| `clap_arena_used() -> songkhya` | Bytes bump-allocated in the current epoch (0 after begin/reset/end and when off). |
| `clap_arena_shuru() -> songkhya` | Banglish alias of `clap_arena_begin`. |
| `clap_arena_khali() -> songkhya` | Banglish alias of `clap_arena_reset`. |
| `clap_arena_shesh() -> songkhya` | Banglish alias of `clap_arena_end`. |
| `clap_arena_byabohrito() -> songkhya` | Banglish alias of `clap_arena_used`. |
| `ক্ল্যাপ_অ্যারেনা_শুরু() -> সংখ্যা` | Bangla alias of `clap_arena_begin`. |
| `ক্ল্যাপ_অ্যারেনা_খালি() -> সংখ্যা` | Bangla alias of `clap_arena_reset`. |
| `ক্ল্যাপ_অ্যারেনা_শেষ() -> সংখ্যা` | Bangla alias of `clap_arena_end`. |

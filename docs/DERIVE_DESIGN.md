# Derive design — pirbaba-clap

Status: Step 2 design + working codegen prototype.
Upstream reference: clap 4.6.10 `clap_derive`
(`#[derive(Parser)]`, `#[derive(Args)]`, `#[derive(Subcommand)]`,
`#[derive(ValueEnum)]`). No upstream source was copied; this is a
behaviour/API-shape evaluation for Pirbaba.

## The question

Can Pirbaba offer clap's derive API — annotate a struct, get a
parser — and if not natively, what is the honest equivalent?

## Options evaluated

### 1. Compiler attribute / derive support (native)

Pirbaba's keyword table includes a derive word
(`udbhuto` / `derive`), but on released Pirbaba 0.11.0 there is no
usable user-facing derive/attribute macro system: no proc-macro
crate model, no attribute grammar a library can hook, and no
reflection over struct fields a library could consume at compile
time. A library therefore cannot implement
`#[derive(Parser)]`-equivalent behaviour from inside Pirbaba
today. This is a compiler feature, not a library feature.

Exact compiler asks (also logged in
[docs/PIRBABA_PROBLEMS.md](PIRBABA_PROBLEMS.md)):

- An attribute syntax on structs/fields that a library or the
  compiler can read, with 1:1:1 spellings.
- Either (a) compiler-known derives that expand to builder calls,
  or (b) a proc-macro-like expansion step a package can ship.
- Field reflection (name, type, doc comment) available to that
  expansion, so `help` can come from doc comments like clap.

Until one of those exists, native derive is **not faked** here.

### 2. External codegen tool: schema → builder code (chosen)

A declarative schema file is the source of truth; a generator
emits ordinary Pirbaba builder code plus typed getter helpers.
The generated code is checked in, readable, and compiled by the
normal package build — no compiler change needed.

Shipped in Step 2:

- `tools/pirbaba-clap-derive.py` — schema (TOML-subset) →
  `.prr` builder code.
- `examples/derive/schema.toml` — command name/version/about,
  typed args (`string`, `i64` with `min`/`max`, `bool` flag),
  required/default/help, and a subcommand with a positional.
- `examples/derive/generated.prr` — generated
  `build_greet_command()` + typed getters
  (`greet_name`, `greet_name_string`, `greet_count`,
  `greet_debug`, `greet_add_file`, …).
- `examples/derive/main.prr` — consumes the generated code.
- CI regenerates from the schema and byte-compares against the
  checked-in file (drift check), then builds and runs the demo,
  including the ranged-i64 error path.

Limits, honestly: the schema is a second source of truth beside
the program; the generator is Python, not Pirbaba (a Pirbaba port
is future work, and would itself dogfood the library); schema
coverage is a subset (no groups/conflicts/env/aliases yet); the
generated getters are functions, not a typed struct like clap's
`Parser` derive produces, because Pirbaba has no way to generate
a struct type from a schema the consumer also names — actually
it could emit a struct, but field access ergonomics and the
three owned-string types make the getter-function form the
pragmatic Step 2 shape.

### 3. Declarative DSL compiled by a build step

Same as option 2 with a Pirbaba-flavoured DSL instead of TOML.
Rejected for Step 2: it invents a new syntax users must learn,
while TOML is already Pirbaba's package-manifest language. If a
build-step hook lands in the package manager, the schema could
move into `pirbaba.toml` and generation could run automatically
on `pirbaba build`; today it is an explicit command.

### 4. Comptime / reflection in the language

If Pirbaba gains comptime evaluation or type reflection, a
library-level `derive_parser::<MyStruct>()` becomes possible
without proc-macros. No such facility is available to libraries
on released 0.11.0, so this is a watch item, not a plan.

## Recommendation

Ship and grow option 2 (schema codegen) now; keep option 1 as
the named compiler ask. When the compiler gains attributes +
expansion, the schema fields map 1:1 onto derive attributes
(`long`, `short`, `help`, `default`, `value_parser` range,
`required`), so user schemas migrate mechanically. Do not claim
derive parity until a struct-annotated program compiles without
a schema file.

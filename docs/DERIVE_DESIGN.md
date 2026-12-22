# Derive design — pirbaba-clap

Status: Step 10 — Pirbaba codegen tool + typed-struct form
with chunked structs past the 8-field cap, generated
completions/man/dynamic-completion helpers, strict schema
validation (typed values, duplicate keys, relation-target
checks), auto-long from the id, multi-value fields,
`_present` accessors for optional scalar fields,
shared/flatten arg groups (`[[shared]]` + `use_shared`),
and root/subcommand command-key parity. Full key reference:
[SCHEMA.md](SCHEMA.md). Native derive still blocked on CL20.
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

Shipped in Step 2 as a Python prototype; **Step 3 ported it to
Pirbaba** (`tools/derive/`, a `.prr` program using pirbaba-clap
for its own CLI, built and drift-checked in CI; Python removed):

- `tools/derive/main.prr` — schema (TOML-subset, validated:
  unknown keys/sections/types/actions are errors with line
  numbers) → `.prr` builder code + typed getters + typed
  struct form (`<Name>Args`, `*_args_new`, `*_from_matches`,
  `*_try_parse_from(argv, &mut out)`, `*_try_parse(&mut out)`,
  `*_parse()`). Wider schema: subcommands, groups,
  conflicts/requires, env, aliases, possible values,
  count/append/flag/set_false, defaults incl.
  `default_value_if`, help/about/version, typed
  string/i64/u64/f64/bool/bool_value/count.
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

Step 4 B shipped chunked structs: when flattened fields plus
`subcommand` exceed the compiler's 8-field struct cap (CL26),
fields are cut into sibling chunks of 8
(`<Name>ArgsChunk<K>`, root fields `chunk<K>` + `subcommand`,
at most 7 chunks = 56 flattened fields; beyond that the tool
errors clearly). Every schema, flat or chunked, gets
flattening accessors `<prefix>_args_<field>` getters and
`<prefix>_args_set_<field>` setters (deep-copying strings and
append vectors, CL25), so crossing the 8-field boundary does
not change caller code; `examples/derive/main.prr` consumes
the accessors. Reserved/colliding field names (`chunk0..6`,
`subcommand`, `*_present`, generated helper names) are schema
errors. CI covers drift, a 14-field chunked schema
build+run, a subcommand straddling a chunk boundary, and the
57-field/reserved-name error paths.

Step 5 B shipped derive depth: schema `default_os` /
`defaults_os` (emitted via `default_value_os` /
`clap_arg_default_value_os_add`), `type = "value_enum"` with
`variants = [...]` + `ignore_case` (canonical variant name in
the struct field), `type = "os_string"` / `"path_buf"`
(byte-string fields), a String-twin generated struct
(`<Name>ArgsEn` with English `String` fields,
`<prefix>_args_en_new()`, `<prefix>_args_to_en(&args, &mut en)`,
en getters; append fields stay `vektor<nijlekha>` where
`vektor<String>` would hit the CL25 shallow-copy hazard),
subcommand name constants/free functions, and wider schema
validation (value_enum without/empty variants, default +
default_os both set, min > max, duplicate field, ignore_case
without variants — exit 1, clear messages, CI-tested).
Native derive remains blocked: CL20 is not in a released
compiler (latest v0.11.0 at Step 5 ship), so it is not faked.

Step 6 shipped derive `rename_all`: a `type = "value_enum"` arg
may carry `rename_all = "<style>"` (`camelCase`, `kebab-case`,
`PascalCase`, `SCREAMING_SNAKE_CASE`, `snake_case`, `lower`,
`UPPER`, `verbatim`; spelling permissive, unknown styles such
as `screaming_kebab` are errors) and per-variant overlay
sections `[[arg.variant]]` / `[[subcommand.arg.variant]]`
parented to the most recent arg, with `name` (required, an
ident from `variants`), `rename`, `rename_all`, `alias` /
`aliases` / `visible_alias` / `visible_aliases`, `help` and
`hide`. The transform lives entirely in the derive tool (heck
0.5 segmentation; zero library changes), canonical precedence
is rename > overlay `rename_all` > arg `rename_all` > verbatim,
and absent `rename_all` the emitted names are verbatim exactly
as before. Overlay help/hide/alias lines are emitted keyed by
the canonical name, and default-family values (`default`,
`defaults`, `default_os`, `defaults_os`,
`default_missing_value`, the default side of
`default_value_if`, plus struct/twin init) may name a variant
by ident, canonical name or alias and are emitted canonical
(case-insensitively under `ignore_case`; env values are not
transformed). Validation rejects unknown styles, `rename_all`
or overlays on non-`value_enum` args, unknown/duplicate/missing
overlay names, `rename` + overlay `rename_all`, empty
rename/alias/canonical names, non-bool `hide`, post-transform
duplicate canonical names, alias collisions, non-ASCII
transformed idents, and defaults naming no variant.

Limits, honestly: the schema is a second source of truth beside
the program. The generated struct is `nijlekha`-canonical with
a `String` twin (CL1/CL12; `_string` getters remain), subcommand
fields are flattened (`add_present`, `add_file`) because
borrowing an owned field of a nested struct is rejected (CL23),
`try_parse` fills `&mut out` because `folafol<StructWithOwned
Fields, E>` is rejected (CL22), and chunking is a workaround
for CL26, not a fix — if a Pirbaba release lifts the cap, the
direct form can return behind the same accessors.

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

## Step 10: validation + completeness (direction B)

Silent-wrong schema holes closed, each with a shell test in
`scripts/run_tests.sh` (bad schema → error naming key/line,
exit nonzero, no output file):

- Typed values: schema values carry their kind
  (string/bool/int/list) plus line; `required = "yes"`,
  `num_args = "two"`, `default = 1`, plural list keys given a
  string, and empty lists are schema errors. Singular
  reference/alias keys accept a string or a list.
- Duplicate keys in a section error (was first-wins).
- Relation targets (`conflicts`, `requires`, `overrides_with`,
  `required_unless_present*`, `conflicts_with_all`,
  `requires_all`, group `args`/`conflicts`/`requires`,
  `default_value_if` condition ids) are validated against the
  owning command's arg/group ids at codegen (was a runtime
  debug-assert panic, exit 101). Group ids share the arg id
  namespace; collisions error.
- Combo validation: unknown `action`/`color`/`value_hint`/
  `value_parser`, action/type disagreement, `short` length,
  `long` shape, positional/long/short conflicts, `num_args`
  shape, numeric defaults that do not parse as the arg type,
  `required` + default, `exclusive` + `required`.
- Multi-value: `num_args > 1`, `num_args_max > 1`, unbounded
  `num_args_min`, `value_delimiter` and `trailing_var_arg`
  now generate `vektor<...>` fields + `get_many` accessors
  like `action = "append"` (was: scalar field silently
  dropping values). `num_args_min` + `num_args_max` emit one
  `num_args_range(min, max)`.
- `_present`: optional single-value fields of every type
  (string-like, numeric, `bool`, `bool_value`, `count`) get
  `<field>_present` field/accessor/getter, true only when
  supplied on the command line or via `env`
  (`value_source`, not `contains_id` — bool/count carry an
  implicit default entry). This also fixed `set_false`
  fields reading absent as `false`.
- Shared/flatten: `[[shared]]` + `[[shared.arg]]` /
  `[[shared.group]]` / `[[shared.arg.variant]]`, expanded
  physically into each command listing it in `use_shared`
  (shared first, then own args), so all validators and
  emitters see ordinary sections. Unknown/duplicate/unused
  shared groups error.
- Auto-long: `long` defaults to the kebab-case id, matching
  clap derive; `positional = true` / `no_long = true` /
  `index` / `last` / `trailing_var_arg` opt out. Breaking:
  implicit positionals and short-only args change shape.
- Subcommand key parity: root and `[[subcommand]]` accept
  the same command keys.
- Nested subcommands were unsupported at Step 10
  (`[[subcommand.subcommand]]` was a specific schema error);
  Step 11 below lifts that.
- `docs/SCHEMA.md` is the full key reference; unknown-key
  and unknown-section errors point at it.

Generated code remains free functions/accessors only; no
method-cap headroom is consumed.

## Step 11: nested subcommands

`parent = "<name>"` on a `[[subcommand]]` hangs it under
that subcommand instead of the root (name reference, the
`use_shared` precedent; forward references allowed, the
referenced name must be unique, depth at most 16). Full
reference: the Nested subcommands section of
[SCHEMA.md](SCHEMA.md).

How it fits the existing emitters: after shared expansion,
`resolve_nested` validates the tree (unknown / ambiguous
parent, cycles with the chain spelled out, depth, duplicate
names at the same level — errors name the key and line) and
rewrites the schema depth-first with real parent section
pointers, consuming the `parent` keys. Every emitter then
works off the parent pointers: the flattened prefix is the
sanitised ancestor path (`add_remote`), so fields, accessors,
ArgMatches getters, fill helpers, the twin struct and name
helpers extend by path with no per-level special cases. A
subcommand with children gains a `<path>_subcommand`
chosen-child name field beside `<path>_present`, mirroring
the root's trailing `subcommand`. Build emission and
`from_matches` recurse over the tree (chunked fill helpers
are per chunk × path; the chosen child name is compared from
a local, never borrowed two levels deep, CL23).

Compatibility: a schema without `parent` is copied verbatim
through resolution and generates byte-identical output to
Step 10 (drift-checked). The only behavioural change for
existing schemas is diagnostic: duplicate subcommand names
at the same level now error early with the definition line
instead of surfacing as a generated-field collision, and
`[[subcommand.subcommand]]` now points at `parent = "..."`.
Generated code remains free functions/accessors only; no
method-cap headroom is consumed.

## Step 14 remainder: external / multicall / Vec schema keys

The Step 13 residue — no `external_subcommand`/`multicall`
schema keys, Vec positional needing explicit
`action = "append"` — is closed. Full reference: the Vec
args, External subcommands and Multicall sections of
[SCHEMA.md](SCHEMA.md).

- `vec = true` is the derive `Vec<T>` field: it implies
  the append action (explicit `action = "append"` still
  accepted, any other action an error naming the `vec`
  key/line), a bare vec arg with no long/short is a
  positional (the auto-long does not claim it), a vec
  positional defaults to `num_args` 1.. (measured against
  clap derive, including `last = true`), and a vec option
  takes one value per occurrence. `type = "bool"`/`count`
  and `num_args = 0` are errors.
- `external_subcommand = true` (root or subcommand) emits
  `allow_external_subcommands(true)` and injects a
  synthetic capture arg after shared expansion and nested
  resolution: `external_args` / `<path>_external_args`
  (`vektor<nijlekha>`, raw args after the external name;
  the name is the `subcommand` / `<path>_subcommand`
  field, so together they are derive's
  `External(Vec<OsString>)`). The capture reuses the
  ordinary multi-value field/accessor/twin/chunk machinery
  but emits no builder arg, joins no implicit group, and
  cannot be a relation/group target; its getter/fill read
  the `""` values from the external subcommand matches.
  A user arg already named `external_args` in that command
  is an error naming the `external_subcommand` key/line.
- `multicall = true` (root or subcommand) emits
  `multicall(true)`; the applet name lands in the
  `subcommand` field as usual. Args on the multicall
  command itself (upstream debug-asserts), no subcommand
  to dispatch to, and `subcommand_required = false` are
  schema errors naming the `multicall` key/line.
  Multicall + external combines (unknown applet name is
  captured externally), as upstream.

Compatibility: schemas without the new keys generate
byte-identical output to before (the injection pass copies
verbatim, the example drift check is unchanged), and no
existing key changed meaning. Generated code remains free
functions/accessors only; no method-cap headroom is
consumed.

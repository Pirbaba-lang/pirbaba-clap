# Derive schema reference

`pirbaba-clap-derive schema.toml [-o generated.prr]` turns a
declarative schema into Pirbaba builder code plus a typed struct,
free-function accessors and `ArgMatches` getters. Native derive
(macros over a user struct) is blocked on Pirbaba CL20, so the
schema is the second source of truth; see `DERIVE_DESIGN.md`.

Step 10 made the schema strict: a bad schema fails at codegen
with an error naming the key and line, exits nonzero and writes
no output file, instead of silently generating wrong code or
panicking at runtime. This file is the full key reference the
error messages point at.

## File format

A TOML subset, one `key = value` per line:

- Root command keys come first, before any section.
- Sections: `[[arg]]`, `[[group]]`, `[[subcommand]]`,
  `[[subcommand.arg]]`, `[[subcommand.group]]`,
  `[[arg.variant]]`, `[[subcommand.arg.variant]]`, and the
  shared-group sections `[[shared]]`, `[[shared.arg]]`,
  `[[shared.group]]`, `[[shared.arg.variant]]`.
  A subcommand's args/groups follow their `[[subcommand]]`.
  Nested subcommands use `parent = "<name>"` on a
  `[[subcommand]]` (see Nested subcommands below); there is
  no `[[subcommand.subcommand]]` section.
- Values are typed and the type must match the key:
  - string: `"..."` (escapes `\"`, `\\`, `\n`, `\t`)
  - boolean: `true` / `false` (unquoted)
  - integer: `42`, `-1` (unquoted)
  - string list: `["a", "b"]`
  - Singular reference/alias keys (`alias`, `visible_alias`,
    `conflicts`, `requires`, `overrides_with`,
    `required_unless_present`, `default_value_if`,
    `default_values_if`, `default_values_ifs`, `group`,
    `arg`, `use_shared`)
    accept one string or a string list; a single string may
    carry comma-separated ids (`conflicts = "a,b"`).
  - Plural list keys (`aliases`, `visible_aliases`, `defaults`,
    `defaults_os`, `variants`, `possible`, `args`,
    `conflicts_with_all`, `requires_all`,
    `required_unless_present_any`,
    `required_unless_present_all`, `value_names`,
    `short_aliases`, `visible_short_aliases`, `groups`,
    `external_subcommand_possible_values`) require a list.
  - Everything else is a string, so `default = 1` and
    `name = true` are errors, as are `required = "yes"` and
    `num_args = "two"`.
- `#` starts a comment outside a quoted string.
- A key may be defined once per section; duplicates are an
  error naming both lines (previously first-wins).
- Empty lists (`aliases = []`) are an error: omit the key
  instead. (The stored form cannot distinguish `[]` from
  `[""]`, so both are rejected rather than guessed.)
- List items may contain commas, newlines and edge spaces;
  they are escaped in storage (`possible = ["a,b", "c"]`
  works). Empty items are an error except in `possible`,
  `defaults` and `defaults_os`, where `""` is a real value.
- Unknown keys and unknown section headers are errors that
  point at this file.

## Command keys (root and subcommand)

Root and `[[subcommand]]` accept exactly the same keys
(Step 10 parity). Root `name` is required; subcommand `name`
is required and must be an identifier (letters, digits, `-`,
`_`). `hide` is accepted at the root for parity but hides
nothing there (it hides a subcommand from help).

| key | type | effect |
|---|---|---|
| `name` | string | command name (required) |
| `version` | string | `--version` value |
| `long_version` | string | long `--version` text |
| `author` | string | author line |
| `about` | string | short help |
| `long_about` | string | long help |
| `bin_name` | string | usage bin name (non-empty) |
| `before_help` / `after_help` | string | help prologue/epilogue |
| `before_long_help` / `after_long_help` | string | long-help variants |
| `override_usage` | string | replace the usage line |
| `help_template` | string | help template |
| `subcommand_value_name` | string | usage name for `[COMMAND]` |
| `alias` / `aliases` | string-or-list / list | hidden aliases |
| `visible_alias` / `visible_aliases` | string-or-list / list | visible aliases |
| `color` | string | `"auto"`, `"always"` or `"never"` |
| `propagate_version` | bool | subcommands inherit version |
| `infer_long_args` | bool | unambiguous long prefixes |
| `infer_subcommands` | bool | unambiguous subcommand prefixes |
| `disable_help_flag` | bool | no `-h/--help` |
| `disable_version_flag` | bool | no `-V/--version` |
| `disable_help_subcommand` | bool | no auto `help` subcommand; also the only way a user subcommand may be named/aliased `help` (Step 23: otherwise a schema error naming the key, since upstream debug-asserts ``command name `help` is duplicated``; nested subcommands check their own parent, not the root) |
| `arg_required_else_help` | bool | help when no args given |
| `subcommand_required` | bool | a subcommand is required |
| `args_conflicts_with_subcommands` | bool | root args vs subcommand |
| `subcommand_precedence_over_arg` | bool | subcommand interrupts open positional/option values (Step 22) |
| `dont_delimit_trailing_values` | bool | no delimiter split after `--` (Step 22) |
| `disable_colored_help` | bool | print_help uncoloured (Step 22) |
| `flatten_help` | bool | flattened subcommand help/usage sections (Step 23) |
| `term_width` / `max_term_width` | int | help width (not negative) |
| `display_order` | int | help ordering (not negative) |
| `next_help_heading` | string | heading for following args |
| `hide` | bool | hide subcommand from help |
| `external_subcommand` | bool | unknown subcommand names capture raw args (External subcommands below) |
| `multicall` | bool | dispatch on argv[0] basename to a subcommand (Multicall below) |
| `override_help` | string | replace generated help, short and long (Step 25; trimmed, final newline added; `""` renders one newline) |
| `display_name` | string | version/template name override (Step 25; non-empty; usage keeps bin/name, subcommands inherit `<display>-<sub>`) |
| `subcommand_negates_reqs` | bool | a present subcommand negates required args (Step 25) |
| `help_expected` | bool | every arg needs help/long_help, propagates (Step 25) |
| `next_line_help` | bool | global next-line help, propagates (Step 25 command form) |
| `hide_possible_values` | bool | global hide possible values, propagates (Step 25 command form) |
| `dont_collapse_args_in_usage` | bool | deprecated upstream no-op, accepted for parity (Step 25) |
| `allow_hyphen_values` | bool | deprecated command form: all args allow hyphen values (Step 25) |
| `trailing_var_arg` | bool | deprecated command form: last positional captures the rest (Step 25) |
| `external_subcommand_value_parser` | string | validate external-subcommand raw args with this parser (Step 25; names below; implies `external_subcommand`, emitted last so it wins over `external_subcommand = false`; pair with `external_subcommand = true` for the `external_args` capture field) |
| `external_subcommand_possible_values` | list | allowed values when the external parser is `"possible_values"` (Step 25; required with that spelling, rejected without it) |
| `use_shared` | string-or-list | shared groups to expand here |
| `parent` | string | subcommand only: name of the enclosing `[[subcommand]]` (nested subcommands below); rejected at the root |

Not schema keys (Step 25 audit of the Step 24 builder
additions): `defer` and `mut_subcommand`/`mut_subcommands`
take callbacks, and the `is_*_set` batch plus
`ValueParser::type_id` are introspection getters — none
has a TOML form. Bulk `aliases`/`visible_aliases` were
already list keys; generated code intentionally keeps
the singular `alias(...)` calls so old schemas stay
byte-identical. Bulk `groups`/`subcommands` builder
forms are already the `[[group]]`/`[[subcommand]]`
sections. `external_subcommand_value_parser` accepts
the `value_parser` names above plus `possible_values`
(with `external_subcommand_possible_values`).

## Arg keys

`[[arg]]`, `[[subcommand.arg]]` and `[[shared.arg]]` share
keys. `id` is required and must be an identifier; ids must be
unique within one command, and must not collide with a group
id in the same command.

### Identity and shape

| key | type | effect |
|---|---|---|
| `id` | string | arg id / struct field base (required) |
| `type` | string | `string` (default), `i64`, `u64`, `f64`, `bool`, `bool_value`, `count`, `os_string`, `path_buf`, `value_enum` |
| `action` | string | `set`, `append`, `count`, `set_true`, `set_false`; must agree with `type` (`set_true`/`set_false` need `bool`, `count` needs `count`, `append`/`set` reject `bool`/`count`) |
| `vec` | bool | derive `Vec<T>` field: implies `action = "append"` (Vec args below) |
| `short` | string | exactly one Unicode character (multibyte legal, e.g. `"é"`, `"ক"`; Step 24 — was a byte-length check); `"-"` is a schema error (upstream debug-asserts ``short option name cannot be `-` ``), `"="` is legal (`-=` flag, `-=v` value) |
| `long` | string | long name without `--`; non-empty, no leading `-`, `=` or spaces |
| `no_long` | bool | suppress the auto-long (short-only arg) |
| `positional` | bool | positional arg; suppresses auto-long |
| `index` | int | positional index, at least 1, unique per command |
| `last` | bool | positional after `--`; multi-value like derive `Vec` + `last` (`num_args` defaults to `0..`) |
| `trailing_var_arg` | bool | trailing positional capturing the rest (multi-value) |
| `value_name` | string | value placeholder (non-empty); default is the uppercased id (`my_arg` → `MY_ARG`), matching clap derive |
| `value_names` | list | value placeholders, bulk form (Step 25; non-empty items, value-taking args only; suppresses the auto `value_name` default and replaces an explicit `value_name` when both are set) |
| `short_alias` / `visible_short_alias` | string | short alias, exactly one Unicode character, never `"-"` (Step 25; same rule as `short`) |
| `short_aliases` / `visible_short_aliases` | list | bulk short aliases (Step 25; each item one character, never `"-"`) |
| `group` | string-or-list | group membership by id (Step 25; unknown ids materialise a group upstream, so they are not codegen-validated; an explicit `[[group]]` with the same id is reused) |
| `groups` | list | bulk group membership (Step 25; same materialisation rule) |
| `raw` | bool | raw last positional (Step 25; builder `raw` sets `last` + `allow_hyphen_values` + `num_args 1..` when unset; positional shape, multi-value, no long/short, emitted after the other shape keys so it wins over `last = false`) |
| `number_of_values` | int | deprecated `num_args` spelling (Step 25; not negative, must not combine with `num_args`/`num_args_min`/`num_args_max`; `> 1` is multi-value) |
| `help` / `long_help` | string | help text |
| `help_heading` | string | help section heading |
| `display_order` | int | help ordering (not negative) |
| `next_line_help` | bool | help on the next line |
| `hide` | bool | hide from help |
| `hide_default_value` / `hide_possible_values` | bool | hide parts of help |
| `hide_env` / `hide_env_values` | bool | hide env in help |
| `hide_short_help` / `hide_long_help` | bool | hide from short/long help only (Step 22) |
| `use_value_delimiter` | bool | true sets `,` delimiter, false clears it (Step 22; emitted after `value_delimiter`) |

**Auto-long (Step 10, breaking):** when `long` is unspecified
it defaults to the kebab-case id (`my_arg` → `--my-arg`,
`myArg` → `--my-arg`), matching clap derive. It does not apply
when `positional = true`, `no_long = true`, `index` is set,
`last = true` or `trailing_var_arg = true`. Before Step 10 an
arg with no `long` silently became positional, and a short-only
arg stayed short-only; add `positional = true` or
`no_long = true` to keep those shapes. Duplicate effective
longs (auto-long included) are an error.

**Implicit groups (Step 13):** like clap derive, each command
(root, subcommand, shared/flatten group) also gets an implicit
`ArgGroup` named after it in PascalCase (`tool` → `Tool`,
`add` → `Add`), `multiple = true`, members = its direct args.
A command that expands a shared group gets an empty implicit
group (upstream derive behaviour), and the shared group keeps
its own. These groups are observable in `ArgMatches` ids /
`value_source` exactly as upstream; an explicit `[[group]]`
with the same id would collide, so avoid PascalCase group ids
matching command names. `long` combined with
`positional`/`index`/`last`/`trailing_var_arg`/`no_long`, and
`short` combined with the positional keys, are errors.

### Values and defaults

| key | type | effect |
|---|---|---|
| `required` | bool | value is required |
| `default` | string | default value (must parse as `type`) |
| `defaults` | list | default values for multi-value args |
| `default_os` / `defaults_os` | string / list | OS-string defaults |
| `default_value_t` | string | typed default (must parse as `type`) |
| `default_missing_value` | string | value when flag present without one |
| `default_missing_values` | list | values when flag present without one (Step 22; wins over `default_missing_value` when both set) |
| `default_missing_value_os` | string | OS-string spelling of `default_missing_value` (Step 23) |
| `default_missing_values_os` | list | OS-string spelling of `default_missing_values` (Step 23) |
| `env_os` | string | OS-string spelling of `env` (Step 23; wins over `env` when both set) |
| `default_value_if` | string-or-list | `"cond=value:default"` or `"cond:default"`; `cond` must be a known id in the same command |
| `default_values_if` / `default_values_ifs` | string-or-list | packed `"cond=value:v1,v2"` or `"cond:v1,v2"` (Step 25; `cond` validated like `default_value_if`, values must parse as `type` and canonicalise on `value_enum`; values may contain `:` after the first, never `,`; `"cond:"` is one empty value; an item with more than one value requires a multi-value arg; `default_values_if` items emit before `default_values_ifs` items, first hit wins; a conditional default does not count as supplied for `_present`) |
| `possible` | list | allowed values |
| `variants` | list | `value_enum` variant names (required for that type) |
| `ignore_case` | bool | case-insensitive possible/variant match |
| `rename_all` | string | variant casing: `camelCase`, `kebab-case`, `PascalCase`, `SCREAMING_SNAKE_CASE`, `snake_case`, `lower`, `UPPER`, `verbatim` (spelling permissive; `screaming-kebab-case` is an error) |
| `min` / `max` | int | ranged parser bounds for `i64`/`u64` (both or neither, `min <= max`, `u64` bounds not negative; Step 23: `u64` bounds accept the full unsigned range up to `18446744073709551615`, above that is a clean key-named error, and a bound above the `i64` range on `type = "i64"` is a schema error) |
| `env` | string | environment variable fallback (non-empty) |
| `value_parser` | string | `string`, `string_parser`, `non_empty`, `non_empty_string`, `bool`, `bool_parser`, `boolish`, `i64`, `u64`, `f64`, `os_string`, `path_buf`, `possible_values` (Step 25: `*_parser` are the `ValueParser` constructor spellings, CL54; `possible_values` builds `ValueParser::possible_values` from the `possible` list — required with that spelling — instead of per-item `possible_value` lines; ranged parsers stay `type` + `min`/`max`) |
| `value_hint` | string | `file`, `dir`, `any_path`, `executable`, `command`, `username`, `hostname`, `url`, `email` |
| `allow_hyphen_values` | bool | values may start with `-` |
| `allow_negative_numbers` | bool | negative numbers as values |
| `require_equals` | bool | `--opt=value` form only |
| `global` | bool | arg propagates to subcommands |
| `exclusive` | bool | arg excludes all others |

Default-missing precedence when several spellings are set
(schema key order is not preserved in emission):
`default_missing_value` < `default_missing_value_os` <
`default_missing_values` < `default_missing_values_os`;
the last in that order wins (Step 23).

`required = true` combined with any default, or with
`exclusive = true`, is an error (the runtime debug-asserts
both). Default-family values must parse as the arg type:
`type = "i64"` with `default = "abc"` is a schema error, not
uncompilable generated code. `bool_value` defaults must be
`true`/`false`; `count` defaults (including
`default_missing_value(s)`) must be in `0..=255` (the
upstream `u8` count range, Step 23); `u64` defaults accept
the full unsigned range up to `18446744073709551615` and are
emitted as signed-word bit patterns.

### Relations

All relation targets are validated at codegen (Step 10): an
unknown id is a schema error naming the owner, key, target
and line, not a runtime panic. Scope is the owning command:
root args/groups for root args, that subcommand's args/groups
for subcommand args. Targets may name an arg or a group,
except group membership (`args = [...]`), which must name
args. Self-references are errors. Cyclic `requires` are
legal (Step 23, oracle-measured): `a` requires `b` and `b`
requires `a` parses with neither or both present, and with
only one present the missing-required error names the
transitive closure; the same holds for `requires_all`,
arg/group and group/group cycles. A default value neither
triggers nor satisfies a cycle — only command-line presence
does.

| key | type | effect |
|---|---|---|
| `conflicts` | string-or-list | conflicts with these ids |
| `conflicts_with_all` | list | conflicts with all of these |
| `requires` | string-or-list | requires these ids |
| `requires_all` | list | requires all of these |
| `overrides_with` | string-or-list | overrides these ids |
| `required_unless_present` | string-or-list | required unless present |
| `required_unless_present_any` | list | required unless any present |
| `required_unless_present_all` | list | required unless all present |
| `overrides_with_all` | list | overrides all of these (Step 22) |
| `required_if_eq_any` / `required_if_eq_all` | list | packed `"id=value"`; required when any/all conditions hold (Step 22; condition ids are not codegen-validated, runtime debug-assert covers unknown ids) |
| `requires_ifs` | list | packed `"value=id"`; own value requires id (Step 22) |
| `requires_if_present` | string | own presence requires this id (Step 22) |
| `required_if_eq` | string | singular packed `"id=value"` (Step 23; split on the first `=`, so the value may contain `=` or commas; the id is codegen-validated against this command) |
| `requires_if` | string | singular packed `"value=id"` (Step 23; split on the last `=`, so the value may contain `=` or commas; the id is codegen-validated) |
| `alias` / `aliases` | string-or-list / list | hidden arg aliases |
| `visible_alias` / `visible_aliases` | string-or-list / list | visible arg aliases |

### Multi-value args

| key | type | effect |
|---|---|---|
| `num_args` | int | exact value count (not negative) |
| `num_args_min` / `num_args_max` | int | value count range (`min <= max`) |
| `value_delimiter` | string | exactly one Unicode character (multibyte legal; Step 24); splits values |

`num_args` must not combine with `num_args_min`/`num_args_max`.
Positive counts and `value_delimiter` reject `bool`/`count`
flags. An arg is **multi-value** when any of these hold:
`vec = true`, `action = "append"`, `trailing_var_arg = true`,
`value_delimiter` is set, `num_args > 1`, `num_args_max > 1`,
or `num_args_min` is set without `num_args_max`/`num_args`
(unbounded). Multi-value args get a `vektor<...>` field and a
`get_many` accessor holding **all** values (Step 10; before,
`num_args = 2` generated a scalar field and silently dropped
every value after the first). `num_args_min` + `num_args_max`
emit one `num_args_range(min, max)` call.

## Group keys

`[[group]]`, `[[subcommand.group]]`, `[[shared.group]]`:

| key | type | effect |
|---|---|---|
| `id` | string | group id (required, identifier, unique in command, no arg-id collision) |
| `args` | list | member arg ids (required unless `arg` is set, must exist in the same command) |
| `arg` | string-or-list | singular member form (Step 25; emitted after `args`) |
| `required` | bool | one member is required |
| `multiple` | bool | several members may be present |
| `conflicts` | string-or-list | conflicts with arg/group ids |
| `requires` | string-or-list | requires arg/group ids |
| `conflicts_with_all` | list | bulk conflicts (Step 25; targets validated) |
| `requires_all` | list | bulk requires (Step 25; targets validated) |

## Variant overlays

`[[arg.variant]]` (and subcommand/shared forms) refine one
`value_enum` variant of the preceding arg: `name` (required,
the schema variant name), `rename`, `rename_all`, `alias`,
`aliases`, `visible_alias`, `visible_aliases`, `help`, `hide`.
Precedence: explicit `rename` > overlay `rename_all` > arg
`rename_all` > verbatim.

## Shared/flatten arg groups

Define once, expand into the root and/or subcommands:

```toml
name = "app"
use_shared = ["common"]

[[shared]]
name = "common"

[[shared.arg]]
id = "verbose"
type = "count"
short = "v"

[[shared.arg]]
id = "config"
type = "path_buf"

[[shared.group]]
id = "common_group"
args = ["verbose", "config"]

[[subcommand]]
name = "add"
use_shared = ["common"]

[[subcommand.arg]]
id = "file"
positional = true
```

- `use_shared` (string or list) is accepted on the root and
  on each `[[subcommand]]`. Expansion is physical and happens
  before validation: shared args/groups become ordinary
  root/subcommand sections, so all validation (duplicate ids,
  longs, relation targets) applies per using command. A
  shared relation may reference another shared arg or an arg
  of the using command.
- Order: shared sections first (in `use_shared` order, then
  definition order), then the command's own args/groups.
  Variant overlays clone with each use.
- Field names: root use gives field `verbose`; subcommand
  use gives `<sub>_verbose` (here `add_verbose`), with the
  usual `<sub>_present` flag.
- Errors: unknown shared name, listing one twice in a
  command, duplicate shared definition name, missing/invalid
  `name`, a definition with no args/groups, and a definition
  nobody uses (typo guard).
- The same group may be used at the root and in several
  subcommands; duplicate ids only error within one command.

## Nested subcommands

A `[[subcommand]]` with `parent = "<name>"` hangs under the
subcommand of that name instead of the root, to any depth up
to 16 levels:

```toml
name = "tool"

[[subcommand]]
name = "remote"
about = "Manage remotes"

[[subcommand]]
name = "add"
parent = "remote"
about = "Add a remote"

[[subcommand.arg]]
id = "url"
positional = true
required = true
```

- `parent` is a name reference, like `use_shared`. Forward
  references are allowed: a child may be defined before its
  parent. The referenced name must be unique in the schema;
  the same subcommand name under different parents is allowed
  (fields are path-qualified), but then it cannot be a
  `parent` reference.
- A subcommand's `[[subcommand.arg]]` / `[[subcommand.group]]`
  sections still follow their own `[[subcommand]]`, at any
  depth. All command keys, arg keys, groups, relations,
  variant overlays and `use_shared` work per level exactly as
  at the top level; relation/group scope is the owning
  subcommand. Parent required args still apply on the way
  down (clap semantics): `greet add <file> remote <url>` in
  `examples/derive`.
- Errors, each naming the `parent` key and its line: unknown
  parent, ambiguous parent (name defined more than once),
  a parent chain that is cyclic (`a -> b -> a`, including
  self-parenting), a chain deeper than 16 levels, and a
  `parent` value that is not a subcommand name. Duplicate
  subcommand names at the same level are an error naming the
  second definition's line; `parent` at the root is an
  unknown-key error.
- Generated names flatten by ancestor path: fields
  `<sub>_<subsub>_present` and `<sub>_<subsub>_<field>` (plus
  the usual `<field>_present`), accessors
  `<prefix>_args_<sub>_<subsub>_<field>`, ArgMatches getters
  `<prefix>_<sub>_<subsub>_<field>` taking that subcommand's
  matches, name helpers `<prefix>_sub_<sub>_<subsub>()`, and
  the String twin mirrors all of it. Every subcommand with
  children also gets a `<path>_subcommand` field (chosen
  child name, empty when none) with accessor
  `<prefix>_args_<path>_subcommand` and helper
  `<prefix>_<path>_subcommand_of`, mirroring the root's
  trailing `subcommand` field. `parse` / `try_parse` /
  `try_parse_from` / `from_matches` traverse the whole tree;
  completions/man/dynamic helpers are unchanged (they build
  on `build_<prefix>_command()`).
- Field order in the generated struct is depth-first: root
  args, then each subcommand's present/name fields and args
  followed by its children. Schemas without `parent` generate
  byte-identical output to before Step 11.

## Vec args

`vec = true` on an arg is the derive `Vec<T>` field shape;
no explicit `action = "append"` is needed (explicit
`action = "append"` is still accepted and generates the
same code; any other action is an error naming the `vec`
key and its line):

```toml
name = "tool"

[[arg]]
id = "files"
vec = true

[[arg]]
id = "tag"
long = "tag"
vec = true
```

- A **bare** vec arg (no `long`, no `short`) is a
  positional, like a derive `Vec<T>` field with no
  `#[arg(long/short)]`: the auto-long does not claim it.
  `positional = true`, `index`, `last = true` and
  `trailing_var_arg = true` say the same explicitly.
- A vec **positional** defaults to `num_args` 1.. (derive
  measured), unless `num_args` / `num_args_min` /
  `num_args_max` say otherwise. It is not required unless
  `required = true`, so zero values parse to an empty
  vector. With `last = true` the default is also 1..
  (a plain `last = true` without `vec` keeps its 0..
  default).
- A vec **option** (`long` and/or `short`) takes one value
  per occurrence, repeated: `--tag a --tag b`. A short-only
  vec arg still gains the schema auto-long, like any
  short-only arg; add `long` or `no_long = true` to shape
  it. `no_long = true` with no short is positional.
- The field is `vektor<...>` with the usual `get_many`
  accessor, exactly like `action = "append"`.
- Errors, each naming the `vec` key and its line:
  `vec = true` with `type = "bool"` / `type = "count"`
  (flags take no values; use `type = "bool_value"` for a
  `Vec<bool>`), with an action other than `"append"`, or
  with `num_args = 0`. `vec = false` is accepted and
  changes nothing.

## External subcommands

`external_subcommand = true` on the root or a
`[[subcommand]]` emits `allow_external_subcommands(true)`:
an unknown subcommand name is captured with its raw
arguments instead of erroring, like derive's
`#[command(external_subcommand)] External(Vec<OsString>)`
variant. `external_subcommand = false` emits the explicit
false and generates no capture field.

```toml
name = "git"
external_subcommand = true

[[subcommand]]
name = "add"

[[subcommand.arg]]
id = "file"
positional = true
required = true
```

- The generated struct gains an `external_args:
  vektor<nijlekha>` field (on a subcommand,
  `<path>_external_args`, right after its
  `<path>_present` / `<path>_subcommand` fields; at the
  root it is the first field), with the usual accessors
  (`<prefix>_args_external_args` /
  `<prefix>_args_set_external_args`, twin included) and an
  ArgMatches getter `<prefix>_external_args(m, &mut out)`
  taking the owning command's matches. It holds the raw
  arguments **after** the external name; the name itself
  is the trailing `subcommand` field (or
  `<path>_subcommand`), so name + `external_args` together
  are derive's `External(Vec<OsString>)`. When a real
  subcommand or none is chosen, `external_args` is empty.
- The capture is not a builder arg: it appears in no help,
  usage, implicit group or completion, and relation/group
  keys cannot target `external_args` (unknown-id error).
  A command with `external_subcommand = true` may not also
  define its own arg with `id = "external_args"`; that is
  an error naming the `external_subcommand` key and its
  line. Rename the arg.
- External capture combines with real subcommands, nested
  subcommands, shared args and `multicall = true` (the
  applet name is then the external name). A command with
  no `[[subcommand]]` at all may still be external (every
  name is captured).

## Multicall

`multicall = true` on the root or a `[[subcommand]]`
emits `multicall(true)`: dispatch is on the argv[0]
basename (busybox-style applets), like derive's
`#[command(multicall = true)]`. `multicall = false` emits
the explicit false.

```toml
name = "busybox"
multicall = true

[[subcommand]]
name = "ls"

[[subcommand.arg]]
id = "path"
positional = true

[[subcommand]]
name = "echo"

[[subcommand.arg]]
id = "args"
vec = true
```

- The chosen applet name lands in the trailing
  `subcommand` field (or `<path>_subcommand` for a
  multicall subcommand); applet args flatten as usual.
  A multicall command always requires a subcommand
  (upstream behaviour), so `subcommand_required = false`
  beside `multicall = true` is an error.
- Errors, each naming the `multicall` key and its line:
  args on the multicall command itself (root `[[arg]]`s,
  shared args expanded into it, or a multicall
  subcommand's own `[[subcommand.arg]]`s — upstream
  debug-asserts this; move the args into a subcommand),
  and `multicall = true` with no subcommand to dispatch
  to.
- `multicall = true` combines with
  `external_subcommand = true`: an argv[0] basename that
  names no applet is captured as the external subcommand.

## Generated surface

For root `name = "greet"` (prefix `greet`, struct
`GreetArgs`):

- `build_greet_command() -> Command`
- ArgMatches getters `greet_<field>(m, ...)` and, for
  optional single-value fields, `greet_<field>_present(m)`.
- Struct `GreetArgs` with one field per arg; subcommand args
  flatten as `<sub>_<field>` plus `<sub>_present` (nested:
  `<sub>_<subsub>_<field>`, plus a `<path>_subcommand` chosen-
  child name field per parent subcommand), an
  `external_args` / `<path>_external_args` capture field
  per `external_subcommand = true` command, and a trailing
  `subcommand` name field. Structs chunk at 8
  fields (max 56 flattened fields + `subcommand`).
- Free-function accessors `greet_args_<field>(&args, ...)`
  and setters `greet_args_set_<field>(...)`; generated code
  adds no methods, so it consumes no method-cap headroom.
- A `String` twin struct/accessors for string-like fields,
  `greet_parse()` / `greet_try_parse()` /
  `greet_try_parse_from(...)`, subcommand helpers, and
  completion/man helpers.

**`_present` fields (Step 10):** every optional single-value
field — string-like, `i64`/`u64`/`f64`, `bool`, `bool_value`
and `count` — gets a `<field>_present` field, accessor and
ArgMatches getter. It is true when the value was supplied on
the command line or via `env`, and false when absent (so an
explicit `--level 0` or `--flag` is distinguishable from
absent, including chunk-straddling fields). Fields that are
`required` or have a default (`default`, `defaults`,
`default_os`, `defaults_os`, `default_value_t`) get no
`_present`; a `default_value_if` conditional default does
not count as supplied. Multi-value fields get no `_present`
(the vector length is the presence signal). Adding
`_present` to bool/numeric fields changed generated struct
layout and chunking versus Step 9.

## Limits

- Nesting is at most 16 subcommand levels deep, and a
  `parent` reference must name a subcommand whose name is
  unique in the schema (see Nested subcommands). There is no
  path form (`parent = "add/remote"` is an error); rename a
  duplicated subcommand to nest under it.
- Max 56 flattened struct fields (7 chunks of 8) plus the
  trailing `subcommand` field. Each
  `external_subcommand = true` command spends one of those
  fields on its `external_args` capture.
- `external_args` is a reserved arg id in a command with
  `external_subcommand = true` (see External subcommands);
  in other commands it is an ordinary id.
- Multi-value/append `value_enum` fields hold the raw stored
  values, not canonicalised per item (single-value fields
  canonicalise). Multi-value `bool_value` fields are
  `vektor<nijlekha>` of `"true"`/`"false"`.
- Multi-value `u64` fill parses values as signed-sized
  integers; values above the `i64` range are not preserved.
- `[]` versus `[""]` cannot be distinguished in storage;
  empty lists are rejected (see File format).

## Step 10 breaking schema changes

- Wrong-typed values now error: `required = "yes"`,
  `num_args = "two"`, `default = 1`, plural list keys given
  a single string, empty lists.
- Duplicate keys error instead of first-wins.
- Unknown relation/group/`default_value_if` targets error
  at codegen instead of panicking at runtime.
- Auto-long: implicit positionals become `--kebab-id`
  options and short-only args gain a long, unless
  `positional = true` / `no_long = true` (or `index`,
  `last`, `trailing_var_arg`) says otherwise.
- Multi-value args (`num_args > 1` etc.) change field type
  from scalar to `vektor<...>` and getter to `get_many`.
- Optional bool/numeric/count fields gain `_present`
  fields/accessors; generated struct layout changes.
- `required` + default and `exclusive` + `required` error
  at codegen instead of debug-asserting at runtime.
- Unused `[[shared]]` definitions error.
- `set_false` fields now read absent as `true` (the old
  generated probe read absent as `false`).

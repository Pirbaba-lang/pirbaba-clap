# Diff fuzz round 5 — pirbaba-clap vs real clap 4.6.10

Seeded differential harness (Step 16 worker B). Byte-compares
stdout/stderr/exit plus a canonical matches dump (ids, source,
index, values, occurrences, subcommand chain) between
pirbaba-clap and real clap (`clap-upstream` checkout beside
the repo's parent, path deps; Rust side is tooling only,
never shipped; no Python).

Trees (`src/main.rs` mirrors `pr/main.prr` exactly), 600
seeded cases each by default:

- `envconf` — env + default + conflict/requires mixes:
  env flag/count/positional/delimiter-vec, `hide_env(_values)`,
  `default_value_if`, `default_missing_value` + env + default,
  exclusive args, env matrix (valid/empty/invalid per var).
- `multiext` — multicall + external subcommands + globals:
  applet-level globals, nested external host, infer,
  propagate-version, argv[0] basename dispatch.
- `locsty` — locale x styled x template combos: all `Styles`
  slots, Always/Auto/Never + NO_COLOR/CLICOLOR(_FORCE)/TERM
  matrix, help templates, headings, env/default/possible-value
  suffixes. English byte-compared; Bangla/Banglish locale is a
  Pirbaba-only extension, sanity-checked in `locale` mode
  (no crash, tags substituted, exit 0/2), not byte-compared.
- `derive5` — derive-schema shapes rebuilt, incl. the lost
  Step-14-remainder shape families (implicit-group,
  required-vec, help-usage, external, vec-pos): each
  subcommand is one derive struct shape with its implicit
  PascalCase group (`multiple=true`, direct args), plus a
  required `multiple=false` group that requires an outside arg.
- `groupreq` — groups + `requires(_all)` +
  `required_unless_present_any/all` + exclusive +
  `overrides_with` / `args_override_self`. Shape translation:
  upstream `Command::args_override_self(true)` (propagates to
  subcommands) is spelled per-arg in Pirbaba, set on every
  root and subcommand arg.
- `numparse` — typed parsers (ranged u64/i64, f64, bool,
  boolish), `ignore_case` possible values, negative numbers
  (upstream command-level, spelled per-arg in Pirbaba;
  subcommand explicitly off), `require_equals`, hyphen
  values, delimiter + typed vec.
- `disable` — `disable_help_flag`/`disable_version_flag`/
  `disable_help_subcommand`, custom help/version action
  flags, `subcommand_required` + `arg_required_else_help`,
  `term_width`/`max_term_width`, `override_usage`, `bin_name`.

All trees also draw COLUMNS values (40–200, narrow <40
incl. COLUMNS=0, and malformed).

Modes: `run` (above), `dyn` (dynamic `COMPLETE` protocol,
5 shells, registration + callback, all 7 trees x 300 =
2100, widened from round 4's 1200), `locale` (above).

```sh
sh tools/fuzz-r5/run.sh [seed] [per-tree]
# env: PIRBABA=/path/to/pirbaba (default released 0.12.0),
#      MODES="run dyn locale" (default all)
```

Oracle build: `cargo build --offline` in this directory
(path deps `../../../clap-upstream` + its `clap_complete`,
features wrap_help/env/unicode/cargo/color/derive +
unstable-dynamic; `is_executable` patched to the local stub,
same convention as fuzz-r4/diff-harness). The Pirbaba side
is built by run.sh from a minimal library copy
(`src/lib.prr` + `pirbaba.toml`) in a temp dir, because
fetching the whole repo tree recurses through in-repo
vendor copies. Default seed 20261223.

Oracle note: upstream `ids()` yields subcommand-defined
globals at ancestors but `value_source`/`index_of`/
`get_raw`/`get_raw_occurrences` panic there; the reference
dump falls back to src/idx=none with no values, and the
driver classifies dump-line differences with exactly that
fallback shape (all other lines identical) as oracle-quirk,
not library divergence. Measured trees/seeds only — not
universal parity.

Step 16 result (seed 20261223, Pirbaba compiler 0.12.0):
run 4006/4200 exact — envconf/groupreq/numparse/disable
600/600, locsty 597/600 (3 narrow suffix segment-wrap),
multiext 492/600 and derive5 517/600 (191 oracle-quirk
only); dyn 2100/2100; locale 300/300. Second seed 777002:
run 4022/4200 (171 oracle-quirk, 6 narrow/segment-wrap,
1 missing-order since fixed), dyn 2100/2100.

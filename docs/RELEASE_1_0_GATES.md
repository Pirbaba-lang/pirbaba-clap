# Release 1.0 gates — pirbaba-clap

Status: Step 9 audit (2026-12-21), package 0.9.0 is the
API-freeze candidate. **Verdict: NOT_READY for 1.0.**
Version stays 0.x until the user rules 1.0; this document
is the checklist that ruling will be made against.

Two different 1.0s are possible, and the user chooses:

- **Pirbaba-shaped freeze**: 1.0 = stable API as it exists
  (builder + schema-codegen derive, string-form macros,
  free-function surface where CL36 forced it, English +
  Banglish full surface, Bangla core). Native derive,
  literal-token `arg!` and zero-arg crate-name
  `command!()` are explicitly out of scope.
- **Upstream-complete**: 1.0 implies native derive and
  literal macros; blocked on the compiler (CL20/CL28/
  CL35) with no library-side path.

## Semver policy (adopted Step 9)

Breaking (major after 1.0; named minor before 1.0):

- Removing/renaming any public name, macro form or
  constant; changing a signature, constant value,
  tri-state/return-code meaning, exit code (0/2/101),
  error-kind mapping, or handle-sharing semantics.
- Adding an impl method while CL36 stands: it consumes
  consumer method-cap headroom (lean imports: exactly 45)
  and can break a consumer build. Method additions are
  announced as breaking-adjacent; free-function additions
  are not.
- Byte changes to help/long-help/error/completion/man
  output for the same command tree, **except** exactness
  fixes that move output toward measured upstream clap
  4.6.10 behaviour: those are minor (never patch), with
  the diff named in CHANGELOG. Output is API; snapshot
  consumers exist.
- Locale template changes: minor, named. New locale:
  minor.
- Derive: removing/renaming a schema key, changing
  generated names, or generated code requiring a newer
  library than it was generated with. New schema
  keys/types: minor. Generated-byte changes with the same
  accessor surface: patch, noted for drift-check users.
- Raising the Pirbaba version floor (0.11 -> 0.12 was
  0.6.0 -> 0.7.0, labelled breaking), tightening the
  lean-import requirement, or dropping a transitive std
  symbol.
- Macro expansion changes (forms accepted or emitted).

Pre-1.0: minor may break, every break named in CHANGELOG
with a migration note (0.5.0 dynamic-protocol break is
the model); patch = fixes with no API/output change.
0.9.0 is the freeze candidate: after it, no renames or
removals except the trap decisions below, which land in
0.9.0 itself.

Post-1.0: major = breaking as above; minor = additive
(free functions, schema keys, locales, exactness fixes);
patch = bug/perf fixes with identical documented output.
Deprecations are doc-marked at least one minor before
removal at the next major (the language has no
`deprecated` marker; `cl_` prefix is the privacy
convention — names without it are public).

Registry: published versions are immutable. A fix is a
new version, never a re-publish. The first prebuilt
`.prlib` publish (once CL40 is fixed) goes in a new
version, not added under an existing one.
`pirbaba.toml` version, CHANGELOG heading and registry
entry must match exactly.

Permanent-shape decisions (freeze regardless of future
language features; new forms only ever additive):

- `_string` out-param suffixes stay (CL1/CL12) even if
  overloads land.
- `clap_*` free functions stay even if CL36 lifts;
  method forms would be additive aliases only.
- Packed `default_value_if("cond=value", v)` stays
  (CL14); a multi-arg form would be additive.
- `value_parser!("i64")` string-name macro stays (CL28).
- Constants instead of enums, u64 as signed bit pattern
  (CL19), custom validator `fn(ptr,len)->songkhya`
  (CL13), tri-state `try_get_*` codes, count+at instead
  of iterators, shared mutable handles.
- Legacy error-kind aliases `CLAP_ERR_EMPTY_VALUE`,
  `CLAP_ERR_VALUE_PARSER`, `CLAP_ERR_TOO_MANY_OCCURRENCES`
  are kept permanently; removal buys nothing.
- `command!()` zero-arg expands to `Command::new("prog")`
  until CL35 (compile-time crate name) lands; it is a
  documented placeholder, and its meaning changing to
  the crate name is a pre-1.0 breaking change that will
  be named as such. Do not rely on `"prog"`.
- Unknown `value_parser!` / `ValueParser::from_name`
  names are a builder error (debug-assert exit 101),
  not a silent string-parser fallback (Step 9).

## Compiler-side gates (Pirbaba; library cannot close)

- [ ] **CL36 method cap**: full-`std` + clap consumer
  builds with zero consumer code (today it fails; lean
  imports mandatory, headroom exactly 45). Hard gate: a
  1.0 library must not break the default import style —
  or the user explicitly accepts lean-imports-forever.
- [ ] **CL40 prebuilt diagnosis**: `publish --prebuilt`
  surfaces the real error; prebuilt `.prlib` publishes
  and a consumer builds with no library-source rebuild.
  User decides if 1.0 requires prebuilt or source-only
  1.0 is acceptable.
- [ ] **CL30 macro segfault** fixed (compiler crash,
  exit 139, on macro `let` + `use std;`).
- [ ] **CL20 native derive**: lands, or user rules
  schema codegen is the permanent derive story.
- [ ] **CL28 literal `arg!` / CL35 zero-arg
  `command!()`**: land, or user rules string forms
  permanent.
- [ ] **CL39 std env cache** (soft gate; library
  workaround exists).
- [ ] CL28-CL40 re-verified by repro on the Pirbaba
  release 1.0 pins; floor + tested ceiling recorded.
  CI installs latest Pirbaba unpinned today — pin or
  matrix before 1.0 so a compiler release cannot
  silently change the verdict.

## Library-side gates

- [ ] Fuzz tail at a user-set bar (recommend >= 98%
  exact on the Step 8 seeds/trees, residue itemised by
  family; dynamic completion 100% on its harness).
  Step 9 (harder trees): 96.1% same-seeds, 95.6%
  expansion, dynamic 52/52.
- [ ] Perf at a user-set bar or explicitly accepted
  (Step 9: parse-reuse 5.7x, help 3.3x, error 1.9x vs
  real clap on the Step 9 bench tree; binary 733 KB vs
  1.27 MB). Allocation-and-leak
  per parse fixed or documented for long-running
  re-parsers.
- [x] Trap decisions landed in 0.9.0 (command!()
  placeholder documented, from_name fallback removed,
  leaked helpers aliased under `cl_`, legacy aliases
  kept, render-return contract documented, Bangla
  surface scope stated). *(Step 9, verified at ship.)*
- [x] Docs current (Step 9): no stale version/count statements;
  registry install + signature-verify instructions;
  semver/deprecation policy (this file); thread-safety
  (single-threaded parse/render; `static mut` render
  state), handle-safety and completion-env notes.
- [x] Robustness suite wired into CI (Step 9); bulk
  `args()` and Help/Version actions have dedicated
  tests (in-binary 304). Malformed-shape coverage
  beyond the current 18 shapes remains open.
- [ ] Fresh-directory consume from the hosted registry
  (not path dep) in the release checklist; examples
  build from a tracked-only export, recorded.

## User-side gates

- [ ] Signing-key seed backup done and recorded. The
  Ed25519 key is shared with pirbaba-gui by owner
  ruling; accept the shared-key risk or split before
  1.0. Key-rotation story if the seed is lost: none
  today.
- [ ] PC hosted-fetch check: install from
  `pirbaba-lang.github.io/pirbaba-registry` on the
  user's PC, signature verifies, consumer builds+runs
  (VM fetch is proxy-blocked).
- [ ] Real-machine verdict: examples + a real consumer
  on the user's PC; help/error output eyeballed in
  English, Banglish and Bangla locales.
- [ ] The 1.0 ruling itself: scope fork above, fuzz and
  perf bars, prebuilt required or not.

## What 1.0 does not promise (either scope, unless a
gate above closes)

Native `#[derive(Parser)]`, literal-token `arg!`,
crate-name `command!()`, full-`std` consumer builds,
prebuilt no-rebuild consumption, thread-safe concurrent
parse/render, Bangla builder-setter parity, universal
snapshot parity with upstream beyond measured
trees/seeds.

## Verdict

**NOT_READY.** Any one of these is sufficient: (1) CL36
— the default `use std;` consumer cannot build against
clap today; (2) measured behavioural divergence from
upstream is still ~6% on fuzz trees; (3) user-side
checks (seed backup, PC fetch, real-machine verdict)
are open. The path is sequenced: 0.9.0 freeze
candidate, fuzz-tail burn-down, Pirbaba 0.13 re-pin
re-verifying CL28-CL40, user checks, then the ruling.

# Release 1.0 gates — pirbaba-clap

Status: Step 9 audit, Step 10 burn-down, Step 11
evidence pack, Step 12 + remainder burn-down, Step 13,
Step 14 + remainder, Step 15 + residue, Step 16,
0.13 re-pin (2026-12-22), Steps 18-25 since; package
0.30.0 is the current API-freeze candidate (Pirbaba
compiler 0.13.1, floor >= 0.13.1). Step 25 audit
378 = 289 DONE / 89 PARTIAL / 0 MISSING (PARITY.md);
fuzz r14 4200/4200 both seeds, dynamic 8400/8400 +
8399/8400 (upstream panic itemised), regression
5123/5123; in-binary 1282/1282, run_tests 218/0,
robustness 781/781, api-docs 1055/0. Verdict
unchanged.
**Verdict: NOT_READY for 1.0.**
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
  *(Step 10 D, 2026-12-21: floor half done — CI now
  fails loudly if installed Pirbaba < 0.12 and prints
  the version, deliberately with no upper pin so a
  0.13 re-pin is never blocked by the workflow.
  Recommendation for the 1.0 release itself: pin CI to
  the exact Pirbaba release 1.0 is verified against
  (floor + tested ceiling = that release), and add a
  second non-blocking latest job so the next compiler
  release is visible before it becomes the pin. The
  re-verification itself remains open until that
  release exists.)*

## Library-side gates

- [ ] Fuzz tail at a user-set bar (recommend >= 98%
  exact on the Step 8 seeds/trees, residue itemised by
  family; dynamic completion 100% on its harness).
  Step 10: **3000/3000 exact** on same, expansion and
  fresh seed sets (harder Step 9 trees), dynamic 52/52.
  *(Step 11 widened evidence: 7 new trees — styled
  colour, env/default webs, infer/alias, external+
  global, multicall, custom validators, ArgGroup webs
  — **3757/4200 exact (89.5%)**, expansion 1883/2100,
  byte-exact stdout/stderr/exit + matches dump. A
  >=98% bar on the widened set is **not met**; top
  families: external-subcommand matches ids (~168),
  required-group subcommand usage `[OPTIONS]` (~70),
  multicall argv0 `.exe`/empty (83), `help` absent
  from suggestion pool (~40), styled possible-value
  names (30), group-conflict subject/list,
  allow-hyphen capture, f64 `nan`/`infinity` literals,
  dump ordering/index. Fix worker stopped by an
  execution-risk flag before any edit; fixes await the
  user's plain-words go-ahead. The user sets/accepts
  the bar against both measurements.)*
  *(Step 12: harness rebuilt harsher (9 trees, totals
  not comparable to Step 11): 3428/4200 ->
  **3838/4200 exact (91.4%)**, second seed identical;
  external+global and simple-external trees now
  540/540 and 210/210. Remaining 362: multicall 125,
  styled 86, groups 68, envdefault 44, validators 20,
  inferalias 19. Three fix slices stopped by fresh
  execution-risk flags; >=98% bar still **not met**.)*
  Measured trees/seeds only — not universal parity.
- [ ] Perf at a user-set bar or explicitly accepted
  (Step 10 merged-tree bench: parse 2.85x, parse-reuse
  2.89x, help 1.87x, bash-gen 2.25x, error 1.41x vs
  real clap; demo binary 737,280 B vs Rust 1,270,816 B).
  *(Step 11, rebuild-per-iteration method — includes
  tree construction, NOT comparable to Step 10 reuse
  numbers: medium tree parse 5.37x / help 2.96x /
  error 3.73x / bash 3.37x; large tree 9.24x / 4.73x /
  5.84x / 2.41x; harness binary 782,336 B vs Rust
  1,400,408 B. Pin one method before the ruling.
  Suggested bar: <=3x medium, <=5x large under the
  pinned method, or explicit acceptance with numbers.
  Not met under the rebuild method. Step 12 perf
  slice was flag-blocked before any bench; no new
  numbers, bar unchanged.)*
  Allocation-and-leak per parse: **fixed Step 11**
  (opt-in arena epoch, flat peak RSS measured to 50k
  re-parses with reset per iteration; default behaviour
  unchanged). Perf bar itself still the user's.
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
  *(Step 12: locale is per-Command, bleed 17.4% ->
  0/5400 measured; other globals remain, still not
  generally thread-safe — API.md/GUIDE.md current.)*
- [x] Robustness suite wired into CI (Step 9); bulk
  `args()` and Help/Version actions have dedicated
  tests (in-binary 304). Malformed-shape coverage
  beyond the current 18 shapes remains open.
  *(Step 10 D: 18 -> 58 named shapes, 318 -> 358 total,
  all passing; see evidence below. Coverage is wider,
  not exhaustive — new argv families can still be
  added cheaply in scripts/robustness.sh.)*
- [ ] Fresh-directory consume from the hosted registry
  (not path dep) in the release checklist; examples
  build from a tracked-only export, recorded.
  *(Step 10 D: tracked-only export + local-registry-
  clone consume proven and recorded below; the hosted
  HTTPS fetch itself is proxy-blocked on the VM and
  remains the user-side PC check. This box closes only
  when that PC check is recorded.)*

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

## Step 10 D evidence (2026-12-21, Pirbaba 0.12.0)

Library-owned gates only; version stays 0.10.0-bound
(coordinator's release pass owns the bump; this audit
ran on the 0.9.0 tree, commit 70d1667 export). Verdict
unchanged: NOT_READY.

1. **Fresh-directory consume.** Tracked-only export
   (git archive equivalent): `sh scripts/run_tests.sh`
   with `PIRBABA=~/.local/share/pirbaba/0.12.0/pirbaba`
   -> `pass=110 fail=0` (8 examples + derive tool +
   in-binary cases build from the export alone;
   in-binary `PASS 304/304`). Registry-shape consume:
   fresh `/tmp` consumer, `PIRBABA_REGISTRY` pointed at
   the local clone of the hosted registry (read-only;
   nothing published or edited there),
   `pirbaba add clap@0.9.0` -> `signature verified
   clap 0.9.0`, `pirbaba fetch` ok (lockfile checksum
   `sha256:35150f98...` + Ed25519 signature recorded),
   `pirbaba build` ok, consumer runs (`Hello World`)
   and `--help` renders. Registry `clap/0.9.0/src/
   lib.prr` is byte-identical to this tree's.
   **Not proven:** the hosted HTTPS fetch from
   `pirbaba-lang.github.io/pirbaba-registry` (proxy-
   blocked on this VM) and any consume of a future
   0.10.0 publish. Those stay user-side (PC check) /
   release-pass items. Note the fetch prints `source
   clap 0.9.0 (prebuilt fallback, reason 7)` — CL40
   still applies; consumption is source-rebuild.
2. **Malformed-shape coverage.** `scripts/robustness.sh`
   18 -> 58 named shapes (+300 generated = 358 total),
   `robust total=358 pass=358 fail=0` locally. New
   families: degenerate flag spellings (`--=`, `---`,
   `-=x`), empty `=` values (long/short/count/generate),
   help/version misuse (`--help=x`, `-hV`, `help bogus`,
   `help help`, help chains), numeric oddities (float/
   plus/hex/negative-eq counts), repeats, newline/tab/
   emoji/RTL/UTF-8 flag spellings, `--` escapes,
   subcommand misuse (empty/dash/negative/many
   positionals), argv floods (500 positionals, 200
   repeated flags). Every shape was probed before
   adding; all exit 0/2 within the 5 s timeout. The
   CL42 invalid-UTF8 exit-125 allowance is unchanged
   and still scoped to `invalid-utf8-*` names only.
3. **Allocation-and-leak per parse: documented, not
   fixed.** Consumer in /tmp (path dep on this tree;
   5-arg tree with append + subcommand,
   `try_get_matches_from` loop, peak VmHWM polled from
   `/proc/<pid>/status`, Pirbaba 0.12.0): reusing one
   Command — 1k parses 21,372 KB, 2k 43,376 KB,
   5k 116,224 KB, 10k 221,436 KB, 50k 1,164,544 KB
   (~24 KB/parse, linear); rebuilding the Command per
   iteration — 10k 295,656 KB, 50k 1,519,592 KB
   (~30 KB/iteration). Guidance for long-running
   re-parsers (fork/restart per batch or budget linear
   growth; no free/reset API) is now in README
   "Limits (honest)" and GUIDE §11. A fix (entry/token
   storage reuse) remains library work for a later
   step; the gate's "fixed or documented" wording is
   satisfied on the documented side only.
4. **CI floor check.** `.github/workflows/ci.yml`:
   after installing latest Pirbaba, a new step parses
   `pirbaba version`, prints it, and fails the job if
   < 0.12 (or unparseable). No upper pin, so 0.13
   re-pin is not blocked. Verified locally: YAML
   parses; floor logic passes 0.12.0/0.13.0/1.0.0,
   fails 0.11.0 and garbage. Not yet run on GitHub
   Actions (coordinator's push proves it). Pin/matrix
   recommendation for 1.0 recorded under the compiler
   gate above.
5. **Docs staleness sweep (TODO-Step10, coordinator's
   release pass — numbers not rewritten here).**
   Statements Step 10 will invalidate:
   - `pirbaba.toml` version 0.9.0; README status block
     (Step 9 / 0.9.0 / 96.1% / 52/52, lines 10-16),
     `pirbaba add clap@0.9.0` (README:142), "Package
     0.9.0 requires Pirbaba >= 0.12" (README:336),
     README Tests paragraph (CI wording now also has
     the floor check).
   - docs/API.md:1,3 / GUIDE.md:1,3 / MIGRATION.md:1,3
     (Step 9 / 0.9.0 headers); PARITY.md:13 (package
     0.9.0), PARITY.md:305 (robustness 318 -> 358),
     PARITY Step 9 movement numbers (2884/3000 96.1%,
     2868/3000 95.6%, 52/52, 5.7x/3.3x/1.9x, 733,184 B)
     — historical once a Step 10 movement section
     lands; do not edit the Step 9 record itself.
   - CHANGELOG 0.9.0 section is historical; Step 10
     needs a new heading (in-binary count, robustness
     358, fuzz/perf numbers if re-measured).
   - This file: Step 9 audit header, freeze-candidate
     wording, and the fuzz/perf figures in the library
     gates above.
   - docs/PIRBABA_PROBLEMS.md:787 (robustness 315/318)
     is a dated CI record; leave as history.
6. **LICENSE/attribution.** LICENSE present: MIT,
   `Copyright (c) 2026 Pirbaba contributors`, plus an
   attribution paragraph naming clap
   (github.com/clap-rs/clap), its contributors'
   copyright, MIT OR Apache-2.0, and "No clap source
   code is included in this repository." README lines
   3-5 and the Licence section say the same.
   Spot-check: the only `.rs` files are the project's
   own diff harness (`tools/diff-harness/src/main.rs`,
   553 lines, consumes upstream clap as a path
   dependency for comparison) and a 22-line
   `is_executable` stub written for the offline cache —
   neither is copied upstream source. `src/lib.prr`
   (14,177 lines) is Pirbaba, not translated Rust
   files. `.gitattributes`: `*.prr` marked
   linguist-detectable, not generated (except the
   derive example's `generated.prr`) — correct and
   honest (Linguist does not know Pirbaba yet). No
   Python files in the tree. No change needed.

## Verdict

**NOT_READY.** Any one of these is sufficient: (1) CL36
— the default `use std;` consumer cannot build against
clap today; (2) user-side checks (seed backup, PC
fetch, real-machine verdict, the ruling itself) are
open; (3) CL40 prebuilt / CL30 segfault / CL20/CL28/
CL35 remain compiler-side. Step 10 closed the measured
fuzz residue (3000/3000 on three seed sets) and the
library-owned documentation/coverage/floor items; it
does not move the verdict. Step 12 + remainder closed
every measured fuzz family (4200/4200 same harness,
4200/4200 expansion, 8400/8400 fresh double-size) and
the large-tree quadratic (large parse 0.51x real clap
rebuild-per-iteration); the widened-fuzz >=98% bar is
met on measured trees/seeds. Step 13 closed the
remaining named library items: f64 getter is
correctly rounded (0 ULP, 2442-case corpus), help/
bash/error ratios narrowed (large bash 0.80x, medium
help 1.58x; error still builder-bound ~3.8-5.0x),
13/18 process globals removed (separate Command trees
concurrent-safe with arena off, probe 0/10800 wrong),
dynamic 923/923 + derive trees 759/759 exact, merged
regression 5123/5123. Step 14 widened fuzz round 3
exact on new measured shapes (help_template webs,
styles+colour, env+infer+alias, deep globals
4200/4200; derive nested+flatten 600/600; fresh seed
same; merged regression 5123/5123 + derive 759/759),
but builder-cost perf, fish perf and schema
external_subcommand/multicall slices were
execution-risk flag-blocked before any edit/bench and
did not land — error path remains builder-bound
(~3.8-5.0x), fish large remains worst shell, schema
residue unchanged. New candidate CL48 (out-param
deref assignment segfault, observed in-library, not
isolated). Step 14 remainder (user go-ahead) landed
all three slices: builder-cost perf (error ratio
3.09x→1.82x medium / 3.35x→2.15x large vs real clap,
rebuild method; Arg/Command buf shrink remains the
measured next bound), fish perf (large generation
7.30x→1.58x, no longer worst shell, byte-identical),
schema external_subcommand/multicall + Vec append
inference (old schemas byte-identical; derive
regression 800/800, new shapes 2113/2400, residue =
three pre-existing library divergences). No new
compiler problems. Verdict unchanged NOT_READY:
compiler gates (CL36 hard, CL40, CL30, CL20/CL28/
CL35, CL39, CL41-CL48) and user gates (scope fork +
ruling, seed backup, PC hosted-fetch, real-machine
verdict) remain. The path is sequenced: 0.16.0 freeze
candidate, Pirbaba 0.13 compiler re-pin re-verifying
CL20-CL48, user checks, then the ruling.

Step 15 evidence (2026-12-22, package 0.17.0): B
Arg/Command buf shrink (80-word core + lazy extension,
build/parse/help ratios narrowed vs real clap, no API
change, impl methods 415 = 415), C fuzz round 4
(4119/4200 exact, remainder narrow COLUMNS<40 56 /
known-A vec occurrence 7 / dump-oracle 18; dynamic
1200/1200; robustness widening 1357/1400; template tag
algorithm upstream-exact with `{long_about}` literal as
a named breaking change), D elvish/powershell/help perf
(byte-identical; elvish large 0.66x, powershell large
0.70x, help large 0.44x vs real clap). Worker A
exactness residue (implicit-group occurrence,
required-vec spelling, help-usage positional, tmpl3
wrap) was flag-blocked and did not land. Merged
verification: in-binary 474/474, run_tests pass=186
fail=0, robustness 369/369, api-docs names=470
missing=0, static diff 90/90 grand diff 0; Step 12
regression runners not persisted and not re-run
(5123/5123 stands from Step 14). No new compiler
problems (CL49+: none). Verdict unchanged NOT_READY:
compiler gates (CL36 hard, CL40, CL30, CL20/CL28/CL35,
CL39, CL41-CL48), user gates (scope fork + ruling, seed
backup, PC hosted-fetch, real-machine verdict) and
worker A residue remain. The path is sequenced: 0.17.0
freeze candidate, Pirbaba 0.13 compiler re-pin
re-verifying CL20-CL48, user checks, then the ruling.

Step 15 residue evidence (2026-12-22, package 0.18.0):
worker A residue landed (A1 implicit-group occurrence
per run + required-vec missing spelling, A2 narrow
COLUMNS/help wrap incl. COLUMNS=0 real width and
help-usage required positional) plus B (Append
positional num_args(1) excess per value, usage
spelling render_arg_val, diff-harness build outside
tree). Fuzz round 4 4177/4200 (remaining 23
dump-oracle), dynamic 1200/1200, locale 300/300;
persisted regression runners (tools/fuzz-regress)
5123/5123 + derive 759/759 + round 3 4200/4200 on
both seeds (tmpl3 fixed). Merged verification:
in-binary 517/517, run_tests pass=186 fail=0,
robustness 369/369, api-docs names=470 missing=0,
static diff 90/90, zero tracked Python, impl methods
415 = 415. Named exactness breaks in CHANGELOG
0.18.0. No new compiler problems (CL49+: none).
Residue: dump-oracle 23, two-positional reservation
(low_index_mults), interrupted-react verification.
Verdict unchanged NOT_READY: compiler gates (CL36
hard, CL40, CL30, CL20/CL28/CL35, CL39, CL41-CL48)
and user gates (scope fork + ruling, seed backup, PC
hosted-fetch, real-machine verdict) remain. The path
is sequenced: 0.18.0 freeze candidate, Pirbaba 0.13
compiler re-pin re-verifying CL20-CL48, user checks,
then the ruling.

Step 16 evidence (2026-12-22, package 0.19.0): all
directions landed — A residue (two-positional
reservation low_index_mults, allow_missing_positional
/ value_terminator / Command args_override_self free
functions, interrupted-react verification with fixes),
B fuzz round 5 persisted (tools/fuzz-r5, 7 families
incl. rebuilt lost Step-14 derive shapes; seed
20261223 4009/4200 exact, remainder 191 dump-oracle;
dynamic 2100/2100), C fish perf (large 1.56x -> 0.84x
real clap, every shell <1x both trees, byte-identical),
D narrow suffix segment-wrap. Merged verification:
in-binary 568/568, run_tests pass=186 fail=0,
robustness 369/369, api-docs names=482 missing=0,
zero tracked Python, impl methods 415 = 415, round 4
4177/4200, regression 5123/5123. Named exactness
breaks in CHANGELOG 0.19.0. No new compiler problems
(CL49+: none). Residue: dump-oracle quirk, delimiter
interrupted-run count, value-terminator clearing,
required-positional ordering assert, subcommand alias
segment styling, per-arg-only allow_negative_numbers,
no HelpLong/HelpShort actions. Verdict unchanged
NOT_READY: compiler gates (CL36 hard, CL40, CL30,
CL20/CL28/CL35, CL39, CL41-CL48) and user gates
(scope fork + ruling, seed backup, PC hosted-fetch,
real-machine verdict) remain. The path is sequenced:
0.19.0 freeze candidate, Pirbaba 0.13 compiler re-pin
re-verifying CL20-CL48, user checks, then the ruling.

0.13 re-pin evidence (2026-12-22, package 0.20.0):
Pirbaba 0.13.0 adopted, floor >= 0.13. CL36 hard gate
lifted (cap 4096, verified), CL39/CL42/CL43/CL46
verified fixed, CL16 public env adopted. New compiler
gate CL49 (inline accessor miscompile, workaround
shipped, creator fix owed). Still unverified on 0.13:
CL30/CL32/CL38/CL44/CL45/CL47/CL48 + CL40 prebuilt
(flag-stopped, go-ahead owed); CL20/CL28/CL35 design
gates unchanged. Verification: in-binary 568/568,
run_tests pass=186, robustness 369/369, regression
5123/5123, derive 759/759, round 5 4009/4200 on
0.13.0. Verdict unchanged
NOT_READY: compiler gates (CL49, CL40, CL20/CL28/CL35,
unverified CL30/CL45/CL48) and user gates (scope fork
+ ruling, seed backup, PC hosted-fetch, real-machine
verdict) remain.

Step 17 evidence (2026-12-22, package 0.21.0, Pirbaba
0.13.1 floor): API gaps closed, fuzz r6 4186/4200 +
dynamic 2800/2800, in-binary 649/649, inline restored.
Compiler gates remaining: CL50 (f64 vec), CL51/CL40
(prebuilt), CL20/CL28/CL35/CL5/CL10 design gates,
CL38/CL47 partial. User gates unchanged (scope fork +
ruling, seed backup, PC hosted-fetch, real-machine
verdict). Verdict unchanged NOT_READY.

Step 18 evidence (2026-12-22, package 0.22.0, Pirbaba
0.13.1): perf large build 0.92x / medium build 2.88x
real clap, fuzz r7 4200/4200 both seeds + dynamic
3500/3500, robustness 435/435, in-binary 687/687.
Deviation closure flag-blocked (go-ahead owed).
Compiler gates remaining: CL50 (f64 vec), CL51/CL40
(prebuilt), CL20/CL28/CL35/CL5/CL10 design gates,
CL38/CL47 partial. User gates unchanged (scope fork +
ruling, seed backup, PC hosted-fetch, real-machine
verdict). Verdict unchanged NOT_READY.

Step 19 evidence (2026-12-23, package 0.24.0, Pirbaba
0.13.1): partials/man chains, residue closure
(empty long, index(0), multi-char short/delimiter),
medium perf build 1.94x / parse 2.37x / error 1.70x /
help 0.69x, fuzz r8 4200/4200 + dyn 4200/4200 +
locale 600/600, in-binary 830/830, robustness
435/435, api-docs 592/0. New compiler gate CL52
(1 MB module source cap, ~8.8 KB headroom).
Compiler gates remaining: CL50 (f64 vec), CL51/CL40
(prebuilt), CL52 (module cap), CL20/CL28/CL35/CL5/
CL10 design gates, CL38/CL47 partial. User gates
unchanged (scope fork + ruling, seed backup, PC
hosted-fetch, real-machine verdict). Verdict
unchanged NOT_READY.

Step 20 evidence (2026-12-23, package 0.25.0,
Pirbaba 0.13.1): CL52 split done (largest module
122,453 B), fuzz r9 4197/4200 + dyn 4900/4900,
in-binary 855/855, robustness 435/435. Compiler
gates remaining: CL50, CL51/CL40, CL52 (cap,
worked around), CL53 (no pub(crate) privacy),
CL20/CL28/CL35/CL5/CL10 design gates, CL38/CL47
partial. User gates unchanged. Verdict NOT_READY.

Step 21 evidence (2026-12-23, package 0.26.0,
Pirbaba 0.13.1): residue closed (ignerr,
empty-help, Debug table), fuzz r10 4200/4200
both seeds + dyn 5600/5600, regression
5123/5123 re-run, in-binary 915/915, robustness
435/435, medium build 1.77x real clap. Compiler
gates unchanged: CL50, CL51/CL40, CL52, CL53,
design gates, CL38/CL47 partial. User gates
unchanged. Verdict NOT_READY.

Step 22 evidence (2026-12-23, package 0.27.0,
Pirbaba 0.13.1): fuzz r11 4200/4200 + dyn
6300/6300 + locale 600/600, regression
5123/5123 + derive 759/759 + s14 4200/4200,
API gaps closed (hide_short/long_help,
required_if_eq*, requires_if*,
subcommand_precedence_over_arg,
dont_delimit_trailing_values,
disable_colored_help, getters, schema keys),
robustness 763/763, in-binary 1002/1002,
api-docs 687/0, Ir medium error -17.7%.
Compiler gates unchanged: CL50, CL51/CL40,
CL52, CL53, design gates, CL38/CL47 partial.
User gates unchanged. Verdict NOT_READY.

Step 23 evidence (2026-12-23, package 0.28.0,
Pirbaba 0.13.1): deferred API closed
(flatten_help render slice, _os family,
mut_args/mut_group, singular derive keys,
get_styles/Styles), fuzz r12 4200/4200 both
seeds + dyn 7000/7000 + locale 600/600,
regression 5123/5123 re-run, robustness
781/781, in-binary 1115/1115, api-docs 752/0,
Ir medium parse -15.26%. Named breaks:
mut_arg move-to-end, get_count semantics,
short('-') assert, derive help/short errors.
Compiler gates unchanged: CL50, CL51/CL40,
CL52, CL53, design gates, CL38/CL47 partial.
User gates unchanged (scope fork + ruling,
seed backup, PC hosted-fetch, real-machine
verdict). Verdict NOT_READY.

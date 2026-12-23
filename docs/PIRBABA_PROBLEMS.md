# Pirbaba problems faced building pirbaba-clap

Protocol: minimal repro, expected vs actual, version, severity,
workaround, right-sized agent count (triage 3 first). Parent
forwards to the Pirbaba creator chat; this repo never patches
the compiler. All on Pirbaba **0.11.0** unless stated.

## CL1 — No type alias, so 1:1:1 type names are impossible

- Repro:
  ```pirbaba
  kathamo Command { gopon st: songkhya }
  prokar Adesh = Command;   // also: type Adesh = Command;
  ```
- Expected: alias so `Command` / `Adesh` / `আদেশ` name one type
  (the 1:1:1 law applied to library types).
- Actual: `EN: syntax error` at `prokar`/`type` (aliases exist
  only inside traits).
- Severity: medium (every trilingual library hits it; pirbaba-gui
  worked around with three duplicate struct types).
- Workaround: type names stay clap's English
  (`Command`/`Arg`/`ArgMatches`); Banglish/Bangla get free
  constructor functions (`adesh_notun`, `আদেশ_নতুন`) returning
  the English-named type.
- Agents: 10–20 (parser + name resolution) after 3-agent triage.

## CL2 — Borrowing a temporary: "unknown name" diagnostic

- Repro:
  ```pirbaba
  dhoro f: Foo = Foo::notun(40).ne(&Foo::notun(1).jog(1));
  ```
  (`ne(&bodlano ami, o: &Foo)`)
- Expected: compile, or a located "cannot borrow temporary"
  diagnostic.
- Actual: `EN: unknown name` pointing at the `&`.
- Severity: medium (blocks the natural clap spelling
  `cmd.add_arg(&Arg::notun("name").long("name"))`; diagnostic misleads).
- Workaround: `cmd.arg_new("name").long("name")` registers first
  and returns the handle; `cmd.add_arg(&arg_var)` also works.
- Agents: 3 triage (diagnostic at minimum), 10–20 if temporaries
  should be borrowable for the call.

## CL3 — `Option<String>` / `Option<struct>` payload rejected

- Repro:
  ```pirbaba
  kaj nao(ok: bul) -> bikolpo<nijlekha> {
    dhoro bodlano s: nijlekha = nijlekha_notun();
    dhoro a: songkhya = nijlekha_shuru(&bodlano s);
    jodi ok { ferot kichu(s); }
    dhoro khali: bikolpo<nijlekha> = nei;
    ferot khali;
  }
  ```
- Expected: `Some(String)` return (clap's `get_one` shape).
- Actual: `EN: type mismatch` at `kichu(s)` (and at bare `nei`
  in return position). `folafol<Struct, songkhya>` does work.
- Severity: medium-high (getters everywhere need out-params).
- Workaround: `get_one(id, &bodlano out) -> bul`.
- Agents: 20 (enum payload composite support) after triage 3.

## CL4 — No forward function references

- Repro:
  ```pirbaba
  kaj mul() -> songkhya { ferot sahajjo(); }
  kaj sahajjo() -> songkhya { ferot 42; }
  ```
- Expected: compile (Rust-like item order freedom), or at least a
  diagnostic saying "defined later".
- Actual: `EN: unknown name` at the call.
- Severity: low-medium (forces strict definition ordering in a
  1500-line library; mutual recursion needs restructuring —
  `cl_parse` recursion on itself works, cross-function cycles
  are painful).
- Workaround: helpers ordered before callers; two reorder passes
  during Step 1.
- Agents: 10–20 (two-pass name collection) after triage 3.

## CL5 — No by-value `self` / struct parameters (builder shape)

- Repro:
  ```pirbaba
  bastobayon Foo { kaj jog(ami, x: songkhya) -> Foo { ... } }
  ```
- Expected: by-value builder chaining like clap/Rust.
- Actual: `EN: trait/impl/method error` (LANGUAGE.md documents
  the limit: no by-value self for struct/enum, composite params
  are `&Struct` only).
- Severity: medium for API-shape parity (known limit, logged
  because clap's whole builder API is by-value).
- Workaround: handle structs (one `songkhya`); `&bodlano ami`
  methods mutate the buffer and return a handle copy, so
  chaining still reads clap-like. Copies alias — documented.
- Agents: 30+ if by-value composite params/self are ever scoped;
  design gate first.

## CL6 — Library consumption needs package + fetch + vendor

- Repro: `examples/demo.prr` with `byabohar clap;` built directly
  (`pirbaba build examples/demo.prr`) → `EN: module not found`,
  even with `src/lib.prr` in the same repo.
- Expected: a same-repo library import path (or a diagnostic
  naming the package/dependency route).
- Actual: only `[dependencies] clap = { path = "../.." }` +
  `pirbaba fetch` (vendors a copy) + `pirbaba build` works.
- Severity: medium DX (every example/test needs its own package
  dir + toml; vendored copy can go stale during development —
  we `rm -rf vendor pirbaba.lock` before every build).
- Workaround: package-per-example layout (pirbaba-gui pattern);
  `examples/demo.prr` kept byte-identical to the package entry
  and diff-checked in tests.
- Agents: 10 (path-dependency freshness / workspace imports)
  after triage 3.

## CL7 — `onirapod` std accessors force wrapper boilerplate

- Repro: calling `nijlekha_tottho_thikana(&s)` (std string data
  ptr) or marking own helpers `onirapod kaj` then calling them
  from safe code → `EN: unsafe operation outside unsafe context`
  at every call site.
- Expected: a safe borrowed-bytes accessor in std
  (`nijlekha_lekha(&s) -> &lekha` exists but a raw ptr+len pair
  for FFI-style buffers does not), or unsafe-fn call ergonomics
  that don't infect all callers.
- Severity: low.
- Workaround: one safe wrapper `cl_nij_ptr` with an inner
  `onirapod` block; buffer helpers are safe fns with inner
  unsafe blocks.
- Agents: 3–10 (std API addition, 1:1:1).

## CL8 — Drop-check rejects ptr into a droppable local

- Repro (shape): build `"-x"` in a local `nijlekha one`, then
  `ferot bhul(ClapError { st: cl_unknown_arg_error(cmd, ptr(&one), 2, mittha) });`
  where the callee only reads the bytes and returns a handle.
- Expected: compile (no borrow escapes; callee signature takes
  `songkhya`).
- Actual: `EN: drop-check error: borrow stored in a droppable
  value may outlive its referent`.
- Severity: low (conservative check; workaround easy, message
  confusing because nothing stores the borrow in the type).
- Workaround: allocate the 2-byte buffer with `boraddo`.
- Agents: 3 triage to confirm intended conservatism.

## CL9 — install.sh still points at the pre-org repo name

- Repro: `curl -fsSL https://raw.githubusercontent.com/Pirbaba-lang/pirbaba-lang/main/install.sh`
  → script contains `REPO="turjaun985123/pirbaba-lang"`.
- Expected: `Pirbaba-lang/pirbaba-lang` after the 2026-12-20 org
  transfer (old name works only via GitHub redirect).
- Severity: low (redirect-dependent; breaks if the old name is
  ever reused).
- Workaround: none needed here; CI uses the org URL.
- Agents: 1 (one-line fix + release note).

## CL10 — No string-list literal / argv builder in std

- Repro: building `vektor<nijlekha>` for
  `try_get_matches_from` needs a 7-line push helper in every
  consumer/test (init, push-by-ref, reset). Same for reading
  argv as strings (`juktisomuho_sob` exists but the vec-of-String
  ergonomics around it are manual).
- Expected: e.g. a std helper to build `vektor<nijlekha>` from
  literals, 1:1:1. (Related to ripgrep R4, still open.)
- Severity: low-medium (test/API ergonomics).
- Workaround: `push()` helper in `tests/cases/main.prr`.
- Agents: 10 (with R4, one args/string-list std slice).

## CL11 — Released 0.11.0 reserves `arg`/`jukti` as names; local build does not

- Repro (released v0.11.0 from install.sh, CI run 50653071758):
  ```pirbaba
  bastobayon Command {
    kaj arg(&bodlano ami, a: &Arg) -> Command { ... }
    kaj jukti(&bodlano ami, a: &Arg) -> Command { ... }
  }
  // also any parameter/variable named `arg`
  ```
- Expected: method names are contextual (LANGUAGE.md in the
  current tree documents exactly that for builtin names, R23).
- Actual: released 0.11.0: `EN: reserved word: 'arg' is a
  keyword/builtin and cannot be used as a name` (same for
  `jukti`). The local `~/workspace/pirba/pirbaba` binary — also
  reporting `pirbaba 0.11.0` — accepts all of it. Same version
  string, different language.
- Severity: high for API parity (clap's central method is
  literally `.arg(...)`; Banglish `.jukti(...)` likewise), and
  the version-string collision makes local-vs-CI divergence
  invisible until CI.
- Workaround: method renamed `add_arg` / `jukti_dao`; internal
  variables renamed. Verified against the released compiler
  installed locally, not just the workspace binary. When a
  release ships the R23 contextual-names fix, `.arg()` can be
  restored as an alias.
- Agents: 3 triage (is a 0.11.1/0.12 release with R23 planned?)
  + version-string discipline (dev builds should not report the
  released version number).

## CL12 — No method overload by parameter type (breaks 1:1:1 out-params)

- Repro (shape): two methods on one impl differing only by
  out-param type —
  ```pirbaba
  kaj get_one(&ami, id: &lekha, out: &bodlano nijlekha) -> bul { ... }
  kaj get_one(&ami, id: &lekha, out: &bodlano String) -> bul { ... }
  ```
- Expected: overload resolution by parameter type, so English
  `String`, Banglish `nijlekha` and Bangla `নিজলেখা` callers all
  use the same clap method name.
- Actual: trait/impl/method error on released 0.11.0. The three
  owned-string types are distinct structs (CL1), so one name
  cannot serve all three languages.
- Severity: medium-high for the 1:1:1 law (every library with
  string out-params hits it).
- Workaround: Banglish keeps the plain name
  (`get_one(id, &bodlano nijlekha)`), English gets a suffix
  (`get_one_string(id, &bodlano String)`), Bangla gets a Bangla
  method name (`একটা_নাও(id, &বদলানো নিজলেখা)`).
- Agents: 10–20 (overload resolution or a unified string type)
  after 3-agent triage.

## CL13 — `fn(&str) -> bool` cannot be a method parameter

- Repro (shape):
  ```pirbaba
  kaj value_parser_custom(&bodlano ami, f: fn(&lekha) -> bul) -> Arg { ... }
  ```
- Expected: a custom-validator function pointer taking a string
  slice, like clap's `value_parser` closure.
- Actual: closure/async-form error on released 0.11.0.
  `fn(songkhya, songkhya) -> songkhya` (raw ptr, len) as a method
  parameter does compile and can be stored/called via
  `fn_code`/`fn_env` + `call_ptr3`.
- Severity: medium (custom validators are a headline clap
  feature; raw ptr/len is unsafe-feeling API for consumers).
- Workaround: `value_parser_custom(fn(ptr, len) -> i64)`,
  nonzero = valid; `value_parser_custom_msg` adds the message.
- Agents: 10 (fn-type parameters with slice/struct params).

## CL14 — Six-argument-word call cap forces context-buffer packing

- Repro (shape): a helper with 7+ scalar parameters, or fewer
  when fat types (`&lekha`, `&nijlekha`) count as 2 words each.
- Expected: ordinary multi-parameter helpers, or a diagnostic
  suggesting a struct/context parameter.
- Actual: compile error at the cap on released 0.11.0; the
  parser's value-consumption helper had to be repacked to take a
  context buffer.
- Severity: low-medium (internal code shape, not consumer API).
- Workaround: pack parameters into a word buffer / struct handle.
- Agents: 3 triage (is the cap ABI-fundamental or raisable?).

## CL15 — No `\x1b` / `\e` / `\u{...}` escapes; unknown escapes silently drop the backslash

- Repro: `"\x1b[1m"`, `"\e[1m"`, `"\u{1b}[1m"` in a string
  literal.
- Expected: ESC byte in the string, or a compile error naming
  the unsupported escape.
- Actual: on released 0.11.0 the backslash is silently dropped,
  producing literal `x1b[1m` / `e[1m` / `u{1b}[1m` — wrong output
  with no diagnostic.
- Severity: medium (silent corruption; ANSI colour is the
  obvious victim, any escape user is exposed).
- Workaround: emit byte 27 via `bait_jog(out, 27)`.
- Agents: 3–10 (escape support + error on unknown escapes).

## CL16 — No public ptr/len env lookup; library relies on std-internal `env_i_get`

- Repro (shape): look up an environment variable whose name is
  a ptr/len pair from a builder buffer, respecting the env
  overlay (`poribesh_bosao` / `env_set`).
- Expected: a public std function taking ptr/len or a slice.
- Actual: public API is `&lekha`-shaped; the ptr/len form
  `env_i_get` is std-internal but reachable because std is
  spliced into the program. Depending on an undocumented
  internal is fragile.
- Severity: low-medium.
- Workaround: call `env_i_get` directly; note the dependency.
- Agents: 3 (std API addition, 1:1:1).

## CL17 — Reserved builtin names block natural API aliases

- Repro: a method named `jukti_gona` (Banglish for an
  argument-count getter) — reserved for argc. Same family as
  CL11 (`arg`/`jukti` on the release).
- Expected: contextual names — builtin names usable as method
  names where unambiguous.
- Actual: reserved-word error on released 0.11.0.
- Severity: low (one alias dropped), but it is the same root
  cause as CL11.
- Workaround: no `jukti_gona` alias; `get_arguments_count` only.
- Agents: covered by CL11's contextual-names fix.

## CL18 — `fn_code(f)` / `fn_env(f)` move behaviour differs by position

- Repro (shape):
  ```pirbaba
  dhoro a: songkhya = store(fn_code(f), fn_env(f));  // fails: f moved
  dhoro code: songkhya = fn_code(f);
  dhoro env: songkhya = fn_env(f);                   // works
  ```
- Expected: same behaviour in both positions, or a diagnostic
  explaining the move.
- Actual: direct call arguments move `f` on first use; local
  extraction works.
- Severity: low.
- Workaround: extract to locals first (done in
  `value_parser_custom`).
- Agents: 3 triage.

## CL19 — No wrapping arithmetic and no u64 type: u64 values trap

- Repro: accumulate a u64 decimal (`18446744073709551615`) in a
  signed word with `n = n * 10 + digit`.
- Expected: wrapping arithmetic, a u64 type, or checked ops
  returning a value — something a `value_parser!(u64)` equivalent
  can be built on.
- Actual: Pirbaba arithmetic traps on signed overflow
  (exit 101, silent), so the naive accumulation crashes the
  program instead of producing the u64 bit pattern. There is no
  u64 type to hold the result either; `get_one_u64` must return
  the signed-word bit pattern.
- Severity: medium (any u64/hash/bit-pattern work hits it; the
  trap is silent — no message, exit 101 only).
- Workaround: accumulate in 32-bit hi/lo halves and reassemble
  the bit pattern; unsigned compare via sign-bit flip.
- Agents: 10–20 (wrapping ops and/or unsigned types) after
  3-agent triage; at minimum a trap message naming overflow.

## CL20 — No derive/attribute/reflection surface for libraries

- Repro: attempt a clap-derive equivalent —
  annotate a struct, generate a parser.
- Expected: attributes a library/compiler can read, an
  expansion step, or field reflection (see
  [DERIVE_DESIGN.md](DERIVE_DESIGN.md) for the exact asks).
- Actual: on released 0.11.0 a derive keyword exists but there
  is no usable user-facing derive/attribute macro system and no
  library-visible reflection.
- Severity: medium for clap parity (derive is clap's most-used
  API); it is a compiler feature, not a library bug.
- Workaround: schema→builder codegen (Step 3: Pirbaba tool in
  `tools/derive/`, `examples/derive/`).
- Agents: design gate first (30+ if scoped); schema fields map
  1:1 onto future derive attributes.

## CL21 — Mutable globals are English-only (`static mut`)

- Repro: a Banglish mutable global for library mode state
  (colour mode, long-help mode).
- Expected: 1:1:1 spelling for mutable statics.
- Actual: `static mut` (i64/bool only, unsafe access) works;
  the Banglish form does not on released 0.11.0.
- Severity: low.
- Workaround: English `static mut` + Banglish wrapper functions
  with inner `onirapod` blocks.
- Agents: 3 (keyword table / parser parity).

## CL22 — `folafol<StructWithOwnedFields, E>` rejected; struct return works

- Repro (shape): `kaj f() -> folafol<GreetArgs, songkhya>` where
  `GreetArgs` has owned `nijlekha` fields. Returning `GreetArgs`
  directly compiles; wrapping it in `folafol<...>` is a type
  mismatch on released 0.11.0. Same family as CL3
  (`Option<String>` payload).
- Expected: Result payload of any struct type, or a diagnostic
  naming the restriction.
- Severity: medium (blocks the natural derive `try_parse() ->
  Result<Args, Error>` shape).
- Workaround: generated `*_try_parse_from(argv, &mut out) ->
  folafol<bul, ClapError>` with field-wise fill.
- Agents: 10 (owned-payload enum/Result codegen), shared with CL3.

## CL23 — Borrowing an owned field of a nested struct is rejected

- Repro (shape): `&bodlano g.add.file`, `lekha_mil(&g.add.file,
  ...)`, `nijlekha_chhapao(&args.root.name)` where the inner
  field is an owned `nijlekha` — all type mismatch on released
  0.11.0. Passing `&bodlano out.add` to a helper taking
  `&bodlano SubArgs` compiles, but reading the nested owned
  field still fails.
- Expected: nested field borrow like flat field borrow
  (`&args.name` works).
- Severity: medium (blocks nested derive struct form:
  `args.add.file`).
- Workaround: generated struct flattens subcommand fields
  (`add_present`, `add_file`).
- Agents: 10 (nested place-expression borrow checking/codegen).

## CL24 — No owned-string to `&lekha` view; no std write-bytes file API

- Repro (shape): write a generated `nijlekha` buffer to a file,
  or pass it where `&lekha` is expected. There is no
  `nijlekha_lekha`-style view function in std, and
  `fail_lekho(path, content)` requires `&lekha` content.
- Expected: a borrow view of an owned string as `&lekha`, and/or
  a write-bytes file API taking ptr/len (1:1:1).
- Severity: medium (any program generating text and writing it
  out hits this; the derive tool needed raw syscalls).
- Workaround: unsafe syscalls with `nijlekha_tottho_thikana`.
- Agents: 3–5 (std API addition, 1:1:1).

## CL25 — `vektor<nijlekha>` shallow storage + Drop frees shared buffers

- Repro (shape): push a `nijlekha` into a `vektor<nijlekha>`,
  let the original go out of scope, then read the stored copy —
  storage is shallow and `nijlekha` Drop frees the shared
  buffer, so the stored string dangles/corrupts. Returning a
  shallow copy has the same hazard.
- Expected: move semantics on push/return (source emptied), or
  a compile error, or documented deep-copy behaviour.
- Severity: high (silent memory corruption in ordinary-looking
  code; the derive tool's schema store corrupted until every
  store/get deep-copied).
- Workaround: deep-copy on store and on get, zero shallow
  copies before scope exit.
- Agents: 10–20 (move/Drop semantics for owned types in
  containers), after 3-agent triage with a minimal repro.

## CL26 — Struct field cap is exactly 8; ninth field is a syntax error

- Repro: a `kathamo` with 9 fields — syntax error at the ninth
  field on released 0.11.0; 8 fields compile.
- Expected: no small fixed cap, or a diagnostic naming the cap.
- Severity: medium (generated derive structs for real CLIs
  exceed 8 fields immediately).
- Workaround: derive tool errors clearly past 8 fields instead
  of emitting uncompilable code; split the schema.
- Agents: 5–10 (raise/remove the cap; check ABI/codegen
  assumptions behind it).

## CL27 — Scalar `&mut` out-parameter assignment rejected

- Repro (shape): `kaj f(out: &bodlano songkhya) { out = 1; }` —
  assignment to immutable variable on released 0.11.0, although
  field-wise fill through `&mut out.field` works for structs.
- Expected: write-through for scalar out-parameters, or a
  diagnostic suggesting the return-value form.
- Severity: low (helpers return values instead).
- Workaround: return-value helpers.
- Agents: 3 triage; may share root cause with CL23 place rules.

## CL28 — Macro system: no repetition, no literal-token arguments

- Repro (released 0.11.0, both measured Step 4):
  `macro_rules! sum { ($($x:expr),*) => { 0 } }` with
  `sum!(1,2,3)` — "macro error: unknown macro, wrong argument
  count, bad definition or expansion too deep". And a clap-style
  literal-token call `arg!(--name)` expands to `--name` in
  expression position — "unknown name" at the call site.
- Expected: repetition fragments (`$($x),*`) and/or token-tree
  arguments, so a library can offer clap's
  `arg!(-n --name <NAME> "help")` spelling; at minimum a
  diagnostic naming which macro feature is unsupported instead
  of the generic macro error.
- Actual: textual macros work for fixed-arity expression
  arguments (multi-arm, exported across `use`, Banglish
  `makro` all measured working Step 4), and pirbaba-clap ships
  `command!`/`arg!` in that form; variadic/repetition and
  literal-token forms are not expressible.
- Severity: low-medium (blocks exact clap macro spelling and
  any variadic builder macro; fixed-arity workaround exists).
- Workaround: fixed-arity arms up to the needed count, string
  expressions instead of literal flag tokens.
- Agents: 5–10 (macro repetition/token-tree grammar + expansion),
  after 3-agent triage of the macro expander.

## CL29 — `prokar` is a reserved word; natural Banglish names collide

- Repro (released 0.11.0, measured Step 4):
  `impl S { fn prokar(&self) -> i64 { return 1; } }` —
  "reserved word: 'prokar' is a keyword/builtin and cannot be
  used as a name; rename it" (trilingual diagnostic, good).
- Expected: contextual keywords (same family as CL11 `arg`/
  `jukti`), or a published reserved-word list library authors
  can check before naming a public API.
- Actual: `prokar` (প্রকার, "type/kind" — the natural Banglish
  name for a ValueEnum variant method) cannot be a method name;
  renamed to `dhoron` in pirbaba-clap. Same class as CL11.
- Severity: low (rename works; cost is API naming churn and
  1:1:1 asymmetry when the natural word is taken).
- Workaround: synonym names (`dhoron`, `maner_prokar`).
- Agents: shared with CL11 (contextual names); 1–3 for a
  published reserved list.

## CL30 — Macro body containing `let` + `use std;` segfaults the compiler

- Repro (released 0.11.0, measured Step 4, exit 139):
  ```pirbaba
  use std;
  macro m { () => { let q: i64 = 99; } }
  fn main() -> i64 { m!() return 0; }
  ```
  `pirbaba build` segfaults with no diagnostic. Same for
  `let mut` and Banglish `dhoro`. Without `use std;` the same
  program gives a clean hygienic error instead.
- Expected: expansion works (hygiene renames the local), or a
  diagnostic — never a compiler crash.
- Actual: SIGSEGV in the released compiler. This blocks any
  macro needing a temporary local, e.g. a `command!` that
  registers several args (pirbaba-clap's handle pattern needs
  a binding per arg).
- Severity: high (compiler crash on ordinary macro code).
- Workaround: expression-only macros; caller pre-binds every
  handle (what pirbaba-clap's `command!`/`arg!` do).
- Agents: 5–10 (macro expansion/hygiene + std splice
  interaction), after 3-agent triage with the repro above.

## CL31 — Drop-check false positive on field assignment from a borrowing call

- Repro (shape, released 0.11.0, measured Step 4 B):
  `out.token_present = m.get_one("token", &bodlano tmp);`
  where `out` is a `&bodlano` struct parameter and `tmp` a
  local — "drop-check error: borrow stored in a droppable
  value may outlive its referent". Binding first
  (`dhoro got: bul = m.get_one(...); out.token_present = got;`)
  compiles.
- Expected: the scalar `bul` result carries no borrow; both
  forms compile, or the diagnostic explains the distinction.
- Severity: low-medium (workaround is one extra binding;
  generated code hits it in present-flag fill).
- Workaround: bind-then-assign (applied in derive codegen).
- Agents: 3–5 triage (drop-check place/call analysis).

## CL32 — `vektor_dhokao` truncates `doshomik64` elements

- Repro (shape, released 0.11.0, measured Step 4 B): push
  `1.5` into a `vektor<doshomik64>` with `vektor_dhokao`
  (by value), read back `4.94e-324` (int-truncated bits);
  `2.5` reads back `9.88e-324`. `vektor_dhokao_dhar(&vec, &v)`
  is correct.
- Expected: by-value push stores the f64 bit pattern, or a
  compile error for float elements.
- Severity: medium-high (silent data corruption in ordinary
  container code; same family as CL25).
- Workaround: always `vektor_dhokao_dhar` for f64 vectors
  (applied in derive codegen).
- Agents: 5–10 (generic container element storage), shared
  triage with CL25.

## CL33 — f64 byte-parse locals corrupt beside a live `vektor<doshomik64>` local

- Repro (shape, released 0.11.0, measured Step 4 B): an
  inline byte-parse loop for f64 in a function that also
  holds a live `vektor<doshomik64>` local parsed `1.5` as
  `5.5` (first digit doubled). The same parse in a helper
  function, or without the vector local, is correct. Root
  cause not proven; local slot allocation suspected.
- Expected: parse result independent of unrelated locals.
- Severity: medium-high (silent wrong numbers; hard to
  suspect from the symptom).
- Workaround: parse in a helper function (applied in derive
  codegen as `<prefix>_f64_value`).
- Agents: 10 (codegen local allocation), after 3-agent
  triage to minimize the repro.

## CL34 — No distinct byte-string type; no std UTF-8 validator

- Repro (shape): offer clap's `get_one::<String>` vs
  `get_one::<OsString>` distinction. Pirbaba `String`/
  `nijlekha` is already a byte string and `&lekha` has no
  enforced UTF-8 invariant, so the distinction is library
  convention only. Std also has no `utf8_valid` function;
  pirbaba-clap hand-rolled a strict validator (overlong/
  surrogate/range checks) for InvalidUtf8 semantics.
- Expected: a byte-string type (or UTF-8 invariant on
  `&lekha`), and a std UTF-8 validation function in 1:1:1.
- Severity: low-medium (library workaround exists; every
  CLI/file library will re-roll the validator).
- Workaround: parser-kind convention + in-library validator.
- Agents: 3–5 (std validator); type-level distinction is a
  design gate.

## CL35 — No compile-time env/manifest access for macros

- Repro (shape): clap's zero-arg `command!()` reads name/
  version/author/about from the consumer's manifest
  (`crate_name!`/`crate_version!`/…). Pirbaba macros have no
  `env!`-equivalent and no manifest access, so
  `command!("demo", "1.0", "About")` must spell everything.
- Expected: compile-time env/manifest macros in 1:1:1.
- Severity: low (spelling cost only).
- Workaround: explicit macro arguments.
- Agents: 3–5 (macro env/manifest surface), shared with CL28.

## CL36 — Total impl-method cap (~512 incl. std) with misleading syntax error

- Repro (released 0.11.0, measured Step 5): a program whose
  spliced modules declare more than ~512 impl methods in
  total (std included) fails with `syntax error` pointing at
  an unrelated `}` (in pirbaba-clap: `lib.prr:9281:4`, a line
  that is not even a brace in the source; expanded-source
  line mapping is off). Minimal shape: `byabohar std;` plus
  one struct with 430 one-line methods fails, 400 passes.
  pirbaba-clap 0.4.0 (398 lib methods) had headroom for only
  ~13 more methods; +14 dummy methods on any type (or split
  across types) breaks the build, +30 dummy free functions
  is fine. This is presumably the same fixed table family
  as the prebuilt `.prlib` caps (512-entry table; publish
  --prebuilt segfaults above 256 KiB, see Step 5 F).
- Expected: no fixed total-method cap, or at minimum a
  diagnostic naming the cap and the count.
- Severity: high for library growth (every large library
  hits it; symptom points nowhere near the cause).
- Workaround: ship secondary API as free functions instead
  of methods (applied Step 5: `clap_value_family`,
  `clap_is_sequence_width`, `clap_arg_default_value_os_add`,
  man section renderers, …). Net method growth Step 5: +12.
- Agents: 5–10 (compiler table sizing + diagnostics),
  shared triage with the prebuilt-publish caps.

## CL37 — No public cwd / ptr-len filesystem + env-remove in std

- Repro (shape, Step 5 dynamic completions): upstream dynamic
  completion needs getcwd (completer absolutisation), directory
  listing and stat on dynamically built paths, and removing the
  trigger variable from the environment. Released 0.11.0 std
  has no cwd function at all; `dir_kholo` takes `&lekha` only
  (unusable for dynamic paths, CL24); no public ptr/len
  dir-listing/stat/env-remove. Same family as CL16/CL24.
- Expected: public 1:1:1 std surface for cwd, dir listing,
  stat and env removal accepting dynamic strings.
- Severity: medium (every tool/library touching dynamic paths
  or env hits it).
- Workaround: std internals `fs_i_dir_open/next/close`,
  `fs_i_stat`, `env_i_remove`, raw `systemcall(79)` getcwd —
  mirroring existing `env_i_get`/`cl_exit` patterns. Fragile:
  internals are not a stable API.
- Agents: 3–5 (std surface), shared with CL16/CL24.

## CL38 — Array literals capped at 256 elements; no static arrays; arrays not function parameters

- Repro (released 0.11.0, measured Step 6):
  ```pirbaba
  byabohar std;
  kaj mul() -> songkhya {
    dhoro t: [songkhya; 257] = [0, 1, 2, /* … 257 elements … */];
    ferot t[0];
  }
  ```
  256 elements compile; 257 fails with
  `EN: array index out of bounds` pointing at the literal —
  there is no index expression anywhere near it. Companion
  gaps in the same family:
  ```pirbaba
  sthir T: [songkhya; 3] = [1, 2, 3];   // const error
  kaj f(t: [songkhya; 3]) -> songkhya { ferot t[0]; }  // type mismatch
  ```
- Expected: large constant tables (unicode-width ranges,
  generated data) as one static/const array, passable to a
  lookup function; or at minimum a diagnostic naming the
  256-element cap.
- Actual: cap is exactly 256 with a misleading diagnostic;
  no static/const arrays; arrays cannot be parameters, so a
  table cannot be factored into a shared lookup either.
- Severity: medium (every library embedding a data table
  hits it; pirbaba-clap's full unicode-width 0.2.3 table
  needed 7 chunked 255-element literals with duplicated
  binary-search code per chunk, rebuilt on every call).
- Workaround: chunk tables into ≤255-element literals behind
  range dispatch (Step 6 width table, exhaustively verified
  against unicode-width 0.2.3, 0 differing codepoints).
- Agents: 5–10 (compiler table sizing + const arrays),
  shared triage with CL36's fixed-table family.

## CL36 update (Step 6) — headroom is now exactly zero

- pirbaba-clap 0.5.0 sits exactly at the impl-method cap:
  adding **one** more method (Step 6
  `Command::next_display_order`) breaks the build with the
  same misleading `syntax error` at an unrelated `}`.
  Removing it restores the build. All Step 6 API
  (next_display_order, get_matches_mut,
  try_get_matches_from_mut, custom completers, static
  candidates, PathCompleter, short aliases) therefore ships
  as free functions (`clap_*`), not methods. This is now
  the single largest API-shape constraint on the library:
  upstream method-shaped surface cannot be mirrored until
  the cap lifts.

## CL39 — std env lookup opens /proc/self/environ on every call (Step 7)

- Minimal shape: any program calling env lookup in a loop
  (pirbaba-clap help rendering: COLUMNS + NO_COLOR checks
  per arg line). `strace -c` on 5000 help renders:
  29,007 open/read/close triples (~6 per render), 70,446
  failing ioctls (terminal size probes).
- Expected: env read once (cached snapshot + overlay), or a
  public cached lookup; terminal size/tty cached per process
  or cheap.
- Actual: `env_i_get` reads /proc/self/environ whole on
  every call (std/env.prr). Help rendering was ~53x slower
  than real clap largely for this reason.
- Severity: medium-high for CLI libraries (every render/
  parse pays file I/O); also surprising side effect surface.
- Workaround: render/parse-scoped cache in pirbaba-clap
  (COLUMNS/NO_COLOR/tty computed once per render/parse);
  help ~53x -> ~6x vs real clap measured.
- Agents: 3-5 (std env caching + overlay invalidation).

## CL11 update (Step 7) — fixed in Pirbaba 0.12.0

- `arg`/`jukti` unreserved; `.arg()` restored in
  pirbaba-clap 0.7.0, repro-verified against released
  0.12.0 (2026-12-21). Package now requires Pirbaba >= 0.12.

## CL36 update (Step 7) — lean imports regain headroom

- Cap still present in 0.12 (CL28-CL37 queued for 0.13).
  pirbaba-clap switched to lean std imports
  (alloc/io/vec/string/unicode/file/fs/env/process):
  consumer probe full-`std` = 0 dummy methods build,
  lean = 45+ build (50 fails). Library binary halved
  (1,310,720 -> 618,496 B). Method-shaped API still cannot
  grow under full std; free functions remain the surface.

## CL40 — prebuilt publish failure is undiagnosable (Step 8)

- Repro (released Pirbaba 0.12.0): `pirbaba publish
  --prebuilt` on pirbaba-clap 0.8.0 into a throwaway
  local registry prints only `error: source published
  but prebuilt build failed`, exit 1, no reason string,
  no failing target/file. Retry misleadingly claims a
  corrupt existing artifact.
- Controls: a tiny library publishes prebuilt for all
  5 targets; clap-like features in isolation (size,
  method count, macros, statics, imports) pass. The
  trigger inside the real library cannot be bisected
  without a diagnostic.
- Expected: the underlying build error (target, file,
  compiler message) surfaced by publish.
- Severity: high for the reusable-prebuilt-library goal
  (the main package target): failure is silent.
- Workaround: source-only signed publish (consumers
  rebuild). Agents: 2-4 (error propagation in publish).

## CL24 update (Step 8) — fixed in Pirbaba 0.12.0

- `nijlekha_lekha(&s) -> &lekha` and
  `fail_lekho_bait(path, ptr, len)` exist in released
  0.12.0 std, repro-verified. Dynamic-id lookup no
  longer needs the raw-syscall workaround.

## CL36 update (Step 8) — full std + clap does not build

- On 0.12.0: lean-import consumer headroom is exactly
  45 methods (46th fails, misleading `syntax error`).
  A consumer importing full `std` plus clap fails to
  build with **zero consumer code** — lean imports are
  mandatory, not just headroom-saving.

## CL30 update (Step 8) — still segfaults on 0.12.0

- Macro body with `let` + `use std;` still segfaults
  the released 0.12.0 compiler (exit 139), English and
  Banglish forms. Without `use std;` it now compiles
  (hygiene works). CL20/CL28/CL35/CL39 also re-verified
  still-blocked on 0.12.0 in Step 8.

## CL41 — `pirbaba fetch` no diagnostic on recursive vendor copy (Step 9)

- Found during the Step 9 1.0 audit: copying a consumer
  tree that already contains `vendor/clap/` (the library
  itself, recursively) and running `pirbaba fetch` fails
  with only `cannot read dependency files: clap` — no
  path, no reason, no hint that a stale/recursive vendor
  tree is the cause. The copy had grown to 442 MB before
  the failure was understood.
- Expected: fetch names the offending path/reason (same
  diagnostic family as CL40 publish silence).
- Severity: medium (consumer confusion, disk blow-up in
  scripted copies). Workaround: `rm -rf vendor
  pirbaba.lock` before fetch (run_tests.sh does this).
- Version: released Pirbaba 0.12.0. Agents: 1 (audit).

## CL42 — invalid-UTF8 argv exit code 125 on GitHub runner (Step 9)

- Robustness suite wired into CI (Step 9) measured:
  demo with invalid-UTF8 argv (`-n $'\xff\xfeabc'`,
  `--$'\xff'`, subcommand positional `$'\xff'`) prints
  the correct library error (`error: invalid UTF-8 was
  detected...`) but the process exits **125** on the
  GitHub Actions runner, vs **2** locally with the same
  released Pirbaba 0.12.0 and same source. CI run
  50789686182, robustness 315/318 (only these three).
- Library exit path is `systemcall(60, 2, ...)`; 125 is
  not produced by library code. Suspect runtime/std
  argv handling or runner `timeout` interaction.
- Severity: medium (exit-code contract). Workaround:
  robustness script accepts 125 for the three named
  invalid-UTF8 cases only, documented in-script.
- Agents: 1 (CI wiring).

## CL43 — `pirbaba build` does not refresh vendor/ on path-dep change (Step 10)

- Observed repeatedly (Steps 9–10 bench/fuzz harnesses):
  editing a path dependency's `src/lib.prr` and running
  `pirbaba build` in the consumer either builds against
  the stale `vendor/<dep>/` copy or fails with a checksum
  mismatch; the only reliable refresh is `rm -rf vendor
  pirbaba.lock && pirbaba fetch` (run_tests.sh does this)
  or manually copying the file into vendor/ and clearing
  `.pirbaba-cache`.
- Expected: build detects path-dep content change and
  re-vendors (or names the stale file + the refresh
  command). Same diagnostic family as CL40/CL41.
- Severity: medium (silent stale-code builds are worse
  than loud failures; bench numbers can silently measure
  the old library). Version: released Pirbaba 0.12.0.
  Agents: 1-2.

## CL16/CL37 update (Step 10) — one more std-internal dependency

- The overlay-aware env/tty cache (Step 10 perf) also
  calls std-internal `env_i_overlay_find` to validate the
  cache against overlay entries, alongside the existing
  `env_i_get` use. A public ptr/len env lookup + overlay
  query (CL16) and a cached env snapshot (CL39) would
  remove both internal dependencies; until then a std
  rename in 0.13 can break the library build.

## CL44 — thread stack overflow segfaults/hangs, no guard page (Step 11)

- Observed (consumer stress, Pirbaba 0.12.0): recursive
  parse of a deeply nested subcommand tree inside a
  `thread_spawn` thread (256 KiB stack) works to depth
  ~540, segfaults (exit 139) at ~560, and hangs spinning
  at 580-800 instead of trapping cleanly. Same tree on
  the main thread parses to depth 5000. Build phase is
  fine; it is parse recursion (~470 B/level).
- Expected: stack overflow traps cleanly (guard page /
  stack check) with a diagnostic, never silent
  corruption or an infinite spin. Any recursive consumer
  code in a thread hits this, not just clap.
- Severity: medium-high (hang/corruption vs clean
  error). Library mitigation today: documented depth
  guidance (~500 in threads). Version: released
  Pirbaba 0.12.0. Agents: 2-3.

## CL45 — boraddo zeroed-memory contract broken (Step 12 remainder)

- Observed (Pirbaba 0.12.0, perf profiling): memory from
  the bump allocator (`boraddo`) is not reliably zeroed
  despite the std contract comment. Pristine library,
  large tree (1000 opts/300 subs), bash completion
  generation x20 in one process: output shrank 4,528 B
  within 20 iterations (garbage words read as counts).
  With ~150 KB extra allocations/iteration a fresh Arg
  buffer carried garbage `aliases_n` (word 48 =
  6.5x10^18) and trapped. Library now zeroes buffers
  explicitly in `cl_buf_notun` (cost ~0.2 ms/it large
  build), restoring byte-identical output.
- Expected: allocator honours the documented zero
  contract, or the contract is removed from std docs so
  consumers zero defensively. Any consumer trusting
  zeroed allocs is silently corrupt today.
- Severity: high (silent corruption). Version: released
  Pirbaba 0.12.0. Agents: 2-4.

## CL46 — allocator gettid syscall per allocation (Step 12 remainder)

- Observed: strace of large-tree parse = 6,909 `gettid`
  calls / 3 iterations (~2,300/iteration) from
  `alloc_lock`. Caching the tid (or a lock-free fast
  path for the owning thread) would cut parse/build
  constants across all Pirbaba programs.
- Severity: medium (performance). Version: released
  Pirbaba 0.12.0. Agents: 1-2.

## CL47 — signed-overflow trap has no diagnostic / no wrapping spelling (Step 12 remainder)

- Observed: hash code had to mask under 2^57 because
  signed overflow traps exit 101 with no diagnostic
  naming the operation. A wrapping-arithmetic spelling
  (or at least a located trap message) would help
  hash/lexer code. Related CL19 (no wrapping arithmetic).
- Severity: low-medium. Version: released Pirbaba
  0.12.0. Agents: 1-2.

## CL48 — out-param deref assignment segfaults (Step 14, candidate)

- Observed in-library (Pirbaba 0.12.0, Step 14 fuzz
  fixes): a helper taking a `&bodlano songkhya`
  out-param and assigning through the deref
  (`*tp = ...`) segfaulted (exit 139) on every
  template help render. Rewriting the helper to return
  the length instead fixed it; the shipped library does
  not contain the pattern.
- Not isolated to a minimal repro outside the library
  (isolation attempt blocked on std API naming), so
  this is logged as observed-in-library, needing
  creator-chat isolation before it counts as proven.
  Related family: CL27 (scalar `&mut` out-param
  assignment rejected — this shape compiled, then
  crashed at runtime).
- Expected: either the deref assignment works, or the
  compiler rejects it with a diagnostic; never a
  segfault. Severity: high if isolated (silent crash),
  candidate until then. Version: released Pirbaba
  0.12.0. Agents: 1-2 to isolate, then fix.

## CL49 — shorashori (inline) word accessors miscompile on 0.13.0 (re-pin)

- Observed (released Pirbaba 0.13.0, 2026-12-22 re-pin):
  pristine pirbaba-clap 0.19.0 on 0.13.0 renders
  `--debug <debug>` (SetTrue action lost), does not
  enforce required args, in-binary cases segfault/killed,
  ranged parser bounds read garbage
  (`2 is not in 4988559..=1`). Same tree on 0.12.0 is
  byte-identical green (568/568).
- Minimal repro isolated outside the library: a struct
  handle with chained builder methods writing word fields
  through a `shorashori kaj wset(buf, idx, v)` wrapping
  `onirapod { lekho64(buf, idx, v) }`. On 0.12.0:
  `a9=1 b12=1 b6=5`. On 0.13.0: `a9=488652816 b12=0
  b6=5` (required/action writes lost or shifted; the
  `&lekha` help write survives). Making `wset`
  non-inline fixes the repro on both versions. In the
  library the extension-field writes additionally landed
  shifted by one word (range_lo garbage, range_hi = lo).
- Workaround shipped in clap 0.20.0: drop `shorashori`
  from the nine word accessors (`cl_w/cl_wset/cl_b/
  cl_bset/cl_aw/cl_awset/cl_cw/cl_cwset/cl_set_lekha`)
  and copy parameters to locals in `cl_aw/cl_cw/
  cl_awset/cl_cwset`. Result byte-identical: in-binary
  568/568, run_tests pass=186, robustness 369/369 on
  0.13.0. Perf cost of lost inlining not yet measured.
- Expected: inline functions compile to the same
  semantics as non-inline. Severity: high (silent
  miscompile of safe-looking code; every consumer using
  shorashori setters is at risk). Version: released
  Pirbaba 0.13.0 (regression vs 0.12.0). Agents: 1-2.
  Restore inline in clap only when a released compiler
  passes this repro.

## Step 17 verification on released Pirbaba 0.13.1 (2026-12-22)

Checksum-verified tarball (SHA256 a72e571a...663fd).
Repro-verified: CL49 FIXED (inline restored in 0.21.0,
floor >= 0.13.1), CL30 FIXED (expression-position macro
let still clean-rejects), CL44 FIXED (guard-page trap
exit 139 in 0.021s, no diagnostic; sized spawn works),
CL45 FIXED (churn probe 0 nonzero; clap keeps explicit
zeroing because arena epoch memory is reused, not
because boraddo is untrusted), CL48 FIXED (English and
Banglish out-param deref exit 42). CL32 STILL BROKEN
changed form (f64 vec push int-truncates: 1.5/2.5/-3.25
read back 1/2/-3) — see CL50. CL38 PARTIAL (literal cap
lifted to >=1024; static array and array parameter
still reject). CL47 PARTIAL (trilingual trap message,
exit 101; no location/operation, no wrapping spelling).
Design gates unchanged: CL20 (builtin derives exist,
library derive absent), CL28, CL35, CL5, CL10.
CL40 PARTIAL: reason codes surface, but clap-sized
prebuilt publish still fails — see CL51.

## CL50 — no working f64 vec push on 0.13.1 (Step 17)

- Observed: `vektor_dhokao` by value truncates
  doshomik64 to songkhya (CL32 changed form), and the
  documented workaround `vektor_dhokao_dhar(&bodlano v,
  &bodlano x)` with x: doshomik64 fails to compile:
  `error at std/vec.prr:354:48 EN: type mismatch` at
  `vektor_bhitor_shunno(x)`, build exit 1. Control
  vektor<songkhya> by-ref works. So on 0.13.1 there is
  no working way to push an f64 into vektor<doshomik64>
  through either API. Severity: medium. Agents: 1.

## CL51 — publish --prebuilt reason 16 undocumented asm size limit (Step 17)

- Observed: `pirbaba publish --prebuilt` on clap
  (855 KB lib.prr) exit 1: `source published but
  prebuilt build failed (reason 16: asm transform
  failed, target 0)`, zero .prlib. Synthetic no-std
  repro: 75 fns x 120 statements passes (5 targets),
  110 fns reason 16, 200 fns reason 15 documented asm
  size cap. Reason 16 is an undocumented transform
  buffer/size limit below the documented cap; error
  names no fn/file/size/limit. Retry into existing
  version still claims corrupt artifact. Tiny library
  prebuilt flow works end-to-end (5/5 targets, consumer
  proof). Expected: name limit+size, or raise/stream
  transform buffer. Severity: high for reusable-prebuilt
  goal. Agents: 2-4.

## CL52 — 1 MB module source cap, misleading error (Step 19)

- Observed: integrated src/lib.prr at 1,003,057 bytes
  fails every consumer build on Pirbaba 0.13.1 with
  `error at 10:1 EN: module too large or nested too
  deep` (the import line), exit 1. Each worker tree
  alone (<=982,489 bytes) built fine; trimming
  comments to 991,197 bytes builds and passes
  830/830. So there is an undocumented ~1,000,000-byte
  per-module source cap; the error names no file,
  size, or limit, and points at the import line.
  Workaround Step 20: split into src/clap/*.prr modules (largest 122,453 B); formerly keep lib.prr under cap (comments
  trimmed; ~8.8 KB headroom at 0.24.0). Expected:
  raise/stream the cap, or name file+size+limit.
  Severity: high for large single-module libraries.
  Agents: 1 (integrator).

## CL53 — no pub(crate)/friend field privacy (Step 20)

- Observed (Pirbaba 0.13.1): field privacy `gopon`
  is per defining file, no crate/friend form
  (LANGUAGE.md section 4). Minimal repro: struct
  with `gopon st` in a.prr, `w.st` read in b.prr
  -> private field error rc=1. A multi-module
  library whose modules read handle fields must
  drop privacy entirely (pirbaba-clap Step 20:
  11 handle structs, 687 .st accesses), making
  the field consumer-reachable/forgeable.
  Workaround: dropped `gopon`, documented treat
  as internal. Expected: pub(crate)-style or
  module-group privacy. Severity: medium.
  Agents: 1-2.

## CL54 — `bool`/`string` reserved words block exact method names (Step 24)

- Observed (Pirbaba 0.13.1): defining
  `kaj bool(&ami) -> ValueParser` in an impl fails
  compile with `reserved word: 'bool' is a keyword/
  builtin and cannot be used as a name`; same for
  `string`. Upstream clap has `ValueParser::bool()`
  and `ValueParser::string()` constructors, so the
  exact 1:1 API name is unreachable.
  Workaround shipped: `bool_parser`/`string_parser`
  (trilingual aliases unaffected). Expected: allow
  reserved words as method names after `.`/`::`
  (Rust does), or a raw-identifier escape.
  Severity: low (naming only). Agents: 1.

## CL55 — Bangla/English std type split blocks trilingual vec forms (Step 25, candidate)

`নিজলেখা`/`ভেক্টর<নিজলেখা>` and `nijlekha`/
`vektor<nijlekha>` are distinct types with no implicit
conversion, so a Bangla method cannot forward a
`&বদলানো ভেক্টর<নিজলেখা>` out-param to the English
`&bodlano vektor<nijlekha>` implementation (type
mismatch at the call). Scalar string out-params work
around it with a tmp + `cl_nij_to_bn` copy (the library's
standing pattern), but vec out/in params have no cheap
bridge, so vec-shaped API (Step 25 try_get_occurrences/
try_get_raw/try_remove_many/try_remove_occurrences,
Error get_strings/insert_strings/insert_styleds,
PossibleValue aliases) ships English+Banglish only.
Minimal repro: a `কাজ` method taking
`out: &বদলানো ভেক্টর<নিজলেখা>` whose body calls an
English method taking `&bodlano vektor<nijlekha>` with
that argument fails `type mismatch` on Pirbaba 0.13.1.
Ask: type alias / unification of the Bangla and English
spellings of std types (or a documented conversion), so
1:1:1 surface does not need per-shape bridges.

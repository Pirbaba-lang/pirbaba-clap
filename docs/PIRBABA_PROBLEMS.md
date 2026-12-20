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

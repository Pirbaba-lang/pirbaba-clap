# Pirbaba 0.12 re-pin checklist (pirbaba-clap)

**EXECUTED in Step 7 (2026-12-21).** Pirbaba 0.12.0 was
published 2026-12-21T07:38:48Z mid-step; tarball
checksum-verified (SHA256SUMS OK), installed fresh,
`pirbaba version` = 0.12.0. `.arg()` repro passed and was
restored (CL11 fixed); whole repo built on released 0.12
(stricter borrow + `vektor_nao_dhar` move-out absorbed);
package 0.7.0 requires Pirbaba >= 0.12. Release notes:
CL28–CL37 dogfood fixes NOT in 0.12 (queued 0.13), so
CL36/CL28/CL30/CL35/CL20 workarounds stay. Prebuilt
`.prlib` caps lifted (>256 KiB, 2048 fns) — retried at
0.7.0 publish. The checklist below is kept as the record
of what was verified.

When 0.12 is released:

1. Confirm the release: `gh release list --repo
   Pirbaba-lang/pirbaba-lang`, read its notes, install it fresh
   outside this repo, `pirbaba version` must print 0.12.x.
2. Restore `.arg()` spelling (CL11): add `Command.arg(&Arg)`
   (and Bangla/Banglish equivalents if the names are free),
   keep `add_arg`/`arg_new` as aliases. Compile a repro using
   `.arg(...)` against the released compiler before claiming it.
3. Re-check each workaround with a minimal repro compiled
   against the released 0.12 compiler — do not assume a fix
   shipped because it was in pirbaba-lang main:
   - CL11 `arg`/`jukti` reserved names (above).
   - CL12 no method overloads (`_string` suffixes stay unless
     overloads really work).
   - CL19 wrapping arithmetic / u64 type (typed getters).
   - CL22 `folafol<StructWithOwnedFields, E>` (derive
     `try_parse` shape).
   - CL23 nested owned-field borrow (derive flattening).
   - CL24 owned-string `&lekha` view / write-bytes API
     (derive tool syscalls).
   - CL25 `vektor<nijlekha>` shallow storage + Drop (deep-copy
     discipline in derive tool and accessors).
   - CL26 struct field cap 8 (derive chunked structs; if the
     cap is lifted, direct struct form may replace chunking —
     keep accessors either way so user code does not break).
   - CL27 scalar `&mut` out-parameter assignment.
   - CL28 macro repetition / literal-token arguments
     (`arg!(-n --name <NAME>)` spelling).
   - CL29 `prokar` reserved word (ValueEnum `dhoron` rename).
   - CL30 macro body `let` + `use std;` segfault (re-proved
     exit 139 on 0.11.0 in Step 5).
   - CL31/CL32/CL33 f64 literal/arithmetic corruption cases.
   - CL34/CL35 compile-time env/manifest access (zero-arg
     `command!()`; no `env!` in 0.11.0 LANGUAGE.md).
   - CL36 total impl-method cap ~512 incl. std (Step 5:
     secondary API is free functions; if lifted, method
     spellings may be added back as aliases, keeping the
     free functions).
   - Dev-compiler stricter `&`/`&mut` checking: 0.12.0-dev
     rejected `vektor_dhokao_dhar(out, &s)` in this library
     (registry scout, Step 5). Build the whole repo with the
     released 0.12 compiler before re-pinning; fix call sites
     only in ways that also compile on 0.11.0, or accept a
     hard re-pin.
4. Remove only the workarounds whose repro now passes; update
   `docs/PIRBABA_PROBLEMS.md` entries with the verified version,
   `docs/PARITY.md`, README, CHANGELOG.
5. Bump package version, run the full suite locally on the
   released 0.12 compiler, fresh-directory consume check, push
   once, watch CI to the end, report the CI run id and the
   Pirbaba version CI actually used.

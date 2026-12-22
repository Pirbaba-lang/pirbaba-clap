# Pirbaba 0.13 re-pin record (pirbaba-clap)

**EXECUTED 2026-12-22.** Pirbaba 0.13.0 interim release
published 2026-12-22T11:00:26Z (commit `bb82e5a2`, tarball
`pirbaba-0.13.0-linux-x86_64.tar.gz` 1,094,737 B, SHA256
`4b881562866b77cae6fe90aeed68436e2f109321fd0caa279763195cdcf67ffb`,
fresh-install gate passed; NOT 1.0). Tarball downloaded and
checksum-verified locally, installed beside 0.12.0,
`pirbaba version` = 0.13.0. Package 0.20.0 requires
Pirbaba >= 0.13; 0.19.0 is the last 0.12-compatible release.
CI floor raised 0.12 -> 0.13 (still latest-unpinned above
the floor, version printed in the log).

## The blocker found first: CL49 (new, 0.13.0 regression)

Pristine 0.19.0 library on released 0.13.0 is broken:
`--debug` rendered as a value-taking option, required args
not enforced, in-binary cases killed/segfaulting, ranged
parser reading garbage bounds (`2 is not in 4988559..=1`).
Root shape isolated: `shorashori` (inline) word accessors
miscompile on 0.13.0. Minimal repro (required/action
builder chain over an inline `lekho64` setter) passes on
0.12.0 (`a9=1 b12=1`) and fails on 0.13.0 (`a9=488652816
b12=0`); making the setter non-inline fixes it. In the
library, dropping `shorashori` from the nine accessors
(`cl_w/cl_wset/cl_b/cl_bset/cl_aw/cl_awset/cl_cw/cl_cwset/
cl_set_lekha`) plus local copies of the parameters in
`cl_aw/cl_cw/cl_awset/cl_cwset` restores byte-identical
behaviour. See CL49 in docs/PIRBABA_PROBLEMS.md. Restore
inline only when a released compiler passes the repro.

## Per-CL verification on released 0.13.0

Verified by repro (worker B, scratch probes; evidence in
the re-pin report):

- CL36 method cap: FIXED. Cap 512 -> 4096 with a real
  diagnostic. Full std + 2000 dummy methods builds; exact
  headroom 3988 (full std) / 4042 (lean clap imports).
  Inferred consumer headroom with clap's 415 methods:
  ~3627 extra impl methods (lean). Lean imports kept for
  binary size, no longer mandatory for headroom.
- CL39 env re-read: FIXED. Base environment cached in
  std; strace 200 lookups = 200 `/proc/self/environ` opens
  on 0.12, 1 on 0.13.
- CL16 ptr/len env: FIXED (public `poribesh_nao_thikana`
  / `poribesh_stor_obostha_thikana` adopted in
  `cl_env_nao` / `cl_overlay_achhe`).
- CL42 invalid-UTF8 exit: FIXED via adoption —
  `cl_exit` now calls `prokriya_ber_hao` (process_exit,
  exit_group) instead of raw syscall 60.
- CL43 vendor refresh: FIXED. Editing a path dependency
  and running plain `pirbaba build` auto-refetches;
  0.12 served the stale vendor copy.
- CL46 gettid per alloc: FIXED. strace mutex loop:
  9000 gettid on 0.12, 1 on 0.13 (TLS-cached).
- CL41 fetch diagnostic: CHANGED/PARTIAL. Recursive
  vendor shape fetches clean (vendor/ excluded), but
  missing-path-dep diagnostic still names no path.
- CL37 cwd/fs: CHANGED/PARTIAL. Public `bortoman_dir`,
  `dir_bodlao`, `failtottho_nijlekha` exist; no Banglish
  dynamic dir-list, no ptr/len stat/env-remove. Library
  keeps `fs_i_*` internals for dir listing; residual
  logged.
- CL44 family: `thread_spawn_sized` + guard pages +
  thread-local slots new in 0.13 (sized probe depth-2000
  on 8 MiB stack passes; unknown name on 0.12). Library
  thread tests pass unchanged.

NOT verified this re-pin (execution-risk flag stopped the
repro worker; exact go-ahead returned to the user, not
routed around): CL30, CL32, CL38, CL44 (original
overflow shape), CL45, CL47, CL48, and the still-open
design gates CL20/CL28/CL35/CL5/CL10. Release notes claim
CL30/CL32/CL38/CL44/CL45/CL47/CL48 fixed; that claim is
NOT independently verified here. Consequences kept
honest: defensive zeroing (CL45) stays, no native derive
/ literal `arg!` / zero-arg `command!()` is faked.

NOT verified: CL40 prebuilt `.prlib` publish retry (same
flag). 0.20.0 publishes source-only signed, as before.

## Verification (merged tree, Pirbaba 0.13.0)

- In-binary 568/568 (568 kept, 0 changed/removed/new).
- run_tests pass=186 fail=0; robustness 369/369;
  API-docs names=482 missing=0; zero tracked Python.
- Fuzz regression 5123/5123, derive 759/759, round 5
  4009/4200 (191 dump-oracle, identical to 0.12.0),
  dynamic 2100/2100, locale 300/300, round 4
  4177/4200, r4 dynamic 1200/1200. Measured
  trees/seeds only.

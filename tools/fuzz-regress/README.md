# Fuzz regression runners — Steps 12/13/14 (persisted Step 15 residue)

Seeded differential harnesses vs real clap 4.6.10
(`~/workspace/clap-upstream` checkout beside the repo's
parent, path deps; Rust side is tooling only, never
shipped; no Python). Byte-exact stdout/stderr/exit plus
canonical matches dump. These runners previously lived
only in scratch (`~/workspace/s14-scratch/regress`), which
is why the Step 12 regression 5123 could not be re-run at
Step 15; they are now in-repo so it can.

```sh
sh tools/fuzz-regress/run.sh [s12|s13dyn|s13derive|s14|all]
```

- `s12` — Step 12 static harness, 9 trees, seed 20261221
  (also verified 424242 and harness default 331538):
  **4200 cases**.
- `s13dyn` — Step 13 dynamic completion: **923 cases**.
  Regression **5123 = 4200 + 923**.
- `s13derive` — Step 13 derive trees: **759 cases**.
- `s14` — Step 14 round 3, 7 trees x 600 (derive3
  excluded as in the original run), fresh seed 777001:
  **4200 cases**. Harness-default seed 333332 also
  4200/4200 since Step 15 residue A2 fixed the tmpl3
  `help help` COLUMNS=40 wrap divergence (was
  4199/4200).

Caveats carried from the scratch recovery: Step 12
original/expansion seed values were not recorded
numerically in docs; the dynamic fixture was recreated
(the original `/tmp/s13-fixture-e` was gone) — both sides
run in the same fixture, but file-candidate contents may
differ from the original. The Step 14-remainder derive
fuzz runner (2400 new shapes; 199 implicit-group + 86
required-vec + 2 help-usage divergences) was **not**
recovered — it is not in this repo; those shapes are
covered by in-binary assertions and `tools/fuzz-r4`
vecpos. Measured trees/seeds only — not universal parity.

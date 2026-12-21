# Diff harness — pirbaba-clap vs real clap 4.6.10

Byte-compares pirbaba-clap output against real clap
(clap_builder / clap_complete / clap_mangen path dependencies
on a local clap-upstream checkout) for the same command trees.

Trees: `demo`, `headings`, `groups`, `override`, `styled`.
Outputs per tree: `help`, `longhelp`, `man`, `version`, `err`,
`bash`, `zsh`, `fish`, `elvish`, `powershell`, and `-after`
variants of the five shells (help rendered before generate,
which changes the help-subcommand shape upstream — Step 5
matches both forms).

```sh
sh tools/diff-harness/run.sh demo headings groups override styled
# TOTAL pairs=75 exact=75 grand_diff=0
```

Requirements: a clap checkout at `~/workspace/clap-upstream`
(path deps in `Cargo.toml` are relative: `../../../clap-upstream`),
cargo (offline; `is_executable` is stubbed locally because the
real crate is not in the offline cache — only
`ValueHint::ExecutablePath` filtering depends on it, and that
case is not claimed upstream-exact), and the released Pirbaba
compiler at `~/.local/bin/pirbaba`.

This harness is a local exactness tool, not part of CI
(CI has no clap-upstream checkout). Diff count is the number
of `diff` lines starting with `<` or `>`; stdout bytes and
exit codes are compared.

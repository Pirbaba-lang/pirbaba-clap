// Step 13 worker E runner: dynamic completion (dyn2/ext2/multi2),
// derive trees (d1/d2 static+parse+dynamic), styled+locale
// robustness (pr only). Usage: s13run <ref> <pr> [dyn|derive|robust|all]
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Case {
    name: String,
    tree: String,
    mode: String,
    argv0: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

fn run_one(bin: &str, case: &Case, fixture: &str) -> (Vec<u8>, Vec<u8>, i32) {
    let mut cmd = Command::new(bin);
    cmd.arg0(&case.argv0)
        .args(&case.args)
        .current_dir(fixture)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture)
        .env("COLUMNS", "100")
        .env("S13_TREE", &case.tree)
        .env("S13_MODE", &case.mode)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in &case.env {
        cmd.env(k, v);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return (Vec::new(), format!("spawn error: {e}").into_bytes(), -998),
    };
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t1 = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = so.read_to_end(&mut v);
        v
    });
    let t2 = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = se.read_to_end(&mut v);
        v
    });
    let deadline = Instant::now() + Duration::from_secs(5);
    let code = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(-999),
            Ok(None) => {
                if Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break -997; // timeout
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(_) => break -996,
        }
    };
    (t1.join().unwrap_or_default(), t2.join().unwrap_or_default(), code)
}

const SHELLS: [&str; 5] = ["bash", "zsh", "fish", "elvish", "powershell"];

// one callback context in all five shells; words include bin word0,
// index = cursor word position
fn dyn_cb(cases: &mut Vec<Case>, name: &str, tree: &str, index: usize, words: &[&str]) {
    for shell in SHELLS {
        let mut env: Vec<(String, String)> = vec![("COMPLETE".into(), shell.into())];
        match shell {
            "bash" => {
                env.push(("_CLAP_COMPLETE_INDEX".into(), index.to_string()));
                env.push(("_CLAP_IFS".into(), "\u{b}".into()));
            }
            "zsh" => {
                env.push(("_CLAP_COMPLETE_INDEX".into(), index.to_string()));
                env.push(("_CLAP_IFS".into(), "\n".into()));
            }
            "elvish" => {
                env.push(("_CLAP_COMPLETE_INDEX".into(), index.to_string()));
                env.push(("_CLAP_IFS".into(), "\\n".into()));
            }
            _ => {}
        }
        let mut args: Vec<String> = vec!["--".into()];
        args.extend(words.iter().map(|s| s.to_string()));
        cases.push(Case {
            name: format!("{name}/{shell}"),
            tree: tree.into(),
            mode: "dyn".into(),
            argv0: "demo".into(),
            args,
            env,
        });
    }
}

fn dyn_cases() -> Vec<Case> {
    let mut c: Vec<Case> = Vec::new();
    // ---- dyn2 contexts ----
    let ctx: Vec<(&str, usize, Vec<&str>)> = vec![
        ("dyn2/root-empty", 1, vec!["demo", ""]),
        ("dyn2/root-dash", 1, vec!["demo", "-"]),
        ("dyn2/root-dashdash", 1, vec!["demo", "--"]),
        ("dyn2/root-long-m", 1, vec!["demo", "--m"]),
        ("dyn2/root-long-mode", 1, vec!["demo", "--mode"]),
        ("dyn2/root-v", 1, vec!["demo", "-v"]),
        ("dyn2/root-W", 1, vec!["demo", "-W"]),
        ("dyn2/root-x", 1, vec!["demo", "-x"]),
        ("dyn2/root-m", 1, vec!["demo", "-m"]),
        ("dyn2/root-p", 1, vec!["demo", "p"]),
        ("dyn2/root-pos", 1, vec!["demo", "pos-"]),
        ("dyn2/mode-empty", 2, vec!["demo", "--mode", ""]),
        ("dyn2/mode-f", 2, vec!["demo", "--mode", "f"]),
        ("dyn2/mode-s", 2, vec!["demo", "--mode", "s"]),
        ("dyn2/mode-shared", 2, vec!["demo", "--mode", "shared"]),
        ("dyn2/mode-hid", 2, vec!["demo", "--mode", "hid"]),
        ("dyn2/mode-a", 2, vec!["demo", "--mode", "a"]),
        ("dyn2/mode-with", 2, vec!["demo", "--mode", "with"]),
        ("dyn2/mode-uni", 2, vec!["demo", "--mode", "uni"]),
        ("dyn2/mode-eq-empty", 1, vec!["demo", "--mode="]),
        ("dyn2/mode-eq-f", 1, vec!["demo", "--mode=f"]),
        ("dyn2/pick-empty", 2, vec!["demo", "--pick", ""]),
        ("dyn2/pick-f", 2, vec!["demo", "--pick", "f"]),
        ("dyn2/pick-second", 3, vec!["demo", "--pick", "first", ""]),
        ("dyn2/pick-third", 4, vec!["demo", "--pick", "first", "second", ""]),
        ("dyn2/pick-eq", 1, vec!["demo", "--pick=f"]),
        ("dyn2/echo-empty", 2, vec!["demo", "--echo", ""]),
        ("dyn2/echo-ab", 2, vec!["demo", "--echo", "ab"]),
        ("dyn2/echo-static", 2, vec!["demo", "--echo", "static"]),
        ("dyn2/both-empty", 2, vec!["demo", "--both", ""]),
        ("dyn2/both-p", 2, vec!["demo", "--both", "p"]),
        ("dyn2/both-eq-c", 1, vec!["demo", "--both=c"]),
        ("dyn2/bothstatic-empty", 2, vec!["demo", "--bothstatic", ""]),
        ("dyn2/bothstatic-s", 2, vec!["demo", "--bothstatic", "s"]),
        ("dyn2/delim-empty", 2, vec!["demo", "--delim", ""]),
        ("dyn2/delim-red-comma", 2, vec!["demo", "--delim", "red,"]),
        ("dyn2/delim-red-g", 2, vec!["demo", "--delim", "red,g"]),
        ("dyn2/delim-eq", 1, vec!["demo", "--delim=red,"]),
        ("dyn2/delimcust-empty", 2, vec!["demo", "--delimcust", ""]),
        ("dyn2/delimcust-red-comma", 2, vec!["demo", "--delimcust", "red,"]),
        ("dyn2/eq-empty", 2, vec!["demo", "--eq", ""]),
        ("dyn2/eq-eq", 1, vec!["demo", "--eq="]),
        ("dyn2/eq-eq-p", 1, vec!["demo", "--eq=p"]),
        ("dyn2/mmm-empty", 2, vec!["demo", "-m", ""]),
        ("dyn2/mmm-attached", 1, vec!["demo", "-ms"]),
        ("dyn2/mmm-long", 2, vec!["demo", "--mmm", "s-"]),
        ("dyn2/patharg-empty", 2, vec!["demo", "--patharg", ""]),
        ("dyn2/patharg-a", 2, vec!["demo", "--patharg", "a"]),
        ("dyn2/patharg-beta", 2, vec!["demo", "--patharg", "beta/"]),
        ("dyn2/patharg-dot", 2, vec!["demo", "--patharg", ".h"]),
        ("dyn2/patharg-tilde", 2, vec!["demo", "--patharg", "~/"]),
        ("dyn2/patharg-space", 2, vec!["demo", "--patharg", "with"]),
        ("dyn2/filearg-empty", 2, vec!["demo", "--filearg", ""]),
        ("dyn2/dirarg-empty", 2, vec!["demo", "--dirarg", ""]),
        ("dyn2/hintarg-empty", 2, vec!["demo", "--hintarg", ""]),
        ("dyn2/exearg-empty", 2, vec!["demo", "--exearg", ""]),
        ("dyn2/exearg-s", 2, vec!["demo", "--exearg", "s"]),
        ("dyn2/glob-empty", 2, vec!["demo", "--glob", ""]),
        ("dyn2/hiddenopt-empty", 2, vec!["demo", "--hiddenopt", ""]),
        ("dyn2/hiddenopt-h", 2, vec!["demo", "--hiddenopt", "h"]),
        ("dyn2/stdioarg-empty", 2, vec!["demo", "--stdioarg", ""]),
        ("dyn2/stdioarg-a", 2, vec!["demo", "--stdioarg", "a"]),
        ("dyn2/stdioarg-dash", 2, vec!["demo", "--stdioarg", "-"]),
        ("dyn2/cdarg-empty", 2, vec!["demo", "--cdarg", ""]),
        ("dyn2/cdarg-i", 2, vec!["demo", "--cdarg", "i"]),
        ("dyn2/cdarg-sub", 2, vec!["demo", "--cdarg", "inner.txt"]),
        ("dyn2/prefixarg-empty", 2, vec!["demo", "--prefixarg", ""]),
        ("dyn2/prefixarg-p", 2, vec!["demo", "--prefixarg", "pre-"]),
        ("dyn2/pos-then-empty", 2, vec!["demo", "pos-one", ""]),
        ("dyn2/run-empty", 2, vec!["demo", "run", ""]),
        ("dyn2/run-dash", 2, vec!["demo", "run", "-"]),
        ("dyn2/run-level-empty", 3, vec!["demo", "run", "--level", ""]),
        ("dyn2/run-level-l", 3, vec!["demo", "run", "--level", "l"]),
        ("dyn2/run-glob", 3, vec!["demo", "run", "--glob", ""]),
        ("dyn2/run-file", 3, vec!["demo", "run", "alpha.txt", ""]),
        ("dyn2/alias-r-empty", 2, vec!["demo", "r", ""]),
        ("dyn2/alias-execute-l", 2, vec!["demo", "execute", "--l"]),
        ("dyn2/deep-empty", 2, vec!["demo", "deep", ""]),
        ("dyn2/deep-inner-empty", 3, vec!["demo", "deep", "inner", ""]),
        ("dyn2/deep-opt", 4, vec!["demo", "deep", "inner", "--deepopt", ""]),
        ("dyn2/secret-empty", 2, vec!["demo", "secret-sub", ""]),
        ("dyn2/secret-opt", 3, vec!["demo", "secret-sub", "--sopt", ""]),
        ("dyn2/help-empty", 2, vec!["demo", "help", ""]),
        ("dyn2/help-run", 3, vec!["demo", "help", "run", ""]),
        ("dyn2/help-deep", 3, vec!["demo", "help", "deep", ""]),
        ("dyn2/help-deep-inner", 4, vec!["demo", "help", "deep", "inner", ""]),
        ("dyn2/verbose-mode", 3, vec!["demo", "--verbose", "--mode", ""]),
        ("dyn2/mode-then-pick", 4, vec!["demo", "--mode", "fast", "--pick", ""]),
        ("dyn2/unknown-empty", 2, vec!["demo", "--unknown", ""]),
        ("dyn2/escaped-empty", 2, vec!["demo", "--", ""]),
        ("dyn2/xyz-empty", 2, vec!["demo", "xyz", ""]),
        ("dyn2/mid-cursor", 2, vec!["demo", "--mode", "", "--verbose"]),
        ("dyn2/mid-cursor-sub", 2, vec!["demo", "run", "", "--force"]),
        ("dyn2/cluster-vm", 1, vec!["demo", "-vm"]),
        ("dyn2/negative", 1, vec!["demo", "-1"]),
    ];
    for (n, i, w) in &ctx {
        dyn_cb(&mut c, n, "dyn2", *i, w);
    }
    // ---- ext2 contexts ----
    let ctx: Vec<(&str, usize, Vec<&str>)> = vec![
        ("ext2/root-empty", 1, vec!["demo", ""]),
        ("ext2/root-e", 1, vec!["demo", "e"]),
        ("ext2/root-extdash", 1, vec!["demo", "ext-"]),
        ("ext2/root-ext-one", 1, vec!["demo", "ext-one"]),
        ("ext2/root-al", 1, vec!["demo", "al"]),
        ("ext2/root-alpha", 1, vec!["demo", "alpha"]),
        ("ext2/root-help-word", 1, vec!["demo", "help"]),
        ("ext2/root-ext-hid", 1, vec!["demo", "ext-hid"]),
        ("ext2/root-dash", 1, vec!["demo", "-"]),
        ("ext2/root-dashdash", 1, vec!["demo", "--"]),
        ("ext2/root-n", 1, vec!["demo", "--n"]),
        ("ext2/name-empty", 2, vec!["demo", "--name", ""]),
        ("ext2/config-empty", 2, vec!["demo", "--config", ""]),
        ("ext2/run-empty", 2, vec!["demo", "run", ""]),
        ("ext2/run-config", 3, vec!["demo", "run", "--config", ""]),
        ("ext2/alias-r-empty", 2, vec!["demo", "r", ""]),
        ("ext2/remote-empty", 2, vec!["demo", "remote", ""]),
        ("ext2/remote-add-empty", 3, vec!["demo", "remote", "add", ""]),
        ("ext2/remote-add-https", 3, vec!["demo", "remote", "add", "https://"]),
        ("ext2/remote-add-config", 3, vec!["demo", "remote", "add", "--config", ""]),
        ("ext2/plug-empty", 2, vec!["demo", "plug", ""]),
        ("ext2/plug-p", 2, vec!["demo", "plug", "p"]),
        ("ext2/plug-plug-one-empty", 3, vec!["demo", "plug", "plug-one", ""]),
        ("ext2/plug-inner-empty", 3, vec!["demo", "plug", "inner", ""]),
        ("ext2/plug-popt", 3, vec!["demo", "plug", "--popt", ""]),
        ("ext2/plug-config", 3, vec!["demo", "plug", "--config", ""]),
        ("ext2/ext-then-empty", 2, vec!["demo", "frobnicate", ""]),
        ("ext2/ext-deep-empty", 3, vec!["demo", "frobnicate", "--deep", ""]),
        ("ext2/help-empty", 2, vec!["demo", "help", ""]),
        ("ext2/help-plug", 3, vec!["demo", "help", "plug", ""]),
        ("ext2/verbose-empty", 2, vec!["demo", "--verbose", ""]),
        ("ext2/escaped-ext", 2, vec!["demo", "--", "ext-one", ""]),
    ];
    for (n, i, w) in &ctx {
        dyn_cb(&mut c, n, "ext2", *i, w);
    }
    // ---- multi2 contexts (word0 varies) ----
    let ctx: Vec<(&str, usize, Vec<&str>)> = vec![
        ("multi2/busybox-empty", 1, vec!["busybox", ""]),
        ("multi2/busybox-l", 1, vec!["busybox", "l"]),
        ("multi2/busybox-dash", 1, vec!["busybox", "-"]),
        ("multi2/ls-empty", 1, vec!["ls", ""]),
        ("multi2/ls-dash", 1, vec!["ls", "-"]),
        ("multi2/ls-sort-empty", 2, vec!["ls", "--sort", ""]),
        ("multi2/ls-sort-s", 2, vec!["ls", "--sort", "s"]),
        ("multi2/ls-path-a", 1, vec!["ls", "a"]),
        ("multi2/ls-all-empty", 2, vec!["ls", "--all", ""]),
        ("multi2/cp-empty", 1, vec!["cp", ""]),
        ("multi2/cp-mode-empty", 2, vec!["cp", "--mode", ""]),
        ("multi2/cp-mode-f", 2, vec!["cp", "--mode", "f"]),
        ("multi2/cp-src-empty", 2, vec!["cp", "src", ""]),
        ("multi2/echo-empty", 1, vec!["echo", ""]),
        ("multi2/echo-h", 1, vec!["echo", "h"]),
        ("multi2/echo-hello-empty", 2, vec!["echo", "hello", ""]),
        ("multi2/secret-empty", 1, vec!["secret", ""]),
        ("multi2/secret-x", 2, vec!["secret", "--x", ""]),
        ("multi2/unknown-empty", 1, vec!["unknown", ""]),
        ("multi2/help-empty", 1, vec!["help", ""]),
        ("multi2/dot-ls-sort", 2, vec!["./ls", "--sort", ""]),
        ("multi2/bin-ls-sort", 2, vec!["/bin/ls", "--sort", ""]),
        ("multi2/ls-exe-sort", 2, vec!["ls.exe", "--sort", ""]),
        ("multi2/empty-word0", 1, vec!["", ""]),
        ("multi2/demo-empty", 1, vec!["demo", ""]),
        ("multi2/busybox-ls-empty", 2, vec!["busybox", "ls", ""]),
        ("multi2/busybox-ls-sort", 3, vec!["busybox", "ls", "--sort", ""]),
    ];
    for (n, i, w) in &ctx {
        dyn_cb(&mut c, n, "multi2", *i, w);
    }
    // ---- registration variants ----
    let reg_variants: Vec<(&str, Option<&str>, Option<&str>)> = vec![
        ("default", None, None),
        ("comp-space-quote", None, Some("/opt/my demo/demo's bin")),
        ("comp-empty", Some("my-demo"), Some("")),
        ("bin-space", Some("my demo"), None),
        ("bin-quote-dollar", Some("my'demo$x"), None),
        ("bin-backslash", Some("my\\demo"), None),
        ("bin-unicode", Some("ডেমো"), None),
        ("bin-empty", Some(""), None),
        ("bin-path", Some("a/b/demo"), None),
        ("comp-relative", None, Some("./demo")),
    ];
    for tree in ["dyn2", "multi2"] {
        for (vn, bin, comp) in &reg_variants {
            for shell in SHELLS {
                let mut env = vec![("COMPLETE".to_string(), shell.to_string())];
                if let Some(b) = bin {
                    env.push(("S13_BIN".into(), b.to_string()));
                }
                if let Some(cp) = comp {
                    env.push(("S13_COMP".into(), cp.to_string()));
                }
                c.push(Case {
                    name: format!("reg/{tree}/{vn}/{shell}"),
                    tree: tree.into(),
                    mode: "dyn".into(),
                    argv0: "demo".into(),
                    args: vec![],
                    env,
                });
            }
        }
    }
    // multicall registration with applet bin names
    for bin in ["ls", "cp", "echo"] {
        for shell in SHELLS {
            c.push(Case {
                name: format!("reg/multi2/bin-{bin}/{shell}"),
                tree: "multi2".into(),
                mode: "dyn".into(),
                argv0: "demo".into(),
                args: vec![],
                env: vec![
                    ("COMPLETE".into(), shell.into()),
                    ("S13_BIN".into(), bin.into()),
                ],
            });
        }
    }
    // ---- entry protocol edges ----
    let entry: Vec<(&str, Vec<(String, String)>, Vec<&str>)> = vec![
        ("unset", vec![], vec!["demo", "help"]),
        ("empty", vec![("COMPLETE".into(), "".into())], vec!["demo", "help"]),
        ("zero", vec![("COMPLETE".into(), "0".into())], vec!["demo", "help"]),
        ("one", vec![("COMPLETE".into(), "1".into())], vec![]),
        ("false", vec![("COMPLETE".into(), "false".into())], vec![]),
        ("tcsh", vec![("COMPLETE".into(), "tcsh".into())], vec![]),
        ("tcsh-path", vec![("COMPLETE".into(), "/usr/bin/tcsh".into())], vec![]),
        ("zsh-path", vec![("COMPLETE".into(), "/usr/bin/zsh".into())], vec![]),
        ("bash-path", vec![("COMPLETE".into(), "/bin/bash".into())], vec![]),
        ("powershell-exe", vec![("COMPLETE".into(), "powershell.exe".into())], vec![]),
        ("pwsh", vec![("COMPLETE".into(), "pwsh".into())], vec![]),
        ("pwsh-exe", vec![("COMPLETE".into(), "pwsh.exe".into())], vec![]),
        ("bash-exe", vec![("COMPLETE".into(), "bash.exe".into())], vec![]),
        ("fish-exe", vec![("COMPLETE".into(), "fish.exe".into())], vec![]),
        ("BASH-upper", vec![("COMPLETE".into(), "BASH".into())], vec![]),
        ("bash-space-after", vec![("COMPLETE".into(), "bash ".into())], vec![]),
        ("bash-space-before", vec![("COMPLETE".into(), " bash".into())], vec![]),
        ("no-dashdash", vec![("COMPLETE".into(), "bash".into())], vec!["demo", ""]),
        ("dashdash-only", vec![("COMPLETE".into(), "bash".into())], vec!["--"]),
        ("dashdash-empty-word", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "0".into())], vec!["--", ""]),
        ("bash-no-index", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_IFS".into(), "\u{b}".into())], vec!["--", "demo", ""]),
        ("bash-index-0", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "0".into()),
            ("_CLAP_IFS".into(), "\u{b}".into())], vec!["--", "demo", ""]),
        ("bash-index-over", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "5".into()),
            ("_CLAP_IFS".into(), "\u{b}".into())], vec!["--", "demo", ""]),
        ("bash-index-neg", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "-1".into())], vec!["--", "demo", ""]),
        ("bash-index-alpha", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "x".into())], vec!["--", "demo", ""]),
        ("bash-index-huge", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "99999999999999999999".into())], vec!["--", "demo", ""]),
        ("bash-index-empty", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "".into())], vec!["--", "demo", ""]),
        ("bash-ifs-unset", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "2".into())], vec!["--", "demo", "--mode", ""]),
        ("bash-ifs-empty", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "2".into()),
            ("_CLAP_IFS".into(), "".into())], vec!["--", "demo", "--mode", ""]),
        ("bash-ifs-multi", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "2".into()),
            ("_CLAP_IFS".into(), "||".into())], vec!["--", "demo", "--mode", ""]),
        ("zsh-no-index", vec![("COMPLETE".into(), "zsh".into())], vec!["--", "demo", ""]),
        ("zsh-append", vec![("COMPLETE".into(), "zsh".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "2".into()),
            ("_CLAP_IFS".into(), "\n".into())], vec!["--", "demo", "run"]),
        ("bash-no-append", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "2".into()),
            ("_CLAP_IFS".into(), "\u{b}".into())], vec!["--", "demo", "run"]),
        ("elvish-no-index", vec![("COMPLETE".into(), "elvish".into()),
            ("_CLAP_IFS".into(), "\\n".into())], vec!["--", "demo", ""]),
        ("fish-bin-only", vec![("COMPLETE".into(), "fish".into())], vec!["--", "demo"]),
        ("powershell-bin-only", vec![("COMPLETE".into(), "powershell".into())], vec!["--", "demo"]),
        ("fish-no-words", vec![("COMPLETE".into(), "fish".into())], vec!["--"]),
        ("bash-wrong-bin", vec![("COMPLETE".into(), "bash".into()),
            ("_CLAP_COMPLETE_INDEX".into(), "1".into()),
            ("_CLAP_IFS".into(), "\u{b}".into())], vec!["--", "other", ""]),
    ];
    for (n, env, args) in entry {
        c.push(Case {
            name: format!("entry/{n}"),
            tree: "dyn2".into(),
            mode: "dyn".into(),
            argv0: "demo".into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            env,
        });
    }
    c
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
}

fn derive_cases() -> Vec<Case> {
    let mut c: Vec<Case> = Vec::new();
    // static outputs
    let kinds = ["help", "longhelp", "man", "version", "longversion",
                 "bash", "zsh", "fish", "elvish", "powershell"];
    let subs: Vec<(&str, Vec<Vec<&str>>)> = vec![
        ("d1", vec![vec![], vec!["add"], vec!["add", "remote"], vec!["remove"]]),
        ("d2", vec![vec![], vec!["init"], vec!["clone"], vec!["run"]]),
    ];
    for (tree, paths) in &subs {
        for path in paths {
            for kind in kinds {
                let mut args = vec![kind.to_string()];
                args.extend(path.iter().map(|s| s.to_string()));
                c.push(Case {
                    name: format!("static/{tree}/{kind}/{}", path.join("-")),
                    tree: tree.to_string(),
                    mode: "static".into(),
                    argv0: "demo".into(),
                    args,
                    env: vec![],
                });
            }
        }
    }
    // AOT static for dynamic trees (hidden args/subs, candidates)
    for tree in ["dyn2", "ext2", "multi2"] {
        for kind in ["help", "longhelp", "man", "bash", "zsh", "fish", "elvish", "powershell"] {
            c.push(Case {
                name: format!("static/{tree}/{kind}/"),
                tree: tree.into(),
                mode: "static".into(),
                argv0: "demo".into(),
                args: vec![kind.into()],
                env: vec![],
            });
        }
    }
    // dynamic contexts on derive trees
    let ctx: Vec<(&str, &str, usize, Vec<&str>)> = vec![
        ("d1/root-empty", "d1", 1, vec!["tool", ""]),
        ("d1/root-dash", "d1", 1, vec!["tool", "-"]),
        ("d1/mode-empty", "d1", 2, vec!["tool", "--mode", ""]),
        ("d1/color-empty", "d1", 2, vec!["tool", "--color", ""]),
        ("d1/format-empty", "d1", 2, vec!["tool", "--format", ""]),
        ("d1/add-empty", "d1", 2, vec!["tool", "add", ""]),
        ("d1/help-empty", "d1", 2, vec!["tool", "help", ""]),
        ("d2/root-empty", "d2", 1, vec!["pkg", ""]),
        ("d2/speed-empty", "d2", 2, vec!["pkg", "--speed", ""]),
        ("d2/init-empty", "d2", 2, vec!["pkg", "init", ""]),
        ("d2/clone-empty", "d2", 2, vec!["pkg", "clone", ""]),
    ];
    for (n, t, i, w) in &ctx {
        dyn_cb(&mut c, n, t, *i, w);
    }
    // parse fuzz, seeded
    type Frag = &'static [&'static str];
    let pools: Vec<(&str, &str, Vec<Frag>, Vec<Vec<(&str, &str)>>)> = vec![
        ("d1", "tool", vec![
            &["--help"], &["-h"], &["--version"], &["-V"], &["help"], &["--bogus"],
            &["-v"], &["-vvv"], &["--verbose"], &["--name", "n1"], &["-n", "n2"],
            &["--name=n3"], &["--count", "5"], &["-c", "0"], &["--count=11"],
            &["--count", "x"], &["--ratio", "1.5"], &["--ratio=-0.5"], &["--level", "7"],
            &["--level=-1"], &["--debug"], &["-d"], &["--quiet"], &["-q"],
            &["--debug", "--quiet"], &["--tag", "t1"], &["--tag=t2"], &["--mode", "loud"],
            &["--mode=LOUD"], &["--mode", "bogus"], &["--color", "bright-red"],
            &["--color=bred"], &["--color", "secret-tone"], &["--color", "plain"],
            &["--output", "o.txt"], &["--opt"], &["--opt=v"], &["--opt", "v2"],
            &["--pair", "a", "b"], &["--pair", "a"], &["--delim", "x,y"],
            &["--delim=z"], &["--host", "h1"], &["--hidden-thing", "s"],
            &["--format", "json"], &["--format", "xml"], &["--config", "c1"],
            &["add", "file.txt"], &["add", "--force", "f"], &["a", "file.txt"],
            &["add", "file.txt", "remote", "url1"], &["add", "remote", "url1"],
            &["remove", "p1", "p2"], &["rm", "-r", "p1"], &["help", "add"],
            &["help", "add", "remote"], &["add", "--help"], &["--name"],
            &["--"], &["-"], &[""], &["xyz"],
        ], vec![
            vec![],
            vec![("TOOL_NAME", "envname")],
            vec![("TOOL_NAME", "")],
        ]),
        ("d2", "pkg", vec![
            &["--help"], &["-h"], &["--version"], &["-V"], &["help"], &["--bogus"],
            &["-v"], &["-vv"], &["--config", "c.toml"], &["--item", "i1"],
            &["--item=i2"], &["--item", "i3", "i4"], &["--flag-value", "true"],
            &["--flag-value=false"], &["--flag-value", "yes"], &["--cache"],
            &["--speed", "VERY_FAST"], &["--speed=very_fast"], &["--speed", "VERY_SLOW"],
            &["--token", "sekret"], &["--source", "s1"], &["--dest", "d1"],
            &["--source", "s1", "--dest", "d1"], &["--solo", "x"],
            &["--solo", "x", "--token", "t"], &["init"], &["init", "--template", "web"],
            &["init", "-v", "--config", "c2"], &["clone", "url1"],
            &["clone", "url1", "--depth", "3"], &["clone", "url1", "--", "extra1"],
            &["clone", "url1", "--", "e1", "e2"], &["run", "echo", "hi"],
            &["run", "--", "-n", "x"], &["run"], &["--verb"], &["--conf", "c3"],
            &["help", "init"], &["init", "--help"], &["init", "--version"],
            &["--item"], &["--"], &["-"], &["xyz"],
        ], vec![
            vec![],
            vec![("PKG_TOKEN", "envtok")],
        ]),
    ];
    for (ti, (tree, argv0, pool, envs)) in pools.iter().enumerate() {
        for i in 0..300usize {
            let mut rng = Rng(0x51313 ^ ((ti as u64) << 32) ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15) | 1);
            let nfrag = rng.below(5);
            let mut argv: Vec<String> = Vec::new();
            for _ in 0..nfrag {
                let f = pool[rng.below(pool.len())];
                argv.extend(f.iter().map(|s| s.to_string()));
            }
            let env = envs[rng.below(envs.len())]
                .iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            c.push(Case {
                name: format!("parse/{tree}#{i}"),
                tree: tree.to_string(),
                mode: "parse".into(),
                argv0: argv0.to_string(),
                args: argv,
                env,
            });
        }
    }
    c
}

fn family(case: &Case) -> String {
    let n = &case.name;
    if let Some(rest) = n.strip_prefix("dyn2/") {
        let _ = rest;
        "dyn2-callback".into()
    } else if n.starts_with("ext2/") {
        "ext2-callback".into()
    } else if n.starts_with("multi2/") {
        "multi2-callback".into()
    } else if n.starts_with("reg/") {
        "registration".into()
    } else if n.starts_with("entry/") {
        "entry".into()
    } else if n.starts_with("static/d1") {
        "derive-d1-static".into()
    } else if n.starts_with("static/d2") {
        "derive-d2-static".into()
    } else if n.starts_with("parse/d1") {
        "derive-d1-parse".into()
    } else if n.starts_with("parse/d2") {
        "derive-d2-parse".into()
    } else if n.starts_with("static/dyn2") || n.starts_with("static/ext2")
        || n.starts_with("static/multi2") {
        "dyn-aot-static".into()
    } else if n.starts_with("d1/") || n.starts_with("d2/") {
        "derive-dynamic".into()
    } else {
        "other".into()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ref_bin = std::fs::canonicalize(args.get(1).expect("ref bin"))
        .unwrap().to_string_lossy().into_owned();
    let pr_bin = std::fs::canonicalize(args.get(2).expect("pr bin"))
        .unwrap().to_string_lossy().into_owned();
    let section = args.get(3).map(|s| s.as_str()).unwrap_or("all");
    let fixture = std::env::var("S13_FIXTURE").unwrap_or_else(|_| "/tmp/s13-fixture-e".into());
    let out_path = std::env::var("S13_OUT").unwrap_or_else(|_| "s13-divergences.txt".into());
    let mut out = std::fs::File::create(&out_path).unwrap();

    if section == "dyn" || section == "derive" || section == "all" {
        let mut cases: Vec<Case> = Vec::new();
        if section != "derive" {
            cases.extend(dyn_cases());
        }
        if section != "dyn" {
            cases.extend(derive_cases());
        }
        let mut stats: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut div_families: BTreeMap<String, usize> = BTreeMap::new();
        for case in &cases {
            let r = run_one(&ref_bin, case, &fixture);
            let p = run_one(&pr_bin, case, &fixture);
            let fam = family(case);
            let e = stats.entry(fam.clone()).or_default();
            e.1 += 1;
            if r == p {
                e.0 += 1;
            } else {
                // divergence sub-family: first differing stream + name stem
                let kind = if r.2 != p.2 {
                    format!("exit ref={} pr={}", r.2, p.2)
                } else if r.0 != p.0 && r.1 != p.1 {
                    "stdout+stderr".into()
                } else if r.1 != p.1 {
                    "stderr".into()
                } else {
                    "stdout".into()
                };
                let stem = case.name.rsplit('/').nth(1).unwrap_or(&case.name).to_string();
                *div_families.entry(format!("{fam} {stem} {kind}")).or_default() += 1;
                writeln!(out, "=== {} tree={} mode={} argv0={:?} args={:?} env={:?}",
                    case.name, case.tree, case.mode, case.argv0, case.args, case.env).unwrap();
                writeln!(out, "--- ref exit={} stdout:\n{}--- ref stderr:\n{}",
                    r.2, String::from_utf8_lossy(&r.0), String::from_utf8_lossy(&r.1)).unwrap();
                writeln!(out, "--- pr exit={} stdout:\n{}--- pr stderr:\n{}",
                    p.2, String::from_utf8_lossy(&p.0), String::from_utf8_lossy(&p.1)).unwrap();
            }
        }
        let (mut te, mut tt) = (0, 0);
        for (fam, (exact, total)) in &stats {
            println!("{fam}: exact={exact}/{total}");
            te += exact;
            tt += total;
        }
        println!("TOTAL exact={te}/{tt}");
        let mut fams: Vec<_> = div_families.iter().collect();
        fams.sort_by(|a, b| b.1.cmp(a.1));
        for (f, n) in fams {
            println!("  div {n:4} {f}");
        }
    }

    if section == "robust" || section == "all" {
        let locales = ["en", "bn", "banglish", "inherit-bn", "sub-en",
                       "sub-banglish", "clear", "bad99", "badneg"];
        let styles = ["none", "styled", "styled-never", "empty", "weird", "long"];
        let actions: Vec<Vec<&str>> = vec![
            vec!["help"], vec!["longhelp"], vec!["help-sub"], vec!["man"],
            vec!["version"], vec!["gen-bash"], vec!["gen-zsh"],
            vec!["parse"], vec!["parse", "--help"], vec!["parse", "--version"],
            vec!["parse", "--mode", "fast"], vec!["parse", "--mode", "bogus"],
            vec!["parse", "--bogus"], vec!["parse", "run", "--help"],
            vec!["parse", "help", "run"], vec!["parse", "--mode"],
            vec!["parse", "run", "file.txt"],
            vec!["parse", "--name", "x", "--mode", "slow", "input.txt"],
            vec!["parse", "--mode", "fast", "run", "-f", "f.txt"],
            vec!["parse", "-h"], vec!["parse", "help"],
        ];
        let (mut total, mut sane, mut esc) = (0usize, 0usize, 0usize);
        let mut anomalies: Vec<String> = Vec::new();
        for loc in locales {
            for sty in styles {
                for act in &actions {
                    let mut a: Vec<String> = vec![loc.into(), sty.into()];
                    a.extend(act.iter().map(|s| s.to_string()));
                    let case = Case {
                        name: format!("robust/{loc}/{sty}/{}", act.join(" ")),
                        tree: "dyn2".into(),
                        mode: "robust".into(),
                        argv0: "demo".into(),
                        args: a,
                        env: vec![],
                    };
                    let p = run_one(&pr_bin, &case, &fixture);
                    total += 1;
                    let has_esc = p.0.contains(&0x1b) || p.1.contains(&0x1b);
                    if has_esc {
                        esc += 1;
                    }
                    let is_parse = act[0] == "parse";
                    let mut ok = true;
                    let mut why = String::new();
                    if p.2 == -997 {
                        ok = false;
                        why = "timeout".into();
                    } else if is_parse {
                        if p.2 != 0 && p.2 != 2 {
                            ok = false;
                            why = format!("parse exit {}", p.2);
                        }
                        if p.2 == 2 && p.1.is_empty() {
                            ok = false;
                            why = "exit2 empty stderr".into();
                        }
                    } else {
                        if p.2 != 0 {
                            ok = false;
                            why = format!("render exit {}", p.2);
                        }
                        if p.0.is_empty() {
                            ok = false;
                            why = "empty stdout".into();
                        }
                    }
                    let blob = String::from_utf8_lossy(&p.0).into_owned()
                        + &String::from_utf8_lossy(&p.1);
                    if blob.contains("panic") || blob.contains("PANIC") {
                        ok = false;
                        why = "panic text".into();
                    }
                    if ok {
                        sane += 1;
                    } else {
                        anomalies.push(format!("{}: {why} exit={}", case.name, p.2));
                        writeln!(out, "=== ROBUST {} why={} exit={}\nstdout:\n{}\nstderr:\n{}",
                            case.name, why, p.2,
                            String::from_utf8_lossy(&p.0),
                            String::from_utf8_lossy(&p.1)).unwrap();
                    }
                }
            }
        }
        println!("robust: sane={sane}/{total} esc_present={esc}");
        for a in &anomalies {
            println!("  anomaly {a}");
        }
    }
}

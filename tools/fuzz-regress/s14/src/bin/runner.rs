// Step 14 worker D seeded differential fuzz runner.
// Usage: runner <ref-bin> <pr-bin> [cases-per-tree] [seed] [trees-csv]
// Env per case deterministic; argv[0] controlled.
use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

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

type Frag = &'static [&'static str];

fn pool(tree: &str) -> Vec<Frag> {
    let common: Vec<Frag> = vec![
        &["--help"], &["-h"], &["--version"], &["-V"], &["help"], &["--bogus"],
        &["--"], &["-"], &[""], &["xyz"], &["--=x"], &["-z"], &["--help=x"],
    ];
    let mut p: Vec<Frag> = match tree {
        "tmpl" => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--mode", "fast"], &["--mode=slow"],
            &["--mode", "bogus"], &["--name", "n1"], &["--secret", "s1"], &["input.txt"],
            &["run"], &["run", "-f", "file.txt"], &["run", "--help"], &["run", "-h"],
            &["help", "run"], &["plain", "--y", "yv"], &["plain", "--help"],
            &["hidden", "--x", "xv"], &["hidden", "--help"], &["help", "hidden"],
            &["help", "plain"], &["--mode"], &["run", "--bogus"], &["--verbos"],
        ],
        "tmpl3" => vec![
            &["--name", "n1"], &["--plain", "p1"], &["pos1"], &["go"], &["go", "--x", "xv"],
            &["go", "--help"], &["go", "-h"], &["help", "go"], &["--name"],
            &["go", "--bogus"], &["--bogus"],
        ],
        "tmpl2" => vec![
            &["--only", "o1"], &["--only=o2"], &["pos1"], &["go"], &["go", "-z"],
            &["go", "--help"], &["go", "-h"], &["help", "go"], &["--only"],
            &["go", "--bogus"], &["pos1", "pos2"],
        ],
        "styles" | "stylesauto" => vec![
            &["-v"], &["--verbose"], &["--name", "n1"], &["--name=n2"], &["--mode", "fast"],
            &["--mode", "bogus"], &["--fast"], &["--slow"], &["--fast", "--slow"],
            &["--name", "n1", "--fast", "--slow"], &["--name", "n1", "input.txt"],
            &["--name", "n1", "--mode", "bogus"], &["--naem", "n1"], &["--verbos"],
            &["run"], &["run", "file.txt"], &["run", "-f", "file.txt"], &["run", "--help"],
            &["run", "--bogus"], &["plain"], &["plain", "--need", "x"], &["plain", "--help"],
            &["plain", "--bogus"], &["help", "run"], &["help", "plain"], &["--name"],
            &["--mode"], &["-x"], &["--name", "n1", "--bogus"],
        ],
        "envinfer" => vec![
            &["-v"], &["--verbose"], &["--verb"], &["--loud"], &["--lou"], &["--l"],
            &["-o", "out.txt"], &["--output", "o1"], &["--out=o2"], &["--ofile", "o3"],
            &["--o", "o4"], &["--ou", "o5"], &["--of", "o6"], &["--level", "3"],
            &["--lev", "4"], &["--le", "5"], &["--level=x"], &["--mode", "fast"],
            &["--mode", "FAST"], &["--mode", "faster"], &["--mode", "sl"], &["--mode", "bogus"],
            &["--mo", "slow"], &["--color", "auto"], &["--color=ansi"], &["--color", "ALWAYS"],
            &["--col", "never"], &["--c", "auto"], &["--tag", "t1"], &["--tag=t2,t3"],
            &["input.txt"], &["run"], &["r", "-f", "f.txt"], &["execute", "f.txt"],
            &["ru", "f.txt"], &["runn"], &["runner", "--speed", "hi"], &["runner", "--sp", "lo"],
            &["remote", "add", "url1"], &["rem", "add", "url2"], &["remote", "a", "url3"],
            &["re", "add", "url4"], &["render", "--quality", "q1"], &["ren", "--qu", "q2"],
            &["help", "run"], &["help", "remote"], &["help", "remote", "add"],
            &["--output"], &["run", "--help"], &["remote", "--help"],
        ],
        "deepglobal" => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--config", "c1"], &["--config=c2"],
            &["--debug"], &["--tag", "t1"], &["--name", "n1"], &["remote"],
            &["remote", "--help"], &["remote", "-h"], &["remote", "--version"],
            &["rem", "add", "url1"], &["remote", "add", "url1"], &["remote", "add", "-f", "url1"],
            &["remote", "add", "--verbose", "url1"], &["remote", "add", "-v", "--config", "c3", "url1"],
            &["remote", "--token", "tok1", "add", "url1"], &["remote", "add", "--token", "tok2", "url1"],
            &["--token", "tok3", "remote", "add", "url1"], &["remote", "--midflag", "add", "url1"],
            &["remote", "add", "--midflag", "url1"], &["remote", "remove", "-r", "p1"],
            &["remote", "remove", "--tag", "t9", "p1"], &["--tag", "t0", "remote", "--tag", "t1", "add", "--tag", "t2", "url1"],
            &["local", "--own", "o1"], &["local", "--verbose", "--own", "o1"],
            &["local", "--token", "tok4"], &["help", "remote"], &["help", "remote", "add"],
            &["remote", "help", "add"], &["remote", "add", "--help"], &["remote", "add", "--version"],
            &["--config"], &["remote", "add", "--config"], &["remote", "--bogus"],
            &["remote", "add", "--bogus"], &["-v", "remote", "-v", "add", "-v", "url1"],
        ],
        "derive3" => vec![
            &["-v"], &["--verbose"], &["--verb"], &["--config", "c1"], &["--mode", "fast"],
            &["--mode", "FAST"], &["--mode", "quick"], &["--mode", "bogus"], &["--name", "n1"],
            &["serve"], &["serve", "--host", "h1"], &["serve", "--port", "8080"],
            &["serve", "--tls"], &["serve", "--root-dir", "/srv"], &["serve", "--help"],
            &["serve", "-h"], &["serve", "check"], &["serve", "check", "--strict"],
            &["serve", "check", "--host", "h2", "--port", "443", "--tls"],
            &["serve", "check", "--help"], &["help", "serve"], &["help", "serve", "check"],
            &["build"], &["build", "tgt"], &["build", "--jobs", "4", "tgt"],
            &["build", "-v", "--config", "c2", "--mode", "slow", "tgt"],
            &["build", "clean"], &["build", "clean", "--all"],
            &["build", "clean", "-vv", "--mode", "quick"], &["build", "--help"],
            &["build", "clean", "--help"], &["help", "build"], &["help", "build", "clean"],
            &["serve", "--bogus"], &["build", "--bogus"], &["--config"], &["serve", "--port", "x"],
            &["build", "--jobs", "-1"], &["serve", "--version"], &["build", "clean", "--version"],
        ],
        _ => vec![],
    };
    p.extend(common);
    p
}

fn env_sets(tree: &str) -> Vec<Vec<(&'static str, &'static str)>> {
    match tree {
        "tmpl" | "tmpl2" | "tmpl3" => vec![
            vec![],
            vec![("COLUMNS", "60")],
            vec![("COLUMNS", "200")],
            vec![("COLUMNS", "40")],
        ],
        "styles" => vec![
            vec![],
            vec![("COLUMNS", "60")],
            vec![("NO_COLOR", "1")],
            vec![("TERM", "dumb")],
        ],
        "stylesauto" => vec![
            vec![],
            vec![("NO_COLOR", "1")],
            vec![("CLICOLOR", "0")],
            vec![("CLICOLOR_FORCE", "1")],
            vec![("CLICOLOR_FORCE", "1"), ("NO_COLOR", "1")],
            vec![("TERM", "dumb")],
            vec![("TERM", "xterm-256color")],
            vec![("CLICOLOR", "1")],
        ],
        "envinfer" => vec![
            vec![],
            vec![("S14_OUT", "envout")],
            vec![("S14_MODE", "faster")],
            vec![("S14_MODE", "bogus")],
            vec![("S14_MODE", "SL")],
            vec![("S14_LEVEL", "7")],
            vec![("S14_LEVEL", "x")],
            vec![("S14_COLOR", "ansi")],
            vec![("S14_COLOR", "bogus")],
            vec![("S14_TAGS", "p,q")],
            vec![("S14_OUT", "eo"), ("S14_MODE", "slow"), ("S14_TAGS", "p")],
            vec![("S14_SPEED", "envspeed")],
            vec![("S14_URL", "envurl")],
        ],
        "deepglobal" => vec![
            vec![],
            vec![("S14_CFG", "envcfg")],
            vec![("S14_CFG", "")],
            vec![("S14_TOKEN", "envtok")],
            vec![("S14_CFG", "envcfg"), ("S14_TOKEN", "envtok")],
        ],
        "derive3" => vec![
            vec![],
            vec![("NEST_CFG", "envcfg")],
            vec![("NEST_HOST", "envhost")],
            vec![("NEST_CFG", "envcfg"), ("NEST_HOST", "envhost")],
        ],
        _ => vec![vec![]],
    }
}

struct Case {
    tree: String,
    argv0: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

fn run_one(bin: &str, case: &Case) -> (Vec<u8>, Vec<u8>, i32) {
    let mut cmd = Command::new(bin);
    cmd.arg0(&case.argv0)
        .args(&case.args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("COLUMNS", "100")
        .env("S14_TREE", &case.tree)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in &case.env {
        cmd.env(k, v);
    }
    match cmd.output() {
        Ok(o) => (o.stdout, o.stderr, o.status.code().unwrap_or(-999)),
        Err(e) => (Vec::new(), format!("spawn error: {e}").into_bytes(), -998),
    }
}

fn classify(r: &(Vec<u8>, Vec<u8>, i32), p: &(Vec<u8>, Vec<u8>, i32)) -> String {
    if r.2 != p.2 {
        return format!("exit ref={} pr={}", r.2, p.2);
    }
    if r.0 != p.0 && r.1 != p.1 {
        return "stdout+stderr".into();
    }
    let (rs, ps) = if r.1 != p.1 {
        (String::from_utf8_lossy(&r.1).into_owned(), String::from_utf8_lossy(&p.1).into_owned())
    } else {
        (String::from_utf8_lossy(&r.0).into_owned(), String::from_utf8_lossy(&p.0).into_owned())
    };
    let rl: Vec<&str> = rs.lines().collect();
    let pl: Vec<&str> = ps.lines().collect();
    for i in 0..rl.len().max(pl.len()) {
        if rl.get(i) != pl.get(i) {
            let a = rl.get(i).copied().unwrap_or("<none>");
            let b = pl.get(i).copied().unwrap_or("<none>");
            let strip = |s: &str| -> String {
                let mut out = String::new();
                let mut chars = s.chars();
                while let Some(c) = chars.next() {
                    if c == '\x1b' {
                        for c2 in chars.by_ref() {
                            if c2 == 'm' { break; }
                        }
                    } else {
                        out.push(c);
                    }
                }
                out
            };
            if strip(a) == strip(b) {
                return "ansi-only".into();
            }
            let key: String = strip(a).chars().filter(|c| !c.is_ascii_digit()).take(60).collect();
            return format!("line: {key}");
        }
    }
    "bytes(trailing)".into()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ref_bin = args.get(1).expect("ref bin").clone();
    let pr_bin = args.get(2).expect("pr bin").clone();
    let n: usize = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(600);
    let seed: u64 = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(0x51414);
    let filter: Vec<String> = args.get(5)
        .map(|s| s.split(',').map(|x| x.to_string()).collect())
        .unwrap_or_default();
    let all_trees = ["tmpl", "tmpl2", "tmpl3", "styles", "stylesauto", "envinfer", "deepglobal", "derive3"];
    let out_path = std::env::var("S14_OUT").unwrap_or_else(|_| "divergences.txt".into());
    let mut out = std::fs::File::create(&out_path).unwrap();
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    for (ti, tree) in all_trees.iter().enumerate() {
        if !filter.is_empty() && !filter.iter().any(|f| f == tree) {
            continue;
        }
        let pool = pool(tree);
        let envs = env_sets(tree);
        let argv0 = if *tree == "derive3" { "nest" } else { "demo" };
        let mut exact = 0usize;
        let mut families: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..n {
            let mut rng = Rng(seed ^ ((ti as u64) << 32) ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15) | 1);
            let nfrag = rng.below(5);
            let mut argv: Vec<String> = Vec::new();
            for _ in 0..nfrag {
                let f = pool[rng.below(pool.len())];
                argv.extend(f.iter().map(|s| s.to_string()));
            }
            let env = envs[rng.below(envs.len())]
                .iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            let case = Case {
                tree: tree.to_string(),
                argv0: argv0.to_string(),
                args: argv,
                env,
            };
            let r = run_one(&ref_bin, &case);
            let p = run_one(&pr_bin, &case);
            grand_total += 1;
            if r == p {
                exact += 1;
                grand_exact += 1;
            } else {
                let fam = classify(&r, &p);
                *families.entry(fam.clone()).or_default() += 1;
                writeln!(out, "=== {tree}#{i} fam={fam} argv0={:?} args={:?} env={:?}",
                    case.argv0, case.args, case.env).unwrap();
                writeln!(out, "--- ref exit={} stdout:\n{}--- ref stderr:\n{}",
                    r.2, String::from_utf8_lossy(&r.0), String::from_utf8_lossy(&r.1)).unwrap();
                writeln!(out, "--- pr exit={} stdout:\n{}--- pr stderr:\n{}",
                    p.2, String::from_utf8_lossy(&p.0), String::from_utf8_lossy(&p.1)).unwrap();
            }
        }
        println!("{tree}: exact={exact}/{n}");
        let mut fams: Vec<_> = families.iter().collect();
        fams.sort_by(|a, b| b.1.cmp(a.1));
        for (f, c) in fams {
            println!("  {c:4} {f}");
        }
    }
    println!("TOTAL exact={grand_exact}/{grand_total}");
}

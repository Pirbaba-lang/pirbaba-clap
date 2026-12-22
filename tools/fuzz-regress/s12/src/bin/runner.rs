// Seeded differential fuzz runner (Step 12 rebuild).
// Usage: runner <ref-bin> <pr-bin> [cases-per-widened] [seed]
// 7 widened trees x N + 2 simple trees x N*7/18... default
// N=540 widened, 210 simple => 4200 total.
// Env per case is deterministic; argv[0] controlled.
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
        "styled" => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--mode", "fast"], &["--mode=slow"],
            &["--mode", "secret"], &["--mode", "bogus"], &["--name", "n1"], &["--name=n2"],
            &["-f"], &["--force"], &["input.txt"], &["run"], &["run", "-f", "file.txt"],
            &["run", "file.txt"], &["help", "run"], &["run", "--help"], &["--mode"],
            &["--name"], &["-vf"], &["--force=true"],
        ],
        "envdefault" => vec![
            &["--mode", "fast"], &["--mode=slow"], &["--mode", "bogus"], &["--level", "3"],
            &["--level=-2"], &["--level", "x"], &["--tags", "x,y"], &["--tags=z"],
            &["-q"], &["--quiet"], &["-c"], &["-cc"], &["--count"], &["--opt"],
            &["--opt=v1"], &["--opt", "v2"], &["input.txt"], &["go"], &["go", "--x", "xv"],
            &["go", "pos1"], &["go", "--y=yv", "pos1"], &["help", "go"], &["--level"],
        ],
        "inferalias" => vec![
            &["-v"], &["--verbose"], &["--verb"], &["--loud"], &["--lou"], &["-o", "out.txt"],
            &["--output", "o1"], &["--out=o2"], &["--ofile", "o3"], &["--o", "o4"],
            &["--color", "auto"], &["--color=ansi"], &["--color", "ALWAYS"], &["--col", "never"],
            &["--tag", "t1"], &["--tag=t2"], &["input.txt"], &["run"], &["r", "-f", "f.txt"],
            &["execute", "f.txt"], &["ru", "f.txt"], &["remote", "add", "url1"],
            &["rem", "add", "url2"], &["remote"], &["help", "run"], &["--output"],
        ],
        "externalglobal" => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--config", "c1"], &["--config=c2"],
            &["--debug"], &["--name", "n1"], &["run"], &["run", "-f", "file.txt"],
            &["run", "--verbose", "file.txt"], &["run", "--config", "c3", "file.txt"],
            &["run", "--debug"], &["remote", "add", "url1"], &["remote"],
            &["frobnicate"], &["frobnicate", "--deep", "x"], &["ext", "-v", "--config", "c9"],
            &["--", "ext2", "a", "b"], &["help", "run"], &["help"], &["--config"],
            &["run", "--bogus"], &["-"], &["-x"],
        ],
        "multicall" => vec![
            &["-a"], &["--all"], &["path1"], &["p1", "p2"], &["-r"], &["--recursive"],
            &["src", "dst"], &["hello", "world"], &["--help"], &["-h"], &["--version"],
            &["--bogus"], &["--"], &["-"], &[""], &["-ar"], &["help"],
        ],
        "validators" => vec![
            &["--code", "x1"], &["--code=y2"], &["--code", ""], &["--port", "5"],
            &["--port=0"], &["--port", "11"], &["--port", "x"], &["--num", "42"],
            &["--num=-1"], &["--ratio", "1.5"], &["--ratio", "nan"], &["--ratio=inf"],
            &["--ratio", "x"], &["--flag", "true"], &["--flag=false"], &["--flag", "yes"],
            &["--items", "1,2,3"], &["--items=4,x"], &["--items", "-5"], &["--mode", "FAST"],
            &["--mode=slow"], &["--mode", "bogus"], &["input.txt"], &["--code"],
        ],
        "groups" => vec![
            &["--fast"], &["--slow"], &["-s"], &["--name", "n1"], &["--req", "r1"],
            &["src.txt"], &["--fast", "--req", "r1"], &["--slow", "src.txt"],
            &["--fast", "--slow"], &["--name", "n1", "--fast"], &["go"], &["go", "--aa"],
            &["go", "--bb"], &["go", "--aa", "--bb"], &["--fast", "go", "--aa"],
            &["help", "go"], &["--req"], &["--bogus"],
        ],
        "simple2" => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--name", "n1"], &["--name=n2"],
            &["--tag", "t1"], &["-f"], &["--force"], &["frobnicate"], &["ext", "--deep", "x"],
            &["--", "ext2", "a"], &["-"], &["xyz", "a", "b"], &["--name"],
        ],
        _ => vec![
            &["-v"], &["-vv"], &["--verbose"], &["--color", "auto"], &["--color=never"],
            &["--color", "bogus"], &["--config", "c1"], &["input.txt"], &["add"],
            &["add", "-f", "name1"], &["add", "name1"], &["help", "add"], &["--color"],
        ],
    };
    p.extend(common);
    p
}

fn env_sets(tree: &str) -> Vec<Vec<(&'static str, &'static str)>> {
    match tree {
        "envdefault" => vec![
            vec![],
            vec![("S12_MODE", "fast")],
            vec![("S12_MODE", "bogus")],
            vec![("S12_LEVEL", "7")],
            vec![("S12_LEVEL", "x")],
            vec![("S12_TAGS", "p,q")],
            vec![("S12_MODE", "fast"), ("S12_LEVEL", "7"), ("S12_TAGS", "p")],
            vec![("S12_X", "envx")],
            vec![("S12_MODE", "slow"), ("S12_X", "envx")],
        ],
        "externalglobal" => vec![
            vec![],
            vec![("S12_CFG", "envcfg")],
            vec![("S12_CFG", "")],
        ],
        _ => vec![vec![]],
    }
}

fn argv0s(tree: &str) -> Vec<&'static str> {
    if tree == "multicall" {
        vec!["ls", "cp", "echo", "busybox", "/bin/ls", "/usr/bin/cp", "ls.exe",
             "echo.exe", "", "help", "unknown", "./ls", "demo"]
    } else {
        vec!["demo"]
    }
}

struct Case {
    tree: String,
    idx: usize,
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
        .env("S12_TREE", &case.tree)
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
    if r.1 != p.1 {
        // first differing stderr line, trimmed of ansi for family key
        let rs = String::from_utf8_lossy(&r.1);
        let ps = String::from_utf8_lossy(&p.1);
        let rl: Vec<&str> = rs.lines().collect();
        let pl: Vec<&str> = ps.lines().collect();
        for i in 0..rl.len().max(pl.len()) {
            if rl.get(i) != pl.get(i) {
                let a = rl.get(i).copied().unwrap_or("<none>");
                let key: String = a.chars().filter(|c| !c.is_ascii_digit()).take(60).collect();
                return format!("stderr: {key}");
            }
        }
        return "stderr(bytes)".into();
    }
    // stdout dump diff
    let rs = String::from_utf8_lossy(&r.0);
    let ps = String::from_utf8_lossy(&p.0);
    if !rs.starts_with("OK") || !ps.starts_with("OK") {
        return "stdout(non-dump)".into();
    }
    let rl: Vec<&str> = rs.lines().collect();
    let pl: Vec<&str> = ps.lines().collect();
    // ids sequence comparison
    let ids = |ls: &[&str]| -> Vec<String> {
        ls.iter()
            .filter_map(|l| {
                let t = l.trim_start();
                t.strip_prefix("id=\"").map(|s| s.split('"').next().unwrap_or("").to_string())
            })
            .collect()
    };
    let (ri, pi) = (ids(&rl), ids(&pl));
    if ri != pi {
        let mut rs2 = ri.clone(); rs2.sort();
        let mut ps2 = pi.clone(); ps2.sort();
        if rs2 == ps2 {
            return "dump ids ORDER".into();
        }
        return "dump ids SET".into();
    }
    for i in 0..rl.len().max(pl.len()) {
        if rl.get(i) != pl.get(i) {
            let a = rl.get(i).copied().unwrap_or("");
            let b = pl.get(i).copied().unwrap_or("");
            if a.contains("sub=") || b.contains("sub=") {
                return "dump subcommand".into();
            }
            // which field differs first
            for f in ["src=", "idx=", "vals=", "occ="] {
                let fa = a.split(f).nth(1).unwrap_or("");
                let fb = b.split(f).nth(1).unwrap_or("");
                let fa = fa.split(' ').next().unwrap_or("");
                let fb = fb.split(' ').next().unwrap_or("");
                if fa != fb {
                    return format!("dump {f}");
                }
            }
            return "dump other".into();
        }
    }
    "stdout(bytes)".into()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ref_bin = args.get(1).expect("ref bin").clone();
    let pr_bin = args.get(2).expect("pr bin").clone();
    let widened_n: usize = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(540);
    let seed: u64 = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(0x51212);
    let simple_n = widened_n * 210 / 540;
    let trees: Vec<(&str, usize)> = vec![
        ("styled", widened_n), ("envdefault", widened_n), ("inferalias", widened_n),
        ("externalglobal", widened_n), ("multicall", widened_n), ("validators", widened_n),
        ("groups", widened_n), ("simple1", simple_n), ("simple2", simple_n),
    ];
    let out_path = std::env::var("S12_OUT").unwrap_or_else(|_| "divergences.txt".into());
    let mut out = std::fs::File::create(&out_path).unwrap();
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    for (ti, (tree, n)) in trees.iter().enumerate() {
        let pool = pool(tree);
        let envs = env_sets(tree);
        let a0s = argv0s(tree);
        let mut exact = 0usize;
        let mut families: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..*n {
            let mut rng = Rng(seed ^ ((ti as u64) << 32) ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15) | 1);
            let nfrag = rng.below(5); // 0..4 fragments
            let mut argv: Vec<String> = Vec::new();
            for _ in 0..nfrag {
                let f = pool[rng.below(pool.len())];
                argv.extend(f.iter().map(|s| s.to_string()));
            }
            let env = envs[rng.below(envs.len())]
                .iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            let case = Case {
                tree: tree.to_string(),
                idx: i,
                argv0: a0s[rng.below(a0s.len())].to_string(),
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

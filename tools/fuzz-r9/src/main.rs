// Fuzz widening round 9 (Step 20 worker C): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S20_MODE):
//   ref     parse/dynamic entry for the tree in S20_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: hidesub + idxempty sanity on the
//           Pirbaba side only (bn/banglish locale is a
//           Pirbaba extension with no upstream counterpart;
//           English byte-compared in `run` via those trees)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S20_DIV (default
// fuzz-r9-div.txt in cwd), capped per tree.
use clap::builder::{NonEmptyStringValueParser, PossibleValue, ValueHint};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command as Proc, Stdio};

// ---------- dump (same shape as round-4 harness) ----------
fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || (c as u32) == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out
}

fn dump(m: &ArgMatches, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    for id in m.ids() {
        let id = id.as_str();
        let src = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.value_source(id))).unwrap_or(None) {
            Some(clap::parser::ValueSource::CommandLine) => "cli",
            Some(clap::parser::ValueSource::EnvVariable) => "env",
            Some(clap::parser::ValueSource::DefaultValue) => "default",
            _ => "none",
        };
        let idx = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.index_of(id))).unwrap_or(None) {
            Some(i) => i.to_string(),
            None => "none".to_string(),
        };
        let vals: Vec<String> = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.get_raw(id).map(|it| it.map(|v| v.to_string_lossy().into_owned()).collect::<Vec<_>>()))).ok().flatten().unwrap_or_default().iter().map(|v| format!("\"{}\"", esc(v))).collect();
        // Upstream quirk (round 4): ids() yields
        // subcommand-defined globals at ancestors, but
        // value_source/index_of/get_raw_occurrences panic
        // there. Oracle fallbacks: src/idx = none, one
        // occurrence holding all values. The Pirbaba dump
        // prints real src/idx there; those lines are
        // classified oracle-quirk, not library divergence.
        let occ: Vec<String> = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.get_raw_occurrences(id).map(|it| {
                it.map(|o| {
                    let inner: Vec<String> =
                        o.map(|v| format!("\"{}\"", esc(&v.to_string_lossy()))).collect();
                    format!("[{}]", inner.join(","))
                })
                .collect::<Vec<String>>()
            })
        })) {
            Ok(Some(v)) => v,
            Ok(None) => vec![],
            Err(_) => {
                if vals.is_empty() {
                    vec![]
                } else {
                    vec![format!("[{}]", vals.join(","))]
                }
            }
        };
        out.push_str(&format!(
            "{pad}id=\"{}\" src={} idx={} vals=[{}] occ=[{}]\n",
            esc(id),
            src,
            idx,
            vals.join(","),
            occ.join(",")
        ));
    }
    match m.subcommand() {
        Some((name, sm)) => {
            out.push_str(&format!("{pad}sub=\"{}\"\n", esc(name)));
            dump(sm, depth + 1, out);
        }
        None => out.push_str(&format!("{pad}sub=none\n")),
    }
}

// ---------- trees (mirror pr/main.prr exactly) ----------
// Round 9 families: idxempty, hidesub, envterm, hintpath,
// derive9, ignerr, customparse. None of these combinations
// were covered by rounds 4/5/6/7/8 (see README).

// idxempty: explicit positional index() declared out of
// order (complete set; gaps/duplicates are upstream
// debug-assert misuse and the Pirbaba side asserts too),
// one implicit index among explicit ones, required
// second, last(true) tail, empty-long forms (--=x, --=,
// -=), empty values, non-empty-string parser, empty
// possible value.
fn idxempty() -> Command {
    Command::new("demo").version("1.0").about("Index empty app")
        .arg(Arg::new("name").long("name").value_name("NAME")
            .value_parser(NonEmptyStringValueParser::new())
            .help("Name"))
        .arg(Arg::new("tag").short('t').long("tag").value_name("TAG")
            .value_parser([
                PossibleValue::new("a").help("Aye"),
                PossibleValue::new("").help("Empty"),
                PossibleValue::new("b").help("Bee"),
            ])
            .help("Tag"))
        .arg(Arg::new("third").value_name("THIRD").index(3)
            .help("Third"))
        .arg(Arg::new("first").value_name("FIRST").index(1)
            .required(true)
            .value_parser(NonEmptyStringValueParser::new())
            .help("First"))
        .arg(Arg::new("second").value_name("SECOND").index(2)
            .required(true).help("Second"))
        .arg(Arg::new("tail").value_name("TAIL").index(4).last(true)
            .num_args(0..).action(ArgAction::Append).help("Tail"))
        .subcommand(Command::new("gap").about("Gap indexes")
            .arg(Arg::new("e").value_name("E").index(2).help("E"))
            .arg(Arg::new("b").value_name("B").index(1)
                .required(true).help("B"))
            .arg(Arg::new("opt").long("opt").value_name("O")
                .value_parser(NonEmptyStringValueParser::new())
                .help("Opt")))
        .subcommand(Command::new("mix").about("Mixed indexes")
            .arg(Arg::new("a").value_name("A").required(true).help("A"))
            .arg(Arg::new("c").value_name("C").index(3).help("C"))
            .arg(Arg::new("b").value_name("B").index(2)
                .required(true).help("B")))
}

// hidesub: hidden subcommands (incl. nested) x hidden and
// visible aliases on a hidden subcommand x infer_subcommands
// x flag aliases on a hidden subcommand x suggestions x
// subcommand_value_name x author.
fn hidesub() -> Command {
    Command::new("demo").version("2.0").about("Hidden sub app")
        .author("Team <t@x>").infer_subcommands(true)
        .subcommand_value_name("CMD")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .subcommand(Command::new("build").about("Build it")
            .visible_alias("b")
            .arg(Arg::new("release").long("release")
                .action(ArgAction::SetTrue).help("Release")))
        .subcommand(Command::new("secret").about("Secret op")
            .hide(true).alias("s3cr3t").visible_alias("shh")
            .long_flag_alias("hidden-build")
            .short_flag_alias('S')
            .arg(Arg::new("token").long("token").value_name("TOK")
                .required(true).help("Token")))
        .subcommand(Command::new("deploy").about("Deploy it")
            .alias("dep").visible_alias("d")
            .arg(Arg::new("env").value_name("ENV").help("Env")))
        .subcommand(Command::new("internal").about("Internal")
            .hide(true)
            .subcommand(Command::new("wipe").about("Wipe it")
                .hide(true)
                .arg(Arg::new("force").long("force")
                    .action(ArgAction::SetTrue).help("Force"))))
}

// envterm: env x value_terminator / delimiter / num_args
// ranges (terminator and delimiter tokens inside env
// values), env on last(true) and trailing_var_arg
// positionals, hide_env, env flag.
fn envterm() -> Command {
    Command::new("demo").version("1.0").about("Env terminator app")
        .arg(Arg::new("nums").long("nums").value_name("N")
            .env("S20_NUMS").value_delimiter(',').num_args(1..=3)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64))
            .value_terminator("END").help("Nums"))
        .arg(Arg::new("words").long("words").value_name("W")
            .env("S20_WORDS").value_delimiter(';')
            .action(ArgAction::Append).help("Words"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["auto", "manual"]).env("S20_MODEV")
            .hide_env(true).help("Mode"))
        .arg(Arg::new("force").long("force")
            .action(ArgAction::SetTrue).env("S20_FORCE")
            .help("Force"))
        .arg(Arg::new("items").value_name("ITEM")
            .env("S20_ITEMS").value_delimiter(',')
            .num_args(0..).action(ArgAction::Append).help("Items"))
        .arg(Arg::new("tail").value_name("TAIL").last(true)
            .env("S20_TAIL").value_delimiter(',')
            .num_args(0..).action(ArgAction::Append).help("Tail"))
        .subcommand(Command::new("trail").about("Trailing")
            .arg(Arg::new("cmd").value_name("CMD")
                .trailing_var_arg(true).env("S20_CMD")
                .num_args(0..).action(ArgAction::Append)
                .help("Cmd")))
}

// hintpath: every ValueHint variant x PathBuf / OsString
// parsers x hide_possible_values; hints bite in dynamic
// completion, run mode byte-compares help/parse.
fn hintpath() -> Command {
    Command::new("demo").version("1.0").about("Hint path app")
        .arg(Arg::new("file").long("file").value_name("FILE")
            .value_parser(clap::value_parser!(PathBuf))
            .value_hint(ValueHint::FilePath).help("File"))
        .arg(Arg::new("dir").long("dir").value_name("DIR")
            .value_hint(ValueHint::DirPath).help("Dir"))
        .arg(Arg::new("exe").long("exe").value_name("EXE")
            .value_hint(ValueHint::ExecutablePath).help("Exe"))
        .arg(Arg::new("host").long("host").value_name("HOST")
            .value_hint(ValueHint::Hostname).help("Host"))
        .arg(Arg::new("user").long("user").value_name("USER")
            .value_hint(ValueHint::Username).help("User"))
        .arg(Arg::new("url").long("url").value_name("URL")
            .value_hint(ValueHint::Url).help("Url"))
        .arg(Arg::new("mail").long("mail").value_name("MAIL")
            .value_hint(ValueHint::EmailAddress).help("Mail"))
        .arg(Arg::new("cmdname").long("cmdname").value_name("C")
            .value_hint(ValueHint::CommandName).help("Cmd name"))
        .arg(Arg::new("cmdstr").long("cmdstr").value_name("C")
            .value_hint(ValueHint::CommandString).help("Cmd string"))
        .arg(Arg::new("cmdargs").long("cmdargs").value_name("C")
            .value_hint(ValueHint::CommandWithArguments)
            .help("Cmd args"))
        .arg(Arg::new("any").long("any").value_name("ANY")
            .value_parser(clap::value_parser!(OsString))
            .value_hint(ValueHint::AnyPath).help("Any"))
        .arg(Arg::new("other").long("other").value_name("O")
            .value_hint(ValueHint::Other).help("Other"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"])
            .hide_possible_values(true)
            .value_hint(ValueHint::Other).help("Mode"))
        .arg(Arg::new("path").value_name("PATH")
            .value_parser(clap::value_parser!(PathBuf))
            .value_hint(ValueHint::AnyPath).help("Path"))
        .subcommand(Command::new("open").about("Open it")
            .arg(Arg::new("target").value_name("TARGET")
                .value_parser(clap::value_parser!(PathBuf))
                .value_hint(ValueHint::FilePath).help("Target")))
}

// derive9: derive-schema keys not in rounds 5-8:
// SetFalse field with default true, Option<bool>
// (num_args 0..=1 + default_missing), required Vec with
// delimiter + num_args range, SCREAMING_SNAKE_CASE rename
// (long --OUTPUT_DIR) + env + default, PathBuf field with
// default, flatten global env arg in a subcommand.
// Implicit PascalCase group per subcommand as clap_derive
// emits.
fn derive9() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 9")
        .subcommand_required(true).arg_required_else_help(true)
        .subcommand(Command::new("flags9").about("Bool fields")
            .arg(Arg::new("cache").long("cache")
                .action(ArgAction::SetFalse).default_value("true")
                .help("Cache"))
            .arg(Arg::new("color").long("color").value_name("COLOR")
                .num_args(0..=1).require_equals(true)
                .value_parser(clap::value_parser!(bool))
                .default_missing_value("true").help("Color"))
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).help("Verbose"))
            .group(ArgGroup::new("Flags9")
                .args(["cache", "color", "verbose"])
                .multiple(true)))
        .subcommand(Command::new("vec9").about("Vec fields")
            .arg(Arg::new("items").long("items").value_name("ITEM")
                .required(true).num_args(1..=3).value_delimiter(',')
                .action(ArgAction::Append).help("Items"))
            .arg(Arg::new("output_dir").long("OUTPUT_DIR")
                .value_name("OUTPUT_DIR").env("S20_OUTPUT_DIR")
                .default_value("out").help("Output dir"))
            .arg(Arg::new("config").long("config")
                .value_name("CONFIG")
                .value_parser(clap::value_parser!(PathBuf))
                .default_value("cfg.toml").help("Config"))
            .group(ArgGroup::new("Vec9")
                .args(["items", "output_dir", "config"])
                .multiple(true)))
        .subcommand(Command::new("flat9").about("Flatten global")
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S20_TOKEN").global(true).help("Token"))
            .arg(Arg::new("input").value_name("INPUT")
                .required(true).help("Input"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep")))
            .group(ArgGroup::new("Flat9")
                .args(["token", "input"]).multiple(true)))
}

// ignerr: ignore_errors(true) root x unknown / invalid /
// missing-required / conflicts, help+version under it,
// subcommand inheriting it and one explicitly off.
fn ignerr() -> Command {
    Command::new("demo").version("1.0").about("Ignore errors app")
        .ignore_errors(true)
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help("Name"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .help("Port"))
        .arg(Arg::new("req").long("req").value_name("REQ")
            .required(true).help("Req"))
        .arg(Arg::new("force").long("force")
            .action(ArgAction::SetTrue).conflicts_with("name")
            .help("Force"))
        .arg(Arg::new("first").value_name("FIRST").help("First"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("need").long("need").value_name("NEED")
                .required(true).help("Need"))
            .arg(Arg::new("opt").long("opt").value_name("O")
                .help("Opt")))
        .subcommand(Command::new("strict").about("Strict")
            .ignore_errors(false)
            .arg(Arg::new("need").long("need").value_name("NEED")
                .required(true).help("Need")))
}

// customparse: custom value validators (with a custom
// message) x env / invalid default / delimiter append /
// positional / subcommand positional. The Pirbaba side
// spells the same validators as fn(ptr,len) + message
// (CL13 spelling), so error text is byte-compared.
fn x_code(s: &str) -> Result<String, String> {
    if s.starts_with('x') {
        Ok(s.to_string())
    } else {
        Err("must start with x".to_string())
    }
}
fn even_len(s: &str) -> Result<String, String> {
    if s.len() % 2 == 0 {
        Ok(s.to_string())
    } else {
        Err("must have even length".to_string())
    }
}
fn customparse() -> Command {
    Command::new("demo").version("1.0").about("Custom parse app")
        .arg(Arg::new("code").long("code").value_name("CODE")
            .env("S20_CODE").value_parser(x_code).help("Code"))
        .arg(Arg::new("even").long("even").value_name("EVEN")
            .value_parser(even_len).help("Even"))
        .arg(Arg::new("plain").long("plain").value_name("PLAIN")
            .default_value("abc").value_parser(x_code).help("Plain"))
        .arg(Arg::new("tag").long("tag").value_name("TAG")
            .value_delimiter(',').action(ArgAction::Append)
            .value_parser(x_code).help("Tag"))
        .arg(Arg::new("word").value_name("WORD")
            .value_parser(even_len).help("Word"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("item").value_name("ITEM")
                .value_parser(x_code).help("Item")))
}

const TREES: &[&str] = &[
    "idxempty", "hidesub", "envterm", "hintpath",
    "derive9", "ignerr", "customparse",
];

fn tree(name: &str) -> Command {
    match name {
        "idxempty" => idxempty(),
        "hidesub" => hidesub(),
        "envterm" => envterm(),
        "hintpath" => hintpath(),
        "derive9" => derive9(),
        "ignerr" => ignerr(),
        _ => customparse(),
    }
}
fn ref_main() -> i32 {
    if std::env::var("S20_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S20_TREE").unwrap_or_else(|_| "idxempty".into());
    let factory = {
        let n = name.clone();
        move || tree(&n)
    };
    let done = clap_complete::CompleteEnv::with_factory(factory)
        .bin("demo")
        .completer("/opt/demo-bin/demo")
        .try_complete(std::env::args_os(), std::env::current_dir().ok().as_deref());
    match done {
        Ok(true) => return 0,
        Ok(false) => {}
        Err(e) => {
            let _ = e.print();
            return e.exit_code();
        }
    }
    let mut cmd = tree(&name);
    let argv: Vec<OsString> = std::env::args_os().collect();
    match cmd.try_get_matches_from_mut(argv) {
        Ok(m) => {
            let mut out = String::from("OK\n");
            dump(&m, 0, &mut out);
            print!("{out}");
            0
        }
        Err(e) => {
            let _ = e.print();
            e.exit_code()
        }
    }
}

// ---------- driver ----------
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z >> 27) ^ z;
        z
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[(self.next() % xs.len() as u64) as usize]
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone)]
struct Case {
    tree: &'static str,
    argv0: String,
    args: Vec<Vec<u8>>,
    env: Vec<(String, String)>,
}

fn s(v: &str) -> Vec<u8> {
    v.as_bytes().to_vec()
}

fn pools(tree: &str) -> (Vec<Vec<&'static str>>, Vec<&'static str>) {
    match tree {
        "idxempty" => (
            vec![
                vec![], vec!["gap"], vec!["mix"], vec!["help"],
                vec!["help", "gap"], vec!["help", "mix"],
                vec!["help", "help"],
            ],
            vec![
                "one", "two", "three", "four", "", "--name",
                "bob", "--name=", "--name=x", "--tag", "a", "b",
                "--tag=", "--tag=a", "-t", "-ta", "-t=", "--=x",
                "--=", "-=", "--", "-", "--bogus", "-x",
                "--help", "-h", "--version", "-V", "--opt",
                "--opt=", "--opt=y", "gap", "tail1", "--name=",
            ],
        ),
        "hidesub" => (
            vec![
                vec![], vec!["build"], vec!["secret"],
                vec!["deploy"], vec!["internal"], vec!["help"],
                vec!["help", "build"], vec!["help", "secret"],
                vec!["help", "deploy"], vec!["help", "internal"],
                vec!["help", "help"],
            ],
            vec![
                "build", "bui", "b", "secret", "sec", "s3cr3t",
                "shh", "--hidden-build", "-S", "-vS", "deploy",
                "dep", "d", "internal", "int", "wipe", "biuld",
                "secre", "deplpy", "--token", "tok", "--token=tok",
                "--release", "prod", "--force", "-v", "-vv",
                "--verbose", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-", "help",
            ],
        ),
        "envterm" => (
            vec![
                vec![], vec!["trail"], vec!["help"],
                vec!["help", "trail"],
            ],
            vec![
                "--nums", "1", "1,2", "1,2,3,4", "END", "x",
                "--nums=1,2", "--nums=END", "--words", "a;b",
                "a", "--words=a;b;c", "--mode", "auto", "manual",
                "bogus", "--force", "item1", "i1,i2", "--",
                "tail1", "t1,t2", "-5", "--help", "-h",
                "--version", "--bogus", "-x", "", "-", "trail",
                "--cmd", "echo", "hi there",
            ],
        ),
        "hintpath" => (
            vec![
                vec![], vec!["open"], vec!["help"],
                vec!["help", "open"],
            ],
            vec![
                "--file", "a.txt", "--file=/tmp/x y", "--dir",
                "/tmp", "--exe", "/bin/ls", "--host", "h.example",
                "--user", "bob", "--url", "https://x.y",
                "--mail", "a@b.c", "--cmdname", "ls",
                "--cmdstr", "ls -l", "--cmdargs", "ls -l /tmp",
                "--any", "p/q", "--other", "zzz", "--mode",
                "fast", "slow", "bogus", "path.txt", "ünïcode",
                "--help", "-h", "--version", "--bogus", "-x",
                "--", "", "-", "open", "target.txt",
            ],
        ),
        "derive9" => (
            vec![
                vec![], vec!["flags9"], vec!["vec9"],
                vec!["flat9"], vec!["flat9", "leaf"],
                vec!["help"], vec!["help", "flags9"],
                vec!["help", "vec9"], vec!["help", "flat9"],
            ],
            vec![
                "--cache", "--color", "--color=true",
                "--color=false", "--color=bogus", "-v", "-vv",
                "--verbose", "--items", "a", "a,b", "a,b,c,d",
                "--items=a,b", "--OUTPUT_DIR", "odir",
                "--output-dir", "odir2", "--config", "c.toml",
                "--token", "tok", "input.txt", "--deep",
                "--help", "-h", "--version", "--bogus", "-x",
                "", "-", "--", "leaf",
            ],
        ),
        "ignerr" => (
            vec![
                vec![], vec!["leaf"], vec!["strict"],
                vec!["help"], vec!["help", "leaf"],
                vec!["help", "strict"],
            ],
            vec![
                "--name", "bob", "--port", "80", "0", "65536",
                "abc", "--req", "rv", "--force", "firstval",
                "--bogus", "-x", "--need", "nv", "--opt", "ov",
                "--help", "-h", "--version", "-V", "--", "",
                "-", "leaf", "strict", "extra1", "extra2",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--code", "x1", "abc", "", "--code=x2",
                "--code=", "--even", "ab", "abc", "--even=abcd",
                "--plain", "xyz", "--tag", "x1,x2", "x1,abc",
                "--tag=x9", "word", "wxyz", "odd", "--help",
                "-h", "--version", "--bogus", "-x", "--", "-",
                "leaf", "xitem", "nope",
            ],
        ),
    }
}

fn gen_case(rng: &mut Rng, tree: &'static str) -> Case {
    let (prefixes, pool) = pools(tree);
    let mut args: Vec<Vec<u8>> = rng.pick(&prefixes).iter().map(|t| s(t)).collect();
    let extra = rng.below(5);
    for _ in 0..extra {
        args.push(s(rng.pick(&pool)));
    }
    let argv0 = "demo".to_string();
    let mut env: Vec<(String, String)> = vec![];
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), rng.pick(&["40", "60", "80", "100", "120", "200"]).to_string())),
        2 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "10", "20", "39"]).to_string())),
        3 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
        _ => {}
    }
    if tree == "envterm" {
        let vars: &[(&str, &[&str])] = &[
            ("S20_NUMS", &["1,2", "1,2,END,3", "END", "1,,2", "", "x,y", "1,2,3,4", "7"]),
            ("S20_WORDS", &["a;b", "a;b;", "", "solo", ";"]),
            ("S20_MODEV", &["auto", "manual", "bogus", ""]),
            ("S20_FORCE", &["true", "false", "bogus", ""]),
            ("S20_ITEMS", &["i1,i2", "", "solo", ","]),
            ("S20_TAIL", &["t1,t2", "", "solo"]),
            ("S20_CMD", &["echo hi", "", "ls -l"]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
            }
        }
    }
    if tree == "derive9" {
        if rng.below(3) == 0 {
            env.push(("S20_OUTPUT_DIR".into(), rng.pick(&["envout", "", "x y"]).to_string()));
        }
        if rng.below(3) == 0 {
            env.push(("S20_TOKEN".into(), rng.pick(&["envtok", "", "x y"]).to_string()));
        }
    }
    if tree == "customparse" && rng.below(3) == 0 {
        env.push(("S20_CODE".into(), rng.pick(&["xenv", "bad", "", "xyz"]).to_string()));
    }
    Case { tree, argv0, args, env }
}
struct Out {
    code: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn spawn(bin: &str, case: &Case, extra_env: &[(String, String)]) -> Out {
    let mut cmd = Proc::new(bin);
    cmd.arg0(&case.argv0)
        .args(case.args.iter().map(|a| OsString::from_vec(a.clone())))
        .env_clear()
        .env("S20_TREE", case.tree)
        .env("S20_MODE", "ref")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in case.env.iter().chain(extra_env.iter()) {
        cmd.env(k, v);
    }
    match cmd.output() {
        Ok(o) => Out {
            code: o.status.code().unwrap_or(-999),
            stdout: o.stdout,
            stderr: o.stderr,
        },
        Err(e) => Out { code: -998, stdout: vec![], stderr: e.to_string().into_bytes() },
    }
}

fn show(b: &[u8]) -> String {
    String::from_utf8_lossy(b).replace('\x1b', "<ESC>")
}

fn run_driver(mode: &str, pr_bin: &str, seed: u64, per_tree: usize, filter: Option<&str>) -> i32 {
    let self_bin = std::env::current_exe().unwrap().to_string_lossy().into_owned();
    let div_path = std::env::var("S20_DIV").unwrap_or_else(|_| "fuzz-r9-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["hidesub", "idxempty"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree {
                continue;
            }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x520);
        let mut exact = 0usize;
        let mut total = 0usize;
        let mut shown = 0usize;
        let mut causes: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..per_tree {
            let case = match mode {
                "dyn" => gen_dyn(&mut rng, tree),
                _ => gen_case(&mut rng, tree),
            };
            total += 1;
            if mode == "locale" {
                let loc = if i % 2 == 0 { "1" } else { "2" };
                let o = spawn(pr_bin, &case, &[("S20_LOCALE".into(), loc.into())]);
                let text = String::from_utf8_lossy(&o.stdout).into_owned()
                    + &String::from_utf8_lossy(&o.stderr);
                let bad_tag = ["{bin}", "{name}", "{usage}", "{all-args}", "{options}", "{before-help}", "{after-help}"]
                    .iter()
                    .any(|t| text.contains(t));
                if (o.code == 0 || o.code == 2) && !bad_tag {
                    exact += 1;
                } else {
                    *causes.entry(format!("locale rc={} bad_tag={bad_tag}", o.code)).or_default() += 1;
                    if shown < 10 {
                        shown += 1;
                        let _ = writeln!(div, "== locale {tree}#{i} loc={loc} argv0={:?} args={:?} env={:?} rc={}\n--out--\n{}\n--err--\n{}",
                            case.argv0, case.args.iter().map(|a| String::from_utf8_lossy(a).into_owned()).collect::<Vec<_>>(),
                            case.env, o.code, show(&o.stdout), show(&o.stderr));
                    }
                }
                continue;
            }
            let r = spawn(&self_bin, &case, &[]);
            let p = spawn(pr_bin, &case, &[]);
            if r.code == p.code && r.stdout == p.stdout && r.stderr == p.stderr {
                exact += 1;
            } else {
                let cause = classify(&case, &r, &p);
                *causes.entry(cause).or_default() += 1;
                if shown < 60 {
                    shown += 1;
                    let _ = writeln!(div, "== {mode} {tree}#{i} argv0={:?} args={:?} env={:?}\n--ref rc={} out--\n{}\n--ref err--\n{}\n--pr rc={} out--\n{}\n--pr err--\n{}",
                        case.argv0,
                        case.args.iter().map(|a| String::from_utf8_lossy(a).into_owned()).collect::<Vec<_>>(),
                        case.env, r.code, show(&r.stdout), show(&r.stderr),
                        p.code, show(&p.stdout), show(&p.stderr));
                }
            }
        }
        println!("{mode} {tree}: {exact}/{total} exact");
        for (c, n) in &causes {
            println!("  divergent x{n}: {c}");
        }
        grand_exact += exact;
        grand_total += total;
    }
    println!("{mode} TOTAL: {grand_exact}/{grand_total} exact (divergences: {div_path})");
    if grand_exact == grand_total { 0 } else { 1 }
}

fn classify(case: &Case, r: &Out, p: &Out) -> String {
    let ro0 = String::from_utf8_lossy(&r.stdout);
    let po0 = String::from_utf8_lossy(&p.stdout);
    if r.code == p.code && r.stderr == p.stderr {
        // oracle-quirk: subcommand-defined globals unreadable
        // at ancestors upstream (ids() yields them, accessors
        // panic; dump falls back to src=none idx=none no
        // values). Classify only when every differing line
        // has exactly that fallback shape on the ref side
        // and all other lines are identical.
        let rl: Vec<&str> = ro0.lines().collect();
        let pl: Vec<&str> = po0.lines().collect();
        if rl.len() == pl.len() && r.stdout != p.stdout {
            let mut quirk_only = true;
            let mut any = false;
            for (a, b) in rl.iter().zip(pl.iter()) {
                if a != b {
                    any = true;
                    let t = a.trim_start();
                    if !(t.starts_with("id=\"")
                        && t.contains("src=none idx=none vals=[] occ=[]"))
                    {
                        quirk_only = false;
                        break;
                    }
                }
            }
            if any && quirk_only {
                return "oracle-quirk sub-defined global src/idx".into();
            }
        }
    }
    let narrow = case.env.iter().any(|(k, v)| {
        k == "COLUMNS" && v.parse::<i64>().map(|n| n < 40).unwrap_or(false)
    });
    if narrow {
        return "COLUMNS narrow (<40, incl documented 0)".into();
    }
    if r.code != p.code {
        return format!("exit ref={} pr={}", r.code, p.code);
    }
    if ro0 != po0 {
        if ro0.lines().count() == po0.lines().count() {
            for (a, b) in ro0.lines().zip(po0.lines()) {
                if a != b {
                    return format!("stdout line: ref={a:?} pr={b:?}").chars().take(160).collect();
                }
            }
        }
        return "stdout shape".into();
    }
    let re = String::from_utf8_lossy(&r.stderr);
    let pe = String::from_utf8_lossy(&p.stderr);
    for (a, b) in re.lines().zip(pe.lines()) {
        if a != b {
            return format!("stderr line: ref={a:?} pr={b:?}").chars().take(160).collect();
        }
    }
    "stderr shape".into()
}

fn gen_dyn(rng: &mut Rng, tree: &'static str) -> Case {
    let shell = rng.pick(&["bash", "zsh", "fish", "elvish", "powershell"]);
    let (_, pool) = pools(tree);
    let mut words: Vec<Vec<u8>> = vec![s("demo")];
    let n = rng.below(4);
    for _ in 0..n {
        let t = rng.pick(&pool);
        words.push(s(t));
    }
    let cur = rng.pick(&[
        "", "-", "--", "--n", "--na", "--t", "--ta", "a", "b",
        "--name", "--tag", "gap", "help", "--bogus", "build",
        "bui", "secret", "sec", "shh", "deploy", "dep",
        "--hidden-build", "-S", "internal", "wipe", "--token",
        "--release", "--nums", "END", "--words", "--mode",
        "auto", "man", "--force", "trail", "--file", "--dir",
        "--exe", "--host", "--user", "--url", "--mail",
        "--cmdname", "--any", "--other", "fast", "slo",
        "open", "flags9", "vec9", "flat9", "--cache",
        "--color", "--items", "--OUTPUT_DIR", "--config",
        "--port", "--req", "leaf", "strict", "--need",
        "--code", "--even", "--plain", "x1", "--verb",
    ]);
    words.push(s(cur));
    let registration = rng.below(8) == 0;
    let mut env = vec![("COMPLETE".to_string(), shell.to_string())];
    let args = if registration {
        vec![]
    } else {
        env.push(("_CLAP_COMPLETE_INDEX".into(), (words.len() - 1).to_string()));
        env.push(("_CLAP_COMPLETE_COMP_TYPE".into(), rng.pick(&["9", "63", "33"]).to_string()));
        env.push(("_CLAP_COMPLETE_SPACE".into(), rng.pick(&["true", "false"]).to_string()));
        env.push(("_CLAP_IFS".into(), "\n".into()));
        let mut a = vec![s("--")];
        a.extend(words);
        a
    };
    Case { tree, argv0: "demo".into(), args, env }
}

fn main() {
    let mode = std::env::var("S20_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S20_MODE=run|dyn|locale clap-fuzz-r9 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261227);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

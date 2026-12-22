// Fuzz widening round 4 (Step 15 worker C): seeded differential
// harness, pirbaba-clap vs real clap 4.6.10. Tooling only.
//
// Modes (env S15_MODE):
//   ref     parse/dynamic entry for the tree in S15_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary
//   robust  driver: malformed argv/env cases, both sides
//   locale  driver: template+locale sanity on the Pirbaba
//           side only (locale is a Pirbaba extension with no
//           upstream counterpart; English is byte-compared
//           in `run` via the tmplloc tree)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S15_DIV (default
// fuzz-r4-div.txt in cwd), capped per tree.
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgMatches, ColorChoice, Command};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
use std::process::{Command as Proc, Stdio};

// ---------- dump (same shape as round-3 harness) ----------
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
        // Upstream quirk: ids() yields subcommand-defined
        // globals at ancestors, but value_source/index_of/
        // get_raw_occurrences panic there. Oracle fallbacks:
        // src/idx = none, one occurrence holding all values
        // (documented in README). The Pirbaba dump prints
        // real src/idx there; those lines are classified
        // oracle-quirk, not library divergence.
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

// extsub: derive external_subcommand shape (allow_external_subcommands
// at root + nested), known subs, globals, env/default.
fn extsub() -> Command {
    Command::new("demo").version("1.2.3").about("External app")
        .long_about("External app, long form")
        .allow_external_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S15_CFG").default_value("cfg").help("Config"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .subcommand(Command::new("run").about("Run it").visible_alias("r")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
        .subcommand(Command::new("plug").about("Plugin host")
            .allow_external_subcommands(true)
            .arg(Arg::new("dir").long("dir").value_name("DIR").help("Dir"))
            .subcommand(Command::new("list").about("List plugins")
                .arg(Arg::new("all").long("all").action(ArgAction::SetTrue).help("All"))))
        .subcommand(Command::new("hidden").about("Hidden sub").hide(true)
            .arg(Arg::new("x").long("x").help("X")))
}

// multicall: derive multicall shape; argv[0] basename dispatch.
fn multicall() -> Command {
    Command::new("demo").version("2.0").about("Multicall app")
        .multicall(true)
        .subcommand(Command::new("ls").about("List files")
            .arg(Arg::new("all").short('a').long("all").action(ArgAction::SetTrue).help("All"))
            .arg(Arg::new("long").short('l').action(ArgAction::SetTrue).help("Long"))
            .arg(Arg::new("path").value_name("PATH").help("Path")))
        .subcommand(Command::new("cp").about("Copy files")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("src").value_name("SRC").required(true).help("Source"))
            .arg(Arg::new("dst").value_name("DST").required(true).help("Dest")))
        .subcommand(Command::new("echo").about("Echo args")
            .arg(Arg::new("nonewline").short('n').action(ArgAction::SetTrue).help("No newline"))
            .arg(Arg::new("text").value_name("TEXT").num_args(0..).help("Text")))
        .subcommand(Command::new("demo").about("Self applet")
            .arg(Arg::new("name").long("name").value_name("NAME").help("Name")))
}

// vecpos: derive Vec<T> shapes — vec positional (1.. append),
// vec option, last vec, trailing_var_arg, delimiter vec,
// num_args ranges. Required-vec spelling is worker A's known
// residue, deliberately not exercised here.
fn vecpos() -> Command {
    Command::new("demo").version("1.2.3").about("Vec app")
        .arg(Arg::new("tag").long("tag").value_name("TAG")
            .action(ArgAction::Append).help("Tag"))
        .arg(Arg::new("pair").long("pair").value_name("P")
            .num_args(2).action(ArgAction::Append).help("Pair"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..=1).default_missing_value("yes").help("Opt"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(',').action(ArgAction::Append).help("Csv"))
        .arg(Arg::new("first").value_name("FIRST").help("First"))
        .arg(Arg::new("rest").value_name("REST")
            .num_args(1..).action(ArgAction::Append).help("Rest"))
        .subcommand(Command::new("tail").about("Trailing")
            .arg(Arg::new("cmd").value_name("CMD").required(true).help("Cmd"))
            .arg(Arg::new("args").value_name("ARGS")
                .num_args(1..).trailing_var_arg(true).allow_hyphen_values(true).help("Args")))
        .subcommand(Command::new("lasty").about("Last positional")
            .arg(Arg::new("head").value_name("HEAD").help("Head"))
            .arg(Arg::new("tailpos").value_name("TAIL")
                .last(true).num_args(1..).action(ArgAction::Append).help("Tail")))
        .subcommand(Command::new("many").about("Many values")
            .arg(Arg::new("item").long("item").value_name("I")
                .num_args(1..=3).action(ArgAction::Append).help("Item"))
            .arg(Arg::new("pos").value_name("POS").num_args(0..).help("Pos")))
}

// styled2: possible-values-with-help long suffix (round-3
// residue), all style slots, colour Always/Auto/Never via
// S15_STYLE, next_line_help, hide_possible_values.
fn styled2() -> Command {
    let styles = Styles::styled()
        .header(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD))
        .usage(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::UNDERLINE))
        .literal(Style::new().fg_color(Some(AnsiColor::Green.into())).effects(Effects::BOLD))
        .placeholder(Style::new().fg_color(Some(AnsiColor::Yellow.into())).effects(Effects::ITALIC))
        .error(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::BOLD))
        .valid(Style::new().fg_color(Some(AnsiColor::Blue.into())))
        .invalid(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::DIMMED))
        .context(Style::new().fg_color(Some(AnsiColor::White.into())))
        .context_value(Style::new().fg_color(Some(AnsiColor::Cyan.into())));
    let color = match std::env::var("S15_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    };
    Command::new("demo").version("1.2.3").about("Styled values app")
        .long_about("Styled values app, long form with enough words to wrap at narrow widths for sure")
        .color(color).styles(styles)
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").help("Fast mode help"),
                PossibleValue::new("slow").help("Slow mode help").alias("sl"),
                PossibleValue::new("auto").help("Auto mode").alias("a"),
                PossibleValue::new("secret").help("Secret mode").hide(true),
            ])
            .help("Mode").long_help("Mode, long form"))
        .arg(Arg::new("level").long("level").value_name("N")
            .value_parser(["low", "high"]).hide_possible_values(true)
            .help("Level"))
        .arg(Arg::new("wide").long("wide").value_name("W")
            .next_line_help(true)
            .help("Wide help that sits on the next line always"))
        .arg(Arg::new("name").long("name").value_name("NAME").required(true).help("Name"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("kind").long("kind").value_name("KIND")
                .value_parser([
                    PossibleValue::new("alpha").help("Alpha kind"),
                    PossibleValue::new("beta").help("Beta kind"),
                ])
                .help("Kind"))
            .arg(Arg::new("file").value_name("FILE").required(true).help("File")))
}

// tmplloc: help_template edge tags ({long_about} underscore
// extension + unterminated brace = round-3 residue) with
// locale combos. English byte-compared here; bn/banglish
// sanity-checked on the Pirbaba side in `locale` mode.
fn tmplloc() -> Command {
    Command::new("demo").version("4.5").author("Au Thor")
        .about("About text").long_about("Long about text here")
        .before_help("BH").after_help("AH")
        .before_long_help("BLH").after_long_help("ALH")
        .help_template("H[{long_about}]U[{bin}V[{about-with-newline}]W[{usage-heading}]\n{usage}\n{all-args}END {{name}} {name} S[{about-section}]T[{author-section}]U{bin")
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help_heading("Naming").help("Name"))
        .arg(Arg::new("plain").long("plain").help("Plain"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("go").about("Go").long_about("Go long")
            .help_template("GO {bin} [{long_about}] [{bogus-tag}] P{bin{about}Q{{\n{usage-heading} {usage}\n{options}~{positionals}~\n")
            .arg(Arg::new("x").long("x").value_name("X").help("X"))
            .arg(Arg::new("y").value_name("Y").help("Y")))
        .subcommand(Command::new("stop").about("Stop")
            .help_template("{tab}{name}\n{usage}\n{subcommands}"))
}

// deep4: 4-level nesting, globals at every level, propagate
// version, infer, args_conflicts_with_subcommands mid-tree.
fn deep4() -> Command {
    Command::new("demo").version("1.2.3").about("Deep app")
        .propagate_version(true).infer_long_args(true).infer_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S15_CFG").default_value("cfg").global(true).help("Config"))
        .subcommand(Command::new("remote").about("Remote").visible_alias("rem")
            .args_conflicts_with_subcommands(true)
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S15_TOKEN").global(true).help("Token"))
            .arg(Arg::new("midflag").long("midflag").action(ArgAction::SetTrue).help("Mid flag"))
            .subcommand(Command::new("add").about("Add")
                .arg(Arg::new("depth").long("depth").value_name("D")
                    .global(true).help("Depth"))
                .subcommand(Command::new("leaf").about("Leaf")
                    .arg(Arg::new("force").short('f').long("force")
                        .action(ArgAction::SetTrue).help("Force"))
                    .arg(Arg::new("url").value_name("URL").required(true).help("Url")))
                .subcommand(Command::new("twig").about("Twig")
                    .arg(Arg::new("size").long("size").value_name("S").help("Size"))))
            .subcommand(Command::new("remove").about("Remove")
                .arg(Arg::new("path").value_name("PATH").help("Path"))))
        .subcommand(Command::new("local").about("Local")
            .arg(Arg::new("own").long("own").value_name("OWN").help("Own"))
            .subcommand(Command::new("inner").about("Inner")
                .arg(Arg::new("deep").long("deep").action(ArgAction::SetTrue).help("Deep"))))
}

// order999: display_order edges (explicit >=1000 vs help/
// version = documented residue), headings, hidden args.
fn order999() -> Command {
    Command::new("demo").version("1.0").about("Order app")
        .arg(Arg::new("zeta").long("zeta").display_order(2000).help("Zeta"))
        .arg(Arg::new("alpha").long("alpha").display_order(0).help("Alpha"))
        .arg(Arg::new("mid").long("mid").display_order(999).help("Mid"))
        .arg(Arg::new("kilo").long("kilo").display_order(1000).help("Kilo"))
        .arg(Arg::new("plain").long("plain").help("Plain"))
        .arg(Arg::new("headed").long("headed").display_order(1500)
            .help_heading("Extra").help("Headed"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("late").about("Late sub").display_order(1001)
            .arg(Arg::new("x").long("x").help("X")))
        .subcommand(Command::new("early").about("Early sub").display_order(1)
            .arg(Arg::new("y").long("y").help("Y")))
        .subcommand(Command::new("plain-sub").about("Plain sub"))
}

const TREES: &[&str] = &[
    "extsub", "multicall", "vecpos", "styled2", "tmplloc", "deep4", "order999",
];

fn tree(name: &str) -> Command {
    match name {
        "extsub" => extsub(),
        "multicall" => multicall(),
        "vecpos" => vecpos(),
        "styled2" => styled2(),
        "tmplloc" => tmplloc(),
        "deep4" => deep4(),
        _ => order999(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S15_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S15_TREE").unwrap_or_else(|_| "extsub".into());
    // Dynamic completion entry (COMPLETE protocol), same bin /
    // completer spelling on both sides.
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
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z >> 31) ^ z;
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
    // (structured prefixes, token pool)
    match tree {
        "extsub" => (
            vec![
                vec![], vec!["run"], vec!["r"], vec!["plug"], vec!["plug", "list"],
                vec!["plug", "ext1"], vec!["frobnicate"], vec!["help"],
                vec!["help", "run"], vec!["help", "plug"], vec!["hidden"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--config", "f.cfg", "--config=x", "--name",
                "bob", "--help", "-h", "--version", "-V", "--bogus", "file.txt",
                "--", "-x", "a", "b", "--force", "-f", "list", "--all", "--dir",
                "d", "run", "plug", "ext2", "--name=bob", "", "-", "help",
            ],
        ),
        "multicall" => (
            vec![vec![], vec!["--help"], vec!["help"]],
            vec![
                "-a", "-l", "-al", "--all", "--help", "-h", "--version", "-V",
                "path", "src", "dst", "-f", "--force", "-n", "hello", "world",
                "--bogus", "--", "-x", "", "-", "--name", "bob", "ls", "cp",
            ],
        ),
        "vecpos" => (
            vec![
                vec![], vec!["tail"], vec!["tail", "cmd"], vec!["lasty"],
                vec!["many"], vec!["help"], vec!["help", "tail"],
                vec!["help", "lasty"], vec!["help", "many"],
            ],
            vec![
                "--tag", "t1", "--tag=t2", "--pair", "a", "b", "--opt",
                "--opt=yes", "--opt", "no", "--csv", "x,y,z", "--csv=",
                "one", "two", "three", "--help", "-h", "--version", "--",
                "-x", "--bogus", "", "-", "--item", "i1", "i2", "i3", "i4",
                "head", "tail1", "tail2",
            ],
        ),
        "styled2" => (
            vec![vec![], vec!["run"], vec!["help"], vec!["help", "run"]],
            vec![
                "--mode", "fast", "slow", "sl", "auto", "a", "secret", "bogus",
                "--mode=fast", "--level", "low", "high", "--wide", "w",
                "--name", "bob", "--name=bob", "input.txt", "--help", "-h",
                "--version", "--bogus", "--kind", "alpha", "beta", "file.txt",
                "--", "-x", "",
            ],
        ),
        "tmplloc" => (
            vec![
                vec![], vec!["go"], vec!["stop"], vec!["help"],
                vec!["help", "go"], vec!["help", "stop"], vec!["help", "help"],
            ],
            vec![
                "--name", "bob", "--plain", "posval", "--help", "-h",
                "--version", "-V", "--bogus", "--x", "xv", "yv", "--", "-x", "",
            ],
        ),
        "deep4" => (
            vec![
                vec![], vec!["remote"], vec!["rem"], vec!["remote", "add"],
                vec!["remote", "add", "leaf"], vec!["remote", "add", "twig"],
                vec!["remote", "remove"], vec!["local"], vec!["local", "inner"],
                vec!["help"], vec!["help", "remote"], vec!["help", "remote", "add"],
                vec!["help", "remote", "add", "leaf"], vec!["rem", "add", "leaf"],
                vec!["r"], vec!["remote", "a"], vec!["remote", "add", "l"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--verb", "--config", "c", "--config=c",
                "--token", "tok", "--midflag", "--depth", "3", "--force", "-f",
                "url", "--size", "9", "path", "--own", "o", "--deep",
                "--help", "-h", "--version", "-V", "--bogus", "--", "-x", "",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["late"], vec!["early"], vec!["plain-sub"],
                vec!["help"], vec!["help", "late"], vec!["help", "early"],
            ],
            vec![
                "--zeta", "--alpha", "--mid", "--kilo", "--plain", "--headed",
                "posval", "--help", "-h", "--version", "-V", "--bogus",
                "--x", "--y", "--", "-x", "",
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
    let argv0 = if tree == "multicall" {
        rng.pick(&[
            "ls", "cp", "echo", "demo", "bogus", "/usr/bin/ls", "./cp",
            "help", "", "LS", "echo.exe",
        ])
        .to_string()
    } else {
        "demo".to_string()
    };
    let mut env: Vec<(String, String)> = vec![];
    // terminal width matrix incl. documented COLUMNS=0 deviation
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), rng.pick(&["40", "60", "80", "100", "120", "200"]).to_string())),
        2 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "10", "20"]).to_string())),
        3 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
        _ => {}
    }
    if tree == "styled2" {
        env.push(("S15_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
        match rng.below(5) {
            0 => env.push(("NO_COLOR".into(), rng.pick(&["1", "", "0"]).to_string())),
            1 => env.push(("CLICOLOR_FORCE".into(), rng.pick(&["1", "0", ""]).to_string())),
            2 => {
                env.push(("NO_COLOR".into(), "1".into()));
                env.push(("CLICOLOR_FORCE".into(), "1".into()));
            }
            3 => env.push(("TERM".into(), rng.pick(&["dumb", "xterm-256color", ""]).to_string())),
            _ => {}
        }
        if rng.below(4) == 0 {
            env.push(("CLICOLOR".into(), rng.pick(&["0", "1", ""]).to_string()));
        }
    }
    if tree == "extsub" || tree == "deep4" {
        if rng.below(3) == 0 {
            env.push(("S15_CFG".into(), rng.pick(&["envcfg", "", "x y"]).to_string()));
        }
        if rng.below(4) == 0 {
            env.push(("S15_TOKEN".into(), "envtok".into()));
        }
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
        .env("S15_TREE", case.tree)
        .env("S15_MODE", "ref")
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
    let div_path = std::env::var("S15_DIV").unwrap_or_else(|_| "fuzz-r4-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "dyn" => vec!["extsub", "vecpos", "deep4", "styled2"],
        "robust" => TREES.to_vec(),
        "locale" => vec!["tmplloc"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree {
                continue;
            }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x515);
        let mut exact = 0usize;
        let mut total = 0usize;
        let mut shown = 0usize;
        let mut causes: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..per_tree {
            let case = match mode {
                "dyn" => gen_dyn(&mut rng, tree),
                "robust" => gen_robust(&mut rng, tree, i),
                "locale" => gen_case(&mut rng, tree),
                _ => gen_case(&mut rng, tree),
            };
            total += 1;
            if mode == "locale" {
                // Pirbaba-side sanity: bn (1) / banglish (2)
                // renders must not crash/hang, must substitute
                // template tags, exit in {0,2}.
                let loc = if i % 2 == 0 { "1" } else { "2" };
                let o = spawn(pr_bin, &case, &[("S15_LOCALE".into(), loc.into())]);
                let text = String::from_utf8_lossy(&o.stdout).into_owned()
                    + &String::from_utf8_lossy(&o.stderr);
                let bad_tag = ["{bin}", "{name}", "{usage}", "{all-args}", "{options}"]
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
    // Coarse buckets for itemisation; details in div file.
    let narrow = case.env.iter().any(|(k, v)| {
        k == "COLUMNS" && v.parse::<i64>().map(|n| n < 40).unwrap_or(false)
    });
    if narrow {
        return "COLUMNS narrow (<40, incl documented 0)".into();
    }
    let ro0 = String::from_utf8_lossy(&r.stdout);
    let po0 = String::from_utf8_lossy(&p.stdout);
    if case.tree == "vecpos" && ro0.contains("occ=[[") && po0.contains("occ=[[") {
        // Vec-positional occurrence recording split per value:
        // worker A known residue (implicit-group/vec recording).
        let strip = |x: &str| -> String {
            x.lines()
                .map(|l| match l.find(" occ=") {
                    Some(i) => &l[..i],
                    None => l,
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        if strip(&ro0) == strip(&po0) && r.code == p.code {
            return "known-A vec occurrence recording".into();
        }
    }
    if r.code == p.code && r.stderr == p.stderr {
        let norm = |x: &[u8]| -> String {
            String::from_utf8_lossy(x)
                .lines()
                .map(|l| {
                    if l.starts_with("id=\"token\"") || l.starts_with("id=\"depth\"") {
                        "sub-defined-global".to_string()
                    } else {
                        l.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        if norm(&r.stdout) == norm(&p.stdout) && r.stdout != p.stdout && (ro0.contains("id=\"token\"") || ro0.contains("id=\"depth\"")) {
            return "oracle-quirk sub-defined global src/idx".into();
        }
    }
    if r.code != p.code {
        return format!("exit ref={} pr={}", r.code, p.code);
    }
    let ro = String::from_utf8_lossy(&r.stdout);
    let po = String::from_utf8_lossy(&p.stdout);
    if ro != po {
        if ro.lines().count() == po.lines().count() {
            // first differing line pair, truncated
            for (a, b) in ro.lines().zip(po.lines()) {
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
        // completion words: mostly flag-ish / partial tokens
        let t = rng.pick(&pool);
        words.push(s(t));
    }
    // current partial word
    let cur = rng.pick(&["", "-", "--", "--m", "--mo", "--n", "r", "run", "f", "--mode", "fa", "--tag", "--verbose", "help", "--bogus", "remote", "add", "--config", "x"]);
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

fn gen_robust(rng: &mut Rng, tree: &'static str, i: usize) -> Case {
    // Malformed argv/env/unicode; both sides compared where
    // upstream defines behaviour, crash/hang shows as rc.
    let bad: Vec<Vec<u8>> = vec![
        vec![0xff, 0xfe, b'a'],
        s("--\u{fffd}"),
        s("বাংলা"),
        s("😀😀😀"),
        s("e\u{301}\u{301}\u{301}"),
        s("\u{200d}\u{200d}"),
        s("a\0b".trim_end_matches('\0')),
        s(&"x".repeat(5000)),
        s(&format!("--{}", "a".repeat(2000))),
        s("----"),
        s("---help"),
        s("--=x"),
        s("-="),
        s("--help=x"),
        s("--version=x"),
        s("-hV"),
        s("-Vh"),
        s("--ver"),
        s("\t"),
        s(" "),
        s("--name"),
        s("\u{1b}[31mred\u{1b}[0m"),
        s("中文中文中文"),
        s(&"-".repeat(100)),
        s(&"=".repeat(100)),
    ];
    let (_, pool) = pools(tree);
    let mut args: Vec<Vec<u8>> = vec![];
    let n = 1 + rng.below(4);
    for _ in 0..n {
        if rng.below(2) == 0 {
            args.push(rng.pick(&bad).clone());
        } else {
            args.push(s(rng.pick(&pool)));
        }
    }
    let mut env = vec![];
    match i % 6 {
        0 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "3", "7", "13", "100000", "-1", "0x10", ""]).to_string())),
        1 => env.push(("S15_CFG".into(), "বাংলা😀".into())),
        2 => env.push(("NO_COLOR".into(), "\u{1b}".into())),
        3 => env.push(("TERM".into(), "".into())),
        4 => env.push(("S15_STYLE".into(), rng.pick(&["always", "auto", "never", "bogus"]).to_string())),
        _ => {}
    }
    let argv0 = if tree == "multicall" {
        rng.pick(&["ls", "cp", "echo", "", "বাংলা", "/x/y/ls", "ls/"]).to_string()
    } else {
        "demo".into()
    };
    Case { tree, argv0, args, env }
}

fn main() {
    let mode = std::env::var("S15_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S15_MODE=run|dyn|robust|locale clap-fuzz-r4 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261222);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

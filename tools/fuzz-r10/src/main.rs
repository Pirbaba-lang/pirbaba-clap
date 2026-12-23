// Fuzz widening round 10 (Step 21 worker B): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S21_MODE):
//   ref     parse/dynamic entry for the tree in S21_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: tmplloccol + flagdyn sanity on the
//           Pirbaba side only (bn/banglish locale is a
//           Pirbaba extension with no upstream counterpart;
//           English byte-compared in `run` via those trees)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S21_DIV (default
// fuzz-r10-div.txt in cwd), capped per tree.
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command};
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
// Round 10 families: misspos, multienv, derive10,
// tmplloccol, extglobconf, rangdelim, flagdyn. Combinations
// not covered by rounds 4/5/6/7/8/9 (see README).

fn styled() -> Styles {
    Styles::styled()
        .header(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD))
        .usage(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::UNDERLINE))
        .literal(Style::new().fg_color(Some(AnsiColor::Green.into())).effects(Effects::BOLD))
        .placeholder(Style::new().fg_color(Some(AnsiColor::Yellow.into())).effects(Effects::ITALIC))
        .error(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::BOLD))
        .valid(Style::new().fg_color(Some(AnsiColor::Blue.into())))
        .invalid(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::DIMMED))
        .context(Style::new().fg_color(Some(AnsiColor::White.into())))
        .context_value(Style::new().fg_color(Some(AnsiColor::Cyan.into())))
}

fn style_color() -> ColorChoice {
    match std::env::var("S21_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// misspos: allow_missing_positional x variadic positional x
// required tail x flags/options interleaved, a plain
// (setting off) contrast subcommand and a required-variadic
// subcommand. Not exercised by rounds 4-9 (in-binary only).
fn misspos() -> Command {
    Command::new("demo").version("1.0").about("Missing positional app")
        .allow_missing_positional(true)
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue).help("Flag"))
        .arg(Arg::new("opt").long("opt").value_name("O").help("Opt"))
        .arg(Arg::new("multi").value_name("MULTI").num_args(0..)
            .action(ArgAction::Append).help("Multi"))
        .arg(Arg::new("last").value_name("LAST").required(true).help("Last"))
        .subcommand(Command::new("pair").about("Pair missing")
            .allow_missing_positional(true)
            .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue).help("Flag"))
            .arg(Arg::new("mid").value_name("MID").help("Mid"))
            .arg(Arg::new("tail").value_name("TAIL").required(true).help("Tail")))
        .subcommand(Command::new("plain").about("Plain contrast")
            .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue).help("Flag"))
            .arg(Arg::new("multi").value_name("MULTI").num_args(1..)
                .action(ArgAction::Append).required(true).help("Multi"))
            .arg(Arg::new("last").value_name("LAST").required(true).help("Last")))
        .subcommand(Command::new("reqmulti").about("Required multi")
            .allow_missing_positional(true)
            .arg(Arg::new("items").value_name("ITEM").num_args(1..)
                .action(ArgAction::Append).required(true).help("Items"))
            .arg(Arg::new("last").value_name("LAST").required(true).help("Last")))
}

// multienv: multicall x env (applet env flag/count/typed/
// delimiter-free values, global env args, env conflicts,
// propagate_version, argv[0] basename dispatch). Rounds
// 4/5/8 multicall trees carried no env matrix.
fn multienv() -> Command {
    Command::new("demo").version("2.0").about("Multicall env app")
        .multicall(true).propagate_version(true)
        .subcommand(Command::new("git").about("Git applet")
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).env("S21_VERB").global(true).help("Verbose"))
            .arg(Arg::new("config").long("config").value_name("FILE")
                .env("S21_CFG").default_value("cfg").global(true).help("Config"))
            .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)
                .env("S21_FORCE").conflicts_with("name").help("Force"))
            .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
            .subcommand(Command::new("status").about("Status")
                .arg(Arg::new("short").short('s').long("short")
                    .action(ArgAction::SetTrue).env("S21_SHORT").help("Short")))
            .subcommand(Command::new("remote").about("Remote")
                .allow_external_subcommands(true)
                .arg(Arg::new("token").long("token").value_name("TOK")
                    .env("S21_TOKEN").global(true).help("Token"))
                .subcommand(Command::new("add").about("Add remote")
                    .arg(Arg::new("url").value_name("URL").required(true).help("Url")))))
        .subcommand(Command::new("ls").about("List files")
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).env("S21_ALL").global(true).help("All"))
            .arg(Arg::new("level").long("level").value_name("L")
                .value_parser(clap::value_parser!(u64).range(0..=9))
                .env("S21_LEVEL").default_value("1").help("Level"))
            .arg(Arg::new("path").value_name("PATH").num_args(0..)
                .action(ArgAction::Append).help("Path"))
            .subcommand(Command::new("inner").about("Inner ls")
                .arg(Arg::new("deep").long("deep").action(ArgAction::SetTrue)
                    .env("S21_DEEP").help("Deep"))))
        .subcommand(Command::new("demo").about("Self applet")
            .arg_required_else_help(true)
            .arg(Arg::new("name").long("name").value_name("NAME")
                .env("S21_NAME").help("Name")))
}

// derive10: derive-schema widen past rounds 5-9: field
// aliases (visible/hidden long+short), hidden field,
// hide_default_value + hide_env_values, typed
// num_args(0..=1) default_missing with default, Vec<PathBuf>
// ';' delimiter, ValueEnum ignore_case + alias, flatten
// global env with default. Implicit PascalCase group per
// subcommand as clap_derive emits.
fn derive10() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 10")
        .subcommand_required(true).arg_required_else_help(true)
        .subcommand(Command::new("alias10").about("Alias fields")
            .arg(Arg::new("output").short('o').long("output").value_name("OUT")
                .visible_alias("out").alias("o2")
                .visible_short_alias('O').short_alias('0').help("Output"))
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).visible_alias("verb").help("Verbose"))
            .arg(Arg::new("secret").long("secret").value_name("SEC")
                .hide(true).env("S21_SECRET").hide_env_values(true).help("Secret"))
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S21_DTOK").hide_env_values(true)
                .default_value("dtok").hide_default_value(true).help("Token"))
            .group(ArgGroup::new("Alias10")
                .args(["output", "verbose", "secret", "token"]).multiple(true)))
        .subcommand(Command::new("typed10").about("Typed fields")
            .arg(Arg::new("level").long("level").value_name("L")
                .num_args(0..=1).require_equals(true)
                .value_parser(clap::value_parser!(u64).range(0..=9))
                .default_missing_value("3").default_value("1").help("Level"))
            .arg(Arg::new("paths").long("paths").value_name("P")
                .value_delimiter(';').action(ArgAction::Append)
                .value_parser(clap::value_parser!(PathBuf)).help("Paths"))
            .arg(Arg::new("mode").long("mode").value_name("MODE")
                .value_parser([
                    PossibleValue::new("fast").alias("f").help("Fast"),
                    PossibleValue::new("slow").help("Slow"),
                ])
                .ignore_case(true).help("Mode"))
            .group(ArgGroup::new("Typed10")
                .args(["level", "paths", "mode"]).multiple(true)))
        .subcommand(Command::new("flat10").about("Flatten global")
            .arg(Arg::new("home").long("home").value_name("HOME")
                .env("S21_HOME").default_value("/home/x").global(true).help("Home"))
            .arg(Arg::new("input").value_name("INPUT").required(true).help("Input"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("deep").long("deep").action(ArgAction::SetTrue).help("Deep")))
            .group(ArgGroup::new("Flat10").args(["home", "input"]).multiple(true)))
}

// tmplloccol: help template x colour/styled matrix x
// display_order x help headings x next_line_help x
// env/default/possible-value suffixes. English
// byte-compared; Bangla/Banglish locale sanity in
// `locale` mode.
fn tmplloccol() -> Command {
    Command::new("demo").version("4.2").about("Template colour app")
        .long_about("Template colour app, long form with several words to wrap")
        .author("Team <t@x>")
        .before_help("Before help text").after_help("After help text")
        .before_long_help("Before long help text")
        .after_long_help("After long help text")
        .help_template("{before-help}{about-with-newline}{usage-heading} {usage}\n\n{options}{positionals}{subcommands}{after-help}")
        .color(style_color()).styles(styled())
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S21_HOST").default_value("localhost")
            .help_heading("Network").display_order(2)
            .help("Host name to connect to for the remote service")
            .long_help("Host name to connect to for the remote service, long form"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .default_value("8080").help_heading("Network").display_order(1)
            .help("Port number"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true).display_order(3)
            .help("Verbose output with a long explanation that wraps around"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f").help("Fast mode"),
                PossibleValue::new("slow").help("Slow mode"),
            ])
            .help("Mode"))
        .arg(Arg::new("input").value_name("INPUT")
            .help("Input file to process with a long explanation"))
        .arg(Arg::new("output").value_name("OUTPUT").display_order(1)
            .help("Output file"))
        .subcommand(Command::new("serve").about("Serve it").display_order(2)
            .help_template("{tab}{name} {version}\n{about-with-newline}{all-args}")
            .arg(Arg::new("bind").long("bind").value_name("ADDR")
                .default_value("0.0.0.0").help("Bind address"))
            .arg(Arg::new("root").value_name("ROOT").help("Root dir")))
        .subcommand(Command::new("build").about("Build it").display_order(1)
            .arg(Arg::new("release").long("release").action(ArgAction::SetTrue)
                .help("Release"))
            .arg(Arg::new("target").value_name("TARGET").help("Target")))
}

// extglobconf: external subcommands x global args x
// conflicts/requires (global vs root, global vs subcommand
// arg, nested external host with its own conflicting
// global). Rounds 4/5 external trees had globals but no
// conflict/requires web.
fn extglobconf() -> Command {
    Command::new("demo").version("1.0").about("External global conflict app")
        .allow_external_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S21_XCFG").default_value("cfg").global(true)
            .conflicts_with("force").help("Config"))
        .arg(Arg::new("force").long("force").action(ArgAction::SetTrue).global(true).help("Force"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env("S21_XTOKEN").global(true).help("Token"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .requires("token").help("Name"))
        .subcommand(Command::new("known").about("Known sub")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .conflicts_with("verbose").help("Opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("host").about("External host")
            .allow_external_subcommands(true)
            .arg(Arg::new("key").long("key").value_name("KEY")
                .global(true).conflicts_with("config").help("Key"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("opt2").long("opt2").value_name("O2").help("Opt2"))))
}

// rangdelim: num_args ranges x delimiters x require_equals
// x default_values/default_missing x typed and
// possible-value (ignore_case) delimiter lists x env on a
// ranged delimiter arg x append occurrences.
fn rangdelim() -> Command {
    Command::new("demo").version("1.0").about("Range delimiter app")
        .arg(Arg::new("nums").long("nums").value_name("N")
            .env("S21_NUMS").value_delimiter(',').num_args(1..=3)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64)).help("Nums"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(';').num_args(2..=4).action(ArgAction::Append)
            .require_equals(true).default_values(["d1", "d2"]).help("Csv"))
        .arg(Arg::new("tags").long("tags").value_name("T")
            .value_delimiter(',').num_args(0..=2).action(ArgAction::Append)
            .require_equals(true).default_missing_value("t0").help("Tags"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_delimiter(',').num_args(1..=2).action(ArgAction::Append)
            .value_parser(["fast", "slow"]).ignore_case(true).help("Mode"))
        .arg(Arg::new("items").value_name("ITEM")
            .value_delimiter(',').num_args(0..).action(ArgAction::Append)
            .help("Items"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("pair").long("pair").value_name("P")
                .value_delimiter(':').num_args(2).action(ArgAction::Append)
                .help("Pair"))
            .arg(Arg::new("maybe").long("maybe").value_name("M")
                .num_args(0..=1).require_equals(true)
                .default_missing_value("m").default_value("d").help("Maybe")))
}

// flagdyn: subcommand flag aliases (visible/hidden long
// and short) x arg aliases x infer_subcommands /
// infer_long_args x styled x env global; dynamic mode
// aims completion words at the alias surface. English
// byte-compared; locale sanity in `locale` mode.
fn flagdyn() -> Command {
    Command::new("demo").version("3.0").long_version("3.0-long")
        .about("Flag dynamic app")
        .long_about("Flag dynamic app, long form with words")
        .infer_subcommands(true).infer_long_args(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S21_FCFG").default_value("cfg").global(true).help("Config"))
        .subcommand(Command::new("build").about("Build it")
            .long_about("Build it, long form")
            .visible_alias("b")
            .visible_long_flag_alias("compile").long_flag_alias("make")
            .visible_short_flag_alias('B').short_flag_alias('k')
            .arg(Arg::new("release").short('r').long("release")
                .action(ArgAction::SetTrue).visible_alias("rel").help("Release"))
            .arg(Arg::new("target").long("target").value_name("T")
                .required(true).visible_alias("tgt").help("Target")))
        .subcommand(Command::new("test").about("Test it")
            .long_flag_alias("check").short_flag_alias('t')
            .arg(Arg::new("filter").long("filter").value_name("F")
                .alias("f").visible_alias("filt").help("Filter"))
            .arg(Arg::new("name").value_name("NAME").help("Name")))
        .subcommand(Command::new("clean").about("Clean it")
            .visible_long_flag_alias("wipe")
            .arg(Arg::new("all").long("all").action(ArgAction::SetTrue)
                .conflicts_with("dry-run").help("All"))
            .arg(Arg::new("dry-run").long("dry-run").action(ArgAction::SetTrue)
                .help("Dry run")))
}

const TREES: &[&str] = &[
    "misspos", "multienv", "derive10", "tmplloccol",
    "extglobconf", "rangdelim", "flagdyn",
];

fn tree(name: &str) -> Command {
    match name {
        "misspos" => misspos(),
        "multienv" => multienv(),
        "derive10" => derive10(),
        "tmplloccol" => tmplloccol(),
        "extglobconf" => extglobconf(),
        "rangdelim" => rangdelim(),
        _ => flagdyn(),
    }
}
fn ref_main() -> i32 {
    if std::env::var("S21_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S21_TREE").unwrap_or_else(|_| "misspos".into());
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
        "misspos" => (
            vec![
                vec![], vec!["pair"], vec!["plain"],
                vec!["reqmulti"], vec!["help"],
                vec!["help", "pair"], vec!["help", "plain"],
                vec!["help", "reqmulti"], vec!["help", "help"],
            ],
            vec![
                "a", "b", "c", "d", "--flag", "--opt", "ov",
                "--opt=ov", "--", "-", "", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "pair",
                "plain", "reqmulti", "last1",
            ],
        ),
        "multienv" => (
            vec![
                vec![], vec!["status"], vec!["remote"],
                vec!["remote", "add"], vec!["inner"],
                vec!["help"], vec!["help", "status"],
                vec!["help", "remote"], vec!["help", "inner"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--config", "f.toml",
                "--config=f.toml", "--force", "--name", "bob",
                "-s", "--short", "--token", "tok", "https://x",
                "extcmd", "--bogus", "-a", "--all", "--level",
                "3", "9", "10", "x", "--level=3", "path1",
                "p1", "p2", "--deep", "--help", "-h",
                "--version", "-V", "--", "", "-", "status",
                "remote", "add", "inner",
            ],
        ),
        "derive10" => (
            vec![
                vec![], vec!["alias10"], vec!["typed10"],
                vec!["flat10"], vec!["flat10", "leaf"],
                vec!["help"], vec!["help", "alias10"],
                vec!["help", "typed10"], vec!["help", "flat10"],
            ],
            vec![
                "-o", "out.txt", "--output", "--out", "--o2",
                "-O", "-0", "-v", "-vv", "--verbose", "--verb",
                "--secret", "shh", "--token", "tok", "--level",
                "--level=3", "--level=9", "--level=10",
                "--level=x", "--paths", "a;b", "a", "a;;b",
                "--paths=a;b", "--mode", "fast", "FAST", "f",
                "F", "slow", "bogus", "--home", "/h",
                "input.txt", "--deep", "--help", "-h",
                "--version", "--bogus", "-x", "", "-", "--",
                "leaf",
            ],
        ),
        "tmplloccol" => (
            vec![
                vec![], vec!["serve"], vec!["build"],
                vec!["help"], vec!["help", "serve"],
                vec!["help", "build"], vec!["help", "help"],
            ],
            vec![
                "--host", "h.example", "--host=h", "--port",
                "80", "0", "65536", "x", "-v", "-vv",
                "--verbose", "--mode", "fast", "f", "slow",
                "bogus", "in.txt", "out.txt", "--bind",
                "127.0.0.1", "rootdir", "--release", "tgt",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-", "serve", "build",
            ],
        ),
        "extglobconf" => (
            vec![
                vec![], vec!["known"], vec!["host"],
                vec!["host", "leaf"], vec!["help"],
                vec!["help", "known"], vec!["help", "host"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--config", "f.toml",
                "--config=f.toml", "--force", "--token", "tok",
                "--name", "bob", "--opt", "ov", "pos1",
                "--key", "k1", "--opt2", "o2", "extcmd",
                "other-ext", "--bogus", "-x", "arg1", "--",
                "--help", "-h", "--version", "-V", "", "-",
                "known", "host", "leaf",
            ],
        ),
        "rangdelim" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--nums", "1", "1,2", "1,2,3,4", "x", "-5",
                "--nums=1,2", "--csv", "--csv=a;b",
                "--csv=a;b;c;d;e", "--csv=a", "a;b", "--tags",
                "--tags=a", "--tags=a,b", "--tags=a,b,c",
                "--tags=", "--mode", "fast", "FAST,slow",
                "fast,slow,bogus", "bogus", "i1", "i1,i2",
                "--pair", "a:b", "a", "a:b:c", "--pair=a:b",
                "--maybe", "--maybe=x", "--help", "-h",
                "--version", "--bogus", "-x", "--", "", "-",
                "leaf",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["build"], vec!["test"],
                vec!["clean"], vec!["help"],
                vec!["help", "build"], vec!["help", "test"],
                vec!["help", "clean"], vec!["help", "help"],
            ],
            vec![
                "build", "bui", "b", "--compile", "--make",
                "-B", "-k", "-vB", "test", "tes", "--check",
                "-t", "clean", "cle", "--wipe", "--release",
                "--rel", "-r", "--target", "tgt1", "--tgt",
                "tgt2", "--filter", "f1", "--f", "--filt",
                "name1", "--all", "--dry-run", "-v", "-vv",
                "--verbose", "--verb", "--config", "f.toml",
                "--conf", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-", "help",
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
    // multicall: argv[0] basename dispatch on both sides
    let argv0 = if tree == "multienv" {
        rng.pick(&[
            "git", "ls", "demo", "bogus", "/usr/bin/git", "./ls",
            "help", "", "GIT", "git.exe", "/opt/bin/demo",
        ])
        .to_string()
    } else {
        "demo".to_string()
    };
    let mut env: Vec<(String, String)> = vec![];
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), rng.pick(&["40", "60", "80", "100", "120", "200"]).to_string())),
        2 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "10", "20", "39"]).to_string())),
        3 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
        _ => {}
    }
    if tree == "tmplloccol" || tree == "flagdyn" {
        env.push(("S21_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
    let vars: &[(&str, &[&str])] = match tree {
        "multienv" => &[
            ("S21_VERB", &["1", "2", "0", "bogus", ""]),
            ("S21_CFG", &["envcfg", "", "x y"]),
            ("S21_FORCE", &["true", "false", "bogus", ""]),
            ("S21_SHORT", &["true", "false", "bogus", ""]),
            ("S21_TOKEN", &["envtok", "", "x y"]),
            ("S21_ALL", &["true", "false", "bogus", ""]),
            ("S21_LEVEL", &["3", "9", "10", "x", ""]),
            ("S21_DEEP", &["true", "false", "bogus", ""]),
            ("S21_NAME", &["envname", "", "x y"]),
        ],
        "derive10" => &[
            ("S21_SECRET", &["envsec", "", "x y"]),
            ("S21_DTOK", &["envtok", "", "x y"]),
            ("S21_HOME", &["/envhome", "", "x y"]),
        ],
        "tmplloccol" => &[("S21_HOST", &["envhost", "", "x y"])],
        "extglobconf" => &[
            ("S21_XCFG", &["envcfg", "", "x y"]),
            ("S21_XTOKEN", &["envtok", "", "x y"]),
        ],
        "rangdelim" => &[
            ("S21_NUMS", &["1,2", "1,2,3,4", "", "x,y", "7", "-1,2"]),
        ],
        "flagdyn" => &[("S21_FCFG", &["envcfg", "", "x y"])],
        _ => &[],
    };
    for (k, vals) in vars {
        if rng.below(3) == 0 {
            env.push((k.to_string(), rng.pick(vals).to_string()));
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
        .env("S21_TREE", case.tree)
        .env("S21_MODE", "ref")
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
    let div_path = std::env::var("S21_DIV").unwrap_or_else(|_| "fuzz-r10-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["tmplloccol", "flagdyn"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree {
                continue;
            }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x521);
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
                let o = spawn(pr_bin, &case, &[("S21_LOCALE".into(), loc.into())]);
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
        "", "-", "--", "--f", "--fl", "--o", "--opt", "a", "b",
        "pair", "plain", "reqmulti", "help", "--bogus",
        "status", "remote", "add", "inner", "--verbose",
        "--config", "--force", "--name", "--short", "--token",
        "--all", "--level", "--deep", "alias10", "typed10",
        "flat10", "--output", "--out", "--o2", "-O", "-0",
        "--verb", "--secret", "--level=", "--paths", "--mode",
        "fast", "FAST", "f", "slo", "--home", "serve", "build",
        "--host", "--port", "--bind", "--release", "known",
        "host", "leaf", "--key", "--opt2", "extcmd", "--nums",
        "--csv", "--tags", "--pair", "--maybe", "bui", "b",
        "--compile", "--comp", "--make", "--mak", "-B", "-k",
        "test", "tes", "--check", "--che", "-t", "clean",
        "cle", "--wipe", "--wip", "--rel", "--target", "--tgt",
        "--filter", "--filt", "--all", "--dry-run", "--conf",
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
    // multicall dynamic: argv0 is the applet name on both sides
    let argv0 = if tree == "multienv" {
        rng.pick(&["git", "ls", "demo", "bogus", "/usr/bin/git"]).to_string()
    } else {
        "demo".to_string()
    };
    if tree == "tmplloccol" || tree == "flagdyn" {
        env.push(("S21_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
    }
    Case { tree, argv0, args, env }
}

fn main() {
    let mode = std::env::var("S21_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S21_MODE=run|dyn|locale clap-fuzz-r10 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261228);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

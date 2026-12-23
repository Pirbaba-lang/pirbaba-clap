// Fuzz widening round 11 (Step 22 worker A): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S22_MODE): ref / run / dyn / locale, same
// contract as round 10. Dyn is widened: 900/tree = 6300,
// mid-token cursors, words after the cursor index, `--`
// inside the completion words, flag-alias cursors and
// tree env vars set during completion (env-set context).
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command, ValueHint};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
use std::process::{Command as Proc, Stdio};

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
                if vals.is_empty() { vec![] } else { vec![format!("[{}]", vals.join(","))] }
            }
        };
        out.push_str(&format!(
            "{pad}id=\"{}\" src={} idx={} vals=[{}] occ=[{}]\n",
            esc(id), src, idx, vals.join(","), occ.join(",")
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
    match std::env::var("S22_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// deepglob: 4-level nesting (root>alpha>beta>gamma>leaf)
// x a global declared at every level x global-global
// conflicts x leaf args conflicting/requiring globals from
// several levels x propagate_version x infer_long_args.
fn deepglob() -> Command {
    Command::new("demo").version("1.0").about("Deep global app")
        .propagate_version(true).infer_long_args(true)
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S22_CFG").default_value("cfg").global(true)
            .conflicts_with("force").help("Config"))
        .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)
            .global(true).help("Force"))
        .subcommand(Command::new("alpha").about("Alpha level")
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S22_TOKEN").global(true).help("Token"))
            .arg(Arg::new("aopt").long("aopt").value_name("A")
                .conflicts_with("verbose").help("Aopt"))
            .subcommand(Command::new("beta").about("Beta level")
                .arg(Arg::new("key").long("key").value_name("KEY")
                    .env("S22_KEY").global(true)
                    .conflicts_with("config").help("Key"))
                .arg(Arg::new("bopt").long("bopt").value_name("B")
                    .requires("token").help("Bopt"))
                .subcommand(Command::new("gamma").about("Gamma level")
                    .arg(Arg::new("level").long("level").value_name("L")
                        .value_parser(clap::value_parser!(u64).range(0..=9))
                        .env("S22_LEVEL").default_value("1")
                        .global(true).help("Level"))
                    .arg(Arg::new("gopt").long("gopt").value_name("G")
                        .conflicts_with("key").help("Gopt"))
                    .arg(Arg::new("gname").long("gname").value_name("GN")
                        .requires_all(["token", "verbose"]).help("Gname"))
                    .subcommand(Command::new("leaf").about("Leaf level")
                        .arg(Arg::new("target").value_name("TARGET")
                            .required(true).help("Target"))
                        .arg(Arg::new("lopt").long("lopt").value_name("LO")
                            .conflicts_with("force")
                            .requires("token").help("Lopt"))))
                .subcommand(Command::new("delta").about("Delta level")
                    .arg(Arg::new("dreq").long("dreq").value_name("D")
                        .required(true).help("Dreq")))))
        .subcommand(Command::new("omega").about("Omega level")
            .arg(Arg::new("oname").long("oname").value_name("ON")
                .required(true).help("Oname")))
}

// envchain: env x conflict/requires web across levels.
fn envchain() -> Command {
    Command::new("demo").version("1.0").about("Env chain app")
        .arg(Arg::new("force").long("force").action(ArgAction::SetTrue)
            .env("S22_EFORCE").global(true)
            .conflicts_with("name").help("Force"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env("S22_ENAME").global(true).help("Name"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env("S22_ETOKEN").global(true).help("Token"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S22_EMODE")
            .default_value("fast").help("Mode"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .requires_all(["token", "mode"]).help("Opt"))
        .arg(Arg::new("pair").long("pair").value_name("P")
            .conflicts_with_all(["force", "name"]).help("Pair"))
        .arg(Arg::new("need").long("need").value_name("N")
            .required_unless_present_any(["force", "token"])
            .help("Need"))
        .arg(Arg::new("excl").long("excl").action(ArgAction::SetTrue)
            .env("S22_EEXCL").exclusive(true).help("Excl"))
        .arg(Arg::new("over").long("over").action(ArgAction::SetTrue)
            .env("S22_EOVER").overrides_with("force").help("Over"))
        .arg(Arg::new("defv").long("defv").value_name("DV")
            .default_value_if("force", "true", "7").help("Defv"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("deep").long("deep").value_name("DEEP")
                .env("S22_EDEEP").conflicts_with("token").help("Deep"))
            .arg(Arg::new("lflag").long("lflag").action(ArgAction::SetTrue)
                .env("S22_ELFLAG").requires("token").help("Lflag"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("strict").about("Strict")
            .arg(Arg::new("req").long("req").value_name("REQ")
                .env("S22_EREQ").required(true).help("Req"))
            .arg(Arg::new("other").long("other").value_name("OTH")
                .required_unless_present_all(["force", "token"])
                .help("Other")))
}

// derive11: schema shapes past derive10.
fn derive11() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 11")
        .subcommand_required(true).arg_required_else_help(true)
        .subcommand(Command::new("pair11").about("Pair fields")
            .arg(Arg::new("pair").long("pair").value_name("PAIR")
                .num_args(2).action(ArgAction::Append).help("Pair"))
            .arg(Arg::new("ratio").long("ratio").value_name("R")
                .value_parser(clap::value_parser!(f64))
                .env("S22_RATIO").default_value("0.5").help("Ratio"))
            .arg(Arg::new("toggle").long("toggle").value_name("T")
                .value_parser(clap::builder::BoolishValueParser::new())
                .env("S22_TOGGLE").help("Toggle"))
            .arg(Arg::new("tags").long("tags").value_name("TAG")
                .value_delimiter(',').action(ArgAction::Append)
                .value_parser([
                    PossibleValue::new("red").alias("r").help("Red"),
                    PossibleValue::new("blue").help("Blue"),
                ])
                .ignore_case(true).help_heading("Extra").help("Tags"))
            .group(ArgGroup::new("Pair11")
                .args(["pair", "ratio", "toggle", "tags"]).multiple(true)))
        .subcommand(Command::new("choice11").about("Choice group")
            .arg(Arg::new("alpha").long("alpha").action(ArgAction::SetTrue)
                .env("S22_ALPHA").help("Alpha"))
            .arg(Arg::new("beta").long("beta").value_name("B").help("Beta"))
            .arg(Arg::new("gamma").long("gamma").value_name("G")
                .required_unless_present("choice").help("Gamma"))
            .arg(Arg::new("delta").long("delta").value_name("D")
                .requires("choice").help("Delta"))
            .group(ArgGroup::new("choice").args(["alpha", "beta"])
                .required(true).multiple(false))
            .group(ArgGroup::new("Choice11")
                .args(["alpha", "beta", "gamma", "delta"]).multiple(true)))
        .subcommand(Command::new("vec11").about("Vec fields")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .num_args(0..).action(ArgAction::Append)
                .value_terminator(";").help("Opt"))
            .arg(Arg::new("home").long("home").value_name("HOME")
                .env("S22_HOME11").default_value("/home/x")
                .global(true).help("Home"))
            .arg(Arg::new("items").value_name("ITEM").num_args(1..)
                .action(ArgAction::Append).required(true).help("Items"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep")))
            .group(ArgGroup::new("Vec11")
                .args(["opt", "home", "items"]).multiple(true)))
}

// loccol: locale+colour combined rendering.
fn loccol() -> Command {
    Command::new("demo").version("4.2").about("Locale colour app")
        .long_about("Locale colour app, long form with several words to wrap around")
        .author("Team <t@x>")
        .before_help("Before help text").after_help("After help text")
        .before_long_help("Before long help text")
        .after_long_help("After long help text")
        .help_template("{before-help}{about-with-newline}{usage-heading} {usage}\n\n{all-args}{after-help}")
        .color(style_color()).styles(styled())
        .next_help_heading("Network")
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S22_HOST").default_value("localhost")
            .display_order(2)
            .help("Host name to connect to for the remote service")
            .long_help("Host name to connect to for the remote service, long form with more words"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .default_value("8080").display_order(1).help("Port number"))
        .next_help_heading("Behaviour")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true)
            .display_order(3)
            .help("Verbose output with a long explanation that wraps around the terminal"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f").help("Fast mode"),
                PossibleValue::new("slow").help("Slow mode"),
                PossibleValue::new("secret").hide(true),
            ])
            .help("Mode"))
        .arg(Arg::new("input").value_name("INPUT")
            .help("Input file to process with a long explanation"))
        .arg(Arg::new("output").value_name("OUTPUT").display_order(1)
            .help("Output file"))
        .subcommand(Command::new("serve").about("Serve it").display_order(2)
            .help_template("{tab}{name} {version}\n{about-with-newline}{options}{positionals}")
            .arg(Arg::new("bind").long("bind").value_name("ADDR")
                .env("S22_BIND").default_value("0.0.0.0").help("Bind address"))
            .arg(Arg::new("root").value_name("ROOT").help("Root dir")))
        .subcommand(Command::new("build").about("Build it").display_order(1)
            .arg(Arg::new("release").long("release")
                .action(ArgAction::SetTrue).help("Release"))
            .arg(Arg::new("target").value_name("TARGET").help("Target")))
}

// dynctx: dynamic-completion context surface.
fn dynctx() -> Command {
    Command::new("demo").version("3.0").long_version("3.0-long")
        .about("Dynamic context app")
        .infer_subcommands(true).infer_long_args(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S22_DCFG").default_value("cfg").global(true)
            .value_hint(ValueHint::FilePath).help("Config"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f").help("Fast"),
                PossibleValue::new("slow").help("Slow"),
            ])
            .ignore_case(true).help("Mode"))
        .arg(Arg::new("hidden").long("hidden").value_name("H")
            .hide(true).help("Hidden"))
        .arg(Arg::new("input").value_name("INPUT")
            .value_hint(ValueHint::FilePath).help("Input"))
        .subcommand(Command::new("build").about("Build it")
            .visible_alias("b")
            .visible_long_flag_alias("compile").long_flag_alias("make")
            .visible_short_flag_alias('B').short_flag_alias('k')
            .arg(Arg::new("release").short('r').long("release")
                .action(ArgAction::SetTrue).visible_alias("rel").help("Release"))
            .arg(Arg::new("target").long("target").value_name("T")
                .required(true).visible_alias("tgt")
                .value_hint(ValueHint::DirPath).help("Target")))
        .subcommand(Command::new("test").about("Test it")
            .long_flag_alias("check").short_flag_alias('t')
            .arg(Arg::new("filter").long("filter").value_name("F")
                .alias("f").visible_alias("filt").help("Filter"))
            .arg(Arg::new("name").value_name("NAME").help("Name")))
        .subcommand(Command::new("secret").about("Secret it").hide(true)
            .arg(Arg::new("key").long("key").value_name("K").help("Key")))
        .subcommand(Command::new("host").about("External host")
            .allow_external_subcommands(true)
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S22_DTOKEN").global(true).help("Token"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("opt").long("opt").value_name("O").help("Opt"))))
}

// uniwidth: Unicode display width x narrow x styled.
fn uniwidth() -> Command {
    Command::new("demo").version("1.0")
        .about("Unicode 幅 app 🎉 with combining e\u{301} marks")
        .long_about("Unicode 幅 app, long form 日本語のテキストと絵文字 🎉🎉 and combining e\u{301} sequences that wrap")
        .author("Tëam <t@x>")
        .help_template("{about-with-newline}{usage-heading} {usage}\n\n{all-args}")
        .color(style_color()).styles(styled())
        .arg(Arg::new("name").long("name").value_name("名前")
            .env("S22_UNAME").default_value("既定")
            .help("名前を指定する長い説明テキストです")
            .long_help("名前を指定する長い説明テキストです、追加の言葉で折り返します"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("速い").alias("fast").help("速いモード"),
                PossibleValue::new("遅い").help("遅い 🎉 モード"),
                PossibleValue::new("café").help("Café mode"),
            ])
            .help("モード選択"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true)
            .help("Verbose 詳細な出力 with emoji 🎉 and CJK 幅幅幅"))
        .arg(Arg::new("input").value_name("入力")
            .help("入力ファイルの説明テキスト"))
        .subcommand(Command::new("serve").about("提供する 🎉")
            .arg(Arg::new("bind").long("bind").value_name("住所")
                .default_value("0.0.0.0").help("バインド住所の説明"))
            .arg(Arg::new("root").value_name("ROOT").help("ルート")))
}

// grpchain: groups x deep nesting x env.
fn grpchain() -> Command {
    Command::new("demo").version("1.0").about("Group chain app")
        .arg(Arg::new("aa").long("aa").action(ArgAction::SetTrue)
            .env("S22_GAA").help("Aa"))
        .arg(Arg::new("bb").long("bb").value_name("B").help("Bb"))
        .arg(Arg::new("out").long("out").value_name("OUT").help("Out"))
        .arg(Arg::new("solo").long("solo").action(ArgAction::SetTrue)
            .conflicts_with("choice").help("Solo"))
        .arg(Arg::new("need").long("need").value_name("N")
            .requires("choice").help("Need"))
        .arg(Arg::new("excl").long("excl").action(ArgAction::SetTrue)
            .exclusive(true).help("Excl"))
        .group(ArgGroup::new("choice").args(["aa", "bb"])
            .required(true).multiple(false).requires("out"))
        .subcommand(Command::new("mid").about("Mid level")
            .arg(Arg::new("cc").long("cc").action(ArgAction::SetTrue)
                .env("S22_GCC").help("Cc"))
            .arg(Arg::new("dd").long("dd").value_name("D").help("Dd"))
            .arg(Arg::new("tail").long("tail").value_name("T")
                .required_unless_present("inner").help("Tail"))
            .group(ArgGroup::new("inner").args(["cc", "dd"])
                .multiple(false))
            .subcommand(Command::new("leaf").about("Leaf level")
                .arg(Arg::new("ee").long("ee").action(ArgAction::SetTrue)
                    .env("S22_GEE").help("Ee"))
                .arg(Arg::new("ff").long("ff").value_name("F").help("Ff"))
                .arg(Arg::new("pos").value_name("POS").help("Pos"))
                .group(ArgGroup::new("deep").args(["ee", "ff"])
                    .required(true).multiple(true))))
}

const TREES: &[&str] = &[
    "deepglob", "envchain", "derive11", "loccol",
    "dynctx", "uniwidth", "grpchain",
];

fn tree(name: &str) -> Command {
    match name {
        "deepglob" => deepglob(),
        "envchain" => envchain(),
        "derive11" => derive11(),
        "loccol" => loccol(),
        "dynctx" => dynctx(),
        "uniwidth" => uniwidth(),
        _ => grpchain(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S22_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S22_TREE").unwrap_or_else(|_| "deepglob".into());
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

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)) ^ z;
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

fn s(v: &str) -> Vec<u8> { v.as_bytes().to_vec() }

fn pools(tree: &str) -> (Vec<Vec<&'static str>>, Vec<&'static str>) {
    match tree {
        "deepglob" => (
            vec![
                vec![], vec!["alpha"], vec!["alpha", "beta"],
                vec!["alpha", "beta", "gamma"],
                vec!["alpha", "beta", "gamma", "leaf"],
                vec!["alpha", "beta", "delta"], vec!["omega"],
                vec!["help"], vec!["help", "alpha"],
                vec!["help", "alpha", "beta", "gamma", "leaf"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--verb", "--config",
                "f.toml", "--config=f.toml", "--force", "--token",
                "tok", "--aopt", "av", "--key", "k1", "--bopt",
                "bv", "--level", "3", "9", "10", "x", "--level=3",
                "--gopt", "gv", "--gname", "gn", "tgt1", "--lopt",
                "lv", "--dreq", "dv", "--oname", "on", "alpha",
                "beta", "gamma", "leaf", "delta", "omega",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "envchain" => (
            vec![
                vec![], vec!["leaf"], vec!["strict"],
                vec!["help"], vec!["help", "leaf"],
                vec!["help", "strict"],
            ],
            vec![
                "--force", "--name", "bob", "--token", "tok",
                "--mode", "fast", "slow", "bogus", "--opt", "ov",
                "--pair", "pv", "--need", "nv", "--excl",
                "--over", "--defv", "dv", "--deep", "dp",
                "--lflag", "pos1", "--req", "rv", "--other",
                "oth", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-", "leaf", "strict",
            ],
        ),
        "derive11" => (
            vec![
                vec![], vec!["pair11"], vec!["choice11"],
                vec!["vec11"], vec!["vec11", "leaf"],
                vec!["help"], vec!["help", "pair11"],
                vec!["help", "choice11"], vec!["help", "vec11"],
            ],
            vec![
                "--pair", "k", "v", "k2", "v2", "--ratio", "1.5",
                "-2.5", "x", "inf", "NaN", "--ratio=0.25",
                "--toggle", "true", "yes", "on", "bogus",
                "--tags", "red", "RED,blue", "r", "bogus",
                "--alpha", "--beta", "bv", "--gamma", "gv",
                "--delta", "dv", "--opt", "o1", "o2", ";",
                "--home", "/h", "i1", "i2", "--deep",
                "--help", "-h", "--version", "--bogus", "-x",
                "", "-", "--", "leaf",
            ],
        ),
        "loccol" => (
            vec![
                vec![], vec!["serve"], vec!["build"],
                vec!["help"], vec!["help", "serve"],
                vec!["help", "build"], vec!["help", "help"],
            ],
            vec![
                "--host", "h.example", "--host=h", "--port",
                "80", "0", "65536", "x", "-v", "-vv",
                "--verbose", "--mode", "fast", "f", "slow",
                "secret", "bogus", "in.txt", "out.txt",
                "--bind", "127.0.0.1", "rootdir", "--release",
                "tgt", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-", "serve", "build",
            ],
        ),
        "dynctx" => (
            vec![
                vec![], vec!["build"], vec!["test"],
                vec!["secret"], vec!["host"], vec!["host", "leaf"],
                vec!["help"], vec!["help", "build"],
                vec!["help", "host"],
            ],
            vec![
                "build", "bui", "b", "--compile", "--make",
                "-B", "-k", "-vB", "test", "tes", "--check",
                "-t", "secret", "sec", "host", "leaf", "extcmd",
                "--release", "--rel", "-r", "--target", "tgt1",
                "--tgt", "tgt2", "--filter", "f1", "--f",
                "--filt", "name1", "--key", "k1", "--token",
                "tok", "--opt", "ov", "-v", "-vv", "--verbose",
                "--verb", "--config", "f.toml", "--conf",
                "--mode", "fast", "FAST", "f", "slow", "bogus",
                "--hidden", "hv", "in.txt", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--", "",
                "-", "help",
            ],
        ),
        "uniwidth" => (
            vec![
                vec![], vec!["serve"], vec!["help"],
                vec!["help", "serve"], vec!["help", "help"],
            ],
            vec![
                "--name", "名前", "café", "--name=値", "--mode",
                "速い", "遅い", "fast", "café", "bogus", "-v",
                "-vv", "--verbose", "入力.txt", "--bind",
                "127.0.0.1", "rootdir", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--", "",
                "-", "serve",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["mid"], vec!["mid", "leaf"],
                vec!["help"], vec!["help", "mid"],
                vec!["help", "mid", "leaf"],
            ],
            vec![
                "--aa", "--bb", "bv", "--out", "ov", "--solo",
                "--need", "nv", "--excl", "--cc", "--dd", "dv",
                "--tail", "tv", "--ee", "--ff", "fv", "pos1",
                "mid", "leaf", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "", "-",
            ],
        ),
    }
}

fn tree_vars(tree: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match tree {
        "deepglob" => &[
            ("S22_CFG", &["envcfg", "", "x y"]),
            ("S22_TOKEN", &["envtok", "", "x y"]),
            ("S22_KEY", &["envkey", "", "x y"]),
            ("S22_LEVEL", &["3", "9", "10", "x", ""]),
        ],
        "envchain" => &[
            ("S22_EFORCE", &["true", "false", "bogus", ""]),
            ("S22_ENAME", &["envname", "", "x y"]),
            ("S22_ETOKEN", &["envtok", "", "x y"]),
            ("S22_EMODE", &["fast", "slow", "bogus", ""]),
            ("S22_EEXCL", &["true", "false", "bogus", ""]),
            ("S22_EOVER", &["true", "false", "bogus", ""]),
            ("S22_EDEEP", &["envdeep", "", "x y"]),
            ("S22_ELFLAG", &["true", "false", "bogus", ""]),
            ("S22_EREQ", &["envreq", "", "x y"]),
        ],
        "derive11" => &[
            ("S22_RATIO", &["1.5", "-2.5", "x", "", "inf"]),
            ("S22_TOGGLE", &["true", "yes", "bogus", ""]),
            ("S22_ALPHA", &["true", "false", "bogus", ""]),
            ("S22_HOME11", &["/envhome", "", "x y"]),
        ],
        "loccol" => &[
            ("S22_HOST", &["envhost", "", "x y"]),
            ("S22_BIND", &["127.0.0.2", "", "x y"]),
        ],
        "dynctx" => &[
            ("S22_DCFG", &["envcfg", "", "x y"]),
            ("S22_DTOKEN", &["envtok", "", "x y"]),
        ],
        "uniwidth" => &[("S22_UNAME", &["環境名", "", "x y"])],
        _ => &[
            ("S22_GAA", &["true", "false", "bogus", ""]),
            ("S22_GCC", &["true", "false", "bogus", ""]),
            ("S22_GEE", &["true", "false", "bogus", ""]),
        ],
    }
}

fn styled_tree(tree: &str) -> bool {
    matches!(tree, "loccol" | "dynctx" | "uniwidth")
}

fn gen_case(rng: &mut Rng, tree: &'static str) -> Case {
    let (prefixes, pool) = pools(tree);
    let mut args: Vec<Vec<u8>> = rng.pick(&prefixes).iter().map(|t| s(t)).collect();
    let extra = rng.below(6);
    for _ in 0..extra {
        args.push(s(rng.pick(&pool)));
    }
    let mut env: Vec<(String, String)> = vec![];
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), rng.pick(&["40", "60", "80", "100", "120", "200"]).to_string())),
        2 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "10", "20", "39"]).to_string())),
        3 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
        _ => {}
    }
    if styled_tree(tree) {
        env.push(("S22_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            env.push((k.to_string(), rng.pick(vals).to_string()));
        }
    }
    Case { tree, argv0: "demo".to_string(), args, env }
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
        .env("S22_TREE", case.tree)
        .env("S22_MODE", "ref")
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
    let div_path = std::env::var("S22_DIV").unwrap_or_else(|_| "fuzz-r11-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["loccol", "dynctx"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree { continue; }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x522);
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
                let mut extra = vec![("S22_LOCALE".to_string(), loc.to_string())];
                if i % 4 < 2 {
                    extra.push(("S22_STYLE".into(), "always".into()));
                }
                let o = spawn(pr_bin, &case, &extra);
                let text = String::from_utf8_lossy(&o.stdout).into_owned()
                    + &String::from_utf8_lossy(&o.stderr);
                let bad_tag = ["{bin}", "{name}", "{usage}", "{all-args}", "{options}", "{positionals}", "{before-help}", "{after-help}", "{about-with-newline}", "{usage-heading}", "{tab}"]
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
    if rng.below(5) == 0 {
        words.push(s("--"));
    }
    let cur = rng.pick(&[
        "", "-", "--", "--v", "--ver", "--verb", "--verbose",
        "--c", "--conf", "--config", "--config=", "--config=/t",
        "--config=f", "-v", "-vv", "-B", "-k", "-t", "-r",
        "a", "al", "alpha", "beta", "gamma", "leaf", "delta",
        "omega", "help", "--bogus", "--force", "--token",
        "--tok", "--key", "--level", "--level=", "--level=3",
        "--aopt", "--bopt", "--gopt", "--gname", "--lopt",
        "--dreq", "--oname", "--name", "--mode", "--mode=",
        "--mode=f", "--mode=fast", "fast", "FAST", "f", "slo",
        "--opt", "--pair", "--need", "--excl", "--over",
        "--defv", "--deep", "--lflag", "--req", "--other",
        "pair11", "choice11", "vec11", "--ratio", "--toggle",
        "--tags", "--tags=r", "--alpha", "--beta", "--gamma",
        "--delta", "--home", "build", "bui", "b", "--compile",
        "--comp", "--make", "--mak", "test", "tes", "--check",
        "--che", "secret", "sec", "host", "hos", "extcmd",
        "--release", "--rel", "--target", "--tgt", "--filter",
        "--filt", "--hidden", "--host", "--port", "--bind",
        "--速", "速い", "遅", "caf", "café", "--aa", "--bb",
        "--out", "--solo", "--cc", "--dd", "--tail", "--ee",
        "--ff", "mid", "serve", "ser", "--in", "in.txt",
    ]);
    words.push(s(cur));
    let cur_idx = words.len() - 1;
    if rng.below(4) == 0 {
        let t = rng.pick(&pool);
        words.push(s(t));
        if rng.below(3) == 0 {
            let t = rng.pick(&pool);
            words.push(s(t));
        }
    }
    let registration = rng.below(8) == 0;
    let mut env = vec![("COMPLETE".to_string(), shell.to_string())];
    let args = if registration {
        vec![]
    } else {
        env.push(("_CLAP_COMPLETE_INDEX".into(), cur_idx.to_string()));
        env.push(("_CLAP_COMPLETE_COMP_TYPE".into(), rng.pick(&["9", "63", "33", "37"]).to_string()));
        env.push(("_CLAP_COMPLETE_SPACE".into(), rng.pick(&["true", "false"]).to_string()));
        env.push(("_CLAP_IFS".into(), "\n".into()));
        let mut a = vec![s("--")];
        a.extend(words);
        a
    };
    if styled_tree(tree) {
        env.push(("S22_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
    }
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            env.push((k.to_string(), rng.pick(vals).to_string()));
        }
    }
    Case { tree, argv0: "demo".to_string(), args, env }
}

fn main() {
    let mode = std::env::var("S22_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S22_MODE=run|dyn|locale clap-fuzz-r11 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261229);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

// Fuzz widening round 12 (Step 23 worker C): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S23_MODE): ref / run / dyn / locale, same
// contract as round 10. Dyn is widened: 1000/tree = 7000,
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
    match std::env::var("S23_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// reqifchain: value-conditional requirement web --
// required_if_eq / _any / _all x requires_if /
// requires_if_present / requires_ifs (value with '=') x
// env triggers x default non-trigger x group target x
// global triggers read from a subcommand.
fn reqifchain() -> Command {
    Command::new("demo").version("1.0").about("Required-if chain app")
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S23_RMODE")
            .default_value("fast").global(true).help("Mode"))
        .arg(Arg::new("kind").long("kind").value_name("KIND")
            .value_parser(["full", "lite"]).env("S23_RKIND")
            .global(true).help("Kind"))
        .arg(Arg::new("plan").long("plan").value_name("PLAN")
            .value_parser(["basic", "pro"]).env("S23_RPLAN")
            .global(true)
            .requires_if("pro", "token")
            .requires_if(clap::builder::ArgPredicate::IsPresent, "out")
            .help("Plan"))
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue)
            .env("S23_RFLAG").global(true).help("Flag"))
        .arg(Arg::new("out").long("out").value_name("OUT")
            .required_if_eq("mode", "fast").help("Out"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env("S23_RTOKEN")
            .required_if_eq_any([("mode", "slow"), ("kind", "full")])
            .help("Token"))
        .arg(Arg::new("key").long("key").value_name("KEY")
            .required_if_eq_all([("mode", "slow"), ("kind", "full")])
            .help("Key"))
        .arg(Arg::new("combo").long("combo").value_name("C")
            .requires_ifs([("x", "key"), ("y=1", "token")])
            .help("Combo"))
        .arg(Arg::new("need").long("need").value_name("N")
            .required_if_eq("flag", "true").help("Need"))
        .arg(Arg::new("aa").long("aa").action(ArgAction::SetTrue).help("Aa"))
        .arg(Arg::new("bb").long("bb").value_name("B").help("Bb"))
        .arg(Arg::new("pick").long("pick").value_name("P")
            .value_parser(["one", "two"])
            .requires_if("two", "choice").help("Pick"))
        .group(ArgGroup::new("choice").args(["aa", "bb"]).multiple(false))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("deep").long("deep").value_name("DEEP")
                .required_if_eq("mode", "slow").help("Deep"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// flatglob: derive flatten shape x globals -- a flattened
// Common struct (jobs/label/dry under a "Common" heading,
// implicit multiple group per command) repeated at root,
// subcommand and nested leaf, over global verbose/config/
// format/token, with flattened-vs-global conflicts.
fn flatglob() -> Command {
    Command::new("demo").version("2.0").about("Flatten global app")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S23_FCFG").default_value("cfg").global(true)
            .help("Config"))
        .arg(Arg::new("format").long("format").value_name("FMT")
            .value_parser(["text", "json"]).default_value("text")
            .global(true).help("Format"))
        .arg(Arg::new("jobs").long("jobs").value_name("N")
            .value_parser(clap::value_parser!(u64).range(1..=16))
            .env("S23_FJOBS").help_heading("Common").help("Jobs"))
        .arg(Arg::new("label").long("label").value_name("LABEL")
            .env("S23_FLABEL").help_heading("Common").help("Label"))
        .arg(Arg::new("dry").long("dry").action(ArgAction::SetTrue)
            .conflicts_with("format").help_heading("Common")
            .help("Dry run"))
        .group(ArgGroup::new("Root12")
            .args(["verbose", "config", "format", "jobs", "label", "dry"])
            .multiple(true))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("jobs").long("jobs").value_name("N")
                .value_parser(clap::value_parser!(u64).range(1..=16))
                .env("S23_FJOBS").help_heading("Common").help("Jobs"))
            .arg(Arg::new("label").long("label").value_name("LABEL")
                .env("S23_FLABEL").help_heading("Common").help("Label"))
            .arg(Arg::new("dry").long("dry").action(ArgAction::SetTrue)
                .conflicts_with("verbose").help_heading("Common")
                .help("Dry run"))
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S23_FTOKEN").global(true).help("Token"))
            .arg(Arg::new("target").value_name("TARGET")
                .required(true).help("Target"))
            .group(ArgGroup::new("Run12")
                .args(["jobs", "label", "dry", "token", "target"])
                .multiple(true)))
        .subcommand(Command::new("pack").about("Pack it")
            .arg(Arg::new("jobs").long("jobs").value_name("N")
                .value_parser(clap::value_parser!(u64).range(1..=16))
                .env("S23_FJOBS").help_heading("Common").help("Jobs"))
            .arg(Arg::new("label").long("label").value_name("LABEL")
                .env("S23_FLABEL").help_heading("Common").help("Label"))
            .arg(Arg::new("dry").long("dry").action(ArgAction::SetTrue)
                .help_heading("Common").help("Dry run"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("jobs").long("jobs").value_name("N")
                    .value_parser(clap::value_parser!(u64).range(1..=16))
                    .env("S23_FJOBS").help_heading("Common").help("Jobs"))
                .arg(Arg::new("label").long("label").value_name("LABEL")
                    .env("S23_FLABEL").help_heading("Common")
                    .help("Label"))
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue)
                    .conflicts_with("config").help("Deep"))
                .group(ArgGroup::new("Leaf12")
                    .args(["jobs", "label", "deep"]).multiple(true)))
            .group(ArgGroup::new("Pack12")
                .args(["jobs", "label", "dry"]).multiple(true)))
}

// delimeq: value_delimiter x num_args ranges x
// require_equals x default_missing_value(s) x env
// delimited x possible values ignore_case x terminator x
// use_value_delimiter toggle x dont_delimit_trailing_values.
fn delimeq() -> Command {
    Command::new("demo").version("1.0").about("Delimiter equals app")
        .dont_delimit_trailing_values(true)
        .arg(Arg::new("tags").long("tags").value_name("TAG")
            .require_equals(true).num_args(0..=2)
            .value_delimiter(',').action(ArgAction::Append)
            .value_parser(["red", "blue", "green"])
            .ignore_case(true)
            .default_missing_values(["red", "blue"])
            .env("S23_DTAGS").help("Tags"))
        .arg(Arg::new("nums").long("nums").value_name("N")
            .num_args(1..=3).value_delimiter(';')
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(u64).range(0..=99))
            .env("S23_DNUMS").help("Nums"))
        .arg(Arg::new("pair").long("pair").value_name("P")
            .num_args(2).value_delimiter(':')
            .action(ArgAction::Append).help("Pair"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..).value_delimiter(',')
            .value_terminator(";").action(ArgAction::Append)
            .default_missing_value("solo").help("Opt"))
        .arg(Arg::new("plain").long("plain").value_name("PL")
            .value_delimiter(';').use_value_delimiter(true)
            .action(ArgAction::Append).help("Plain"))
        .arg(Arg::new("off").long("off").value_name("OF")
            .value_delimiter(',').use_value_delimiter(false)
            .action(ArgAction::Append).help("Off"))
        .arg(Arg::new("rest").value_name("REST").num_args(0..)
            .action(ArgAction::Append).last(true).help("Rest"))
        .subcommand(Command::new("tail").about("Tail")
            .arg(Arg::new("items").value_name("ITEM")
                .num_args(1..).value_delimiter(',')
                .action(ArgAction::Append).help("Items"))
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Flag")))
}

// multidyn: multicall x dynamic-completion surface --
// argv[0] applet dispatch (git/ls/demo) x infer x flag
// aliases on applet subcommands x env globals x possible
// values x hidden arg. Dyn mode completes under each
// applet argv0 as well.
fn multidyn() -> Command {
    Command::new("demo").version("1.0").about("Multicall app")
        .multicall(true).propagate_version(true)
        .subcommand(Command::new("git").about("Git applet")
            .infer_subcommands(true).infer_long_args(true)
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).env("S23_MVERB")
                .global(true).help("Verbose"))
            .arg(Arg::new("config").long("config").value_name("FILE")
                .env("S23_MCFG").default_value("cfg").global(true)
                .value_hint(ValueHint::FilePath).help("Config"))
            .subcommand(Command::new("status").about("Status")
                .visible_alias("st")
                .visible_long_flag_alias("stat")
                .short_flag_alias('s')
                .arg(Arg::new("short").short('s').long("short")
                    .action(ArgAction::SetTrue)
                    .env("S23_MSHORT").help("Short"))
                .arg(Arg::new("paths").value_name("PATH")
                    .num_args(0..).action(ArgAction::Append)
                    .value_hint(ValueHint::AnyPath).help("Paths")))
            .subcommand(Command::new("commit").about("Commit")
                .long_flag_alias("ci")
                .arg(Arg::new("message").short('m').long("message")
                    .value_name("MSG").env("S23_MMSG")
                    .required(true).help("Message"))
                .arg(Arg::new("amend").long("amend")
                    .action(ArgAction::SetTrue).help("Amend"))))
        .subcommand(Command::new("ls").about("Ls applet")
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).env("S23_MALL")
                .help("All"))
            .arg(Arg::new("format").long("format").value_name("FMT")
                .value_parser([
                    PossibleValue::new("long").alias("l").help("Long"),
                    PossibleValue::new("short").help("Short"),
                ])
                .ignore_case(true).help("Format"))
            .arg(Arg::new("secret").long("secret").value_name("S")
                .hide(true).help("Secret"))
            .arg(Arg::new("paths").value_name("PATH")
                .num_args(0..).action(ArgAction::Append)
                .value_hint(ValueHint::DirPath).help("Paths")))
        .subcommand(Command::new("demo").about("Demo applet")
            .arg(Arg::new("name").long("name").value_name("NAME")
                .env("S23_MNAME").help("Name"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// stylenarrow: styles x wrap narrow -- term_width on the
// root, max_term_width / term_width on subcommands, all
// Styles slots, next_line_help, custom headings,
// hide_env_values / hide_default_value /
// hide_possible_values, display_order, long possible
// value help; COLUMNS draws incl. narrow.
fn stylenarrow() -> Command {
    Command::new("demo").version("4.2").about("Styled narrow app with several words")
        .long_about("Styled narrow app, long form with several words to wrap around the terminal width")
        .term_width(64)
        .color(style_color()).styles(styled())
        .next_help_heading("Network")
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S23_SHOST").hide_env_values(true)
            .default_value("localhost").hide_default_value(true)
            .display_order(2)
            .help("Host name to connect to for the remote service endpoint")
            .long_help("Host name to connect to for the remote service endpoint, long form with more words to wrap"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .default_value("8080").display_order(1)
            .help("Port number"))
        .next_help_heading("Behaviour")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true)
            .display_order(3)
            .help("Verbose output with a long explanation that wraps around"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f")
                    .help("Fast mode with a longer explanation"),
                PossibleValue::new("slow").help("Slow mode"),
                PossibleValue::new("secret").hide(true),
            ])
            .hide_possible_values(true)
            .help("Mode selection for the operation"))
        .arg(Arg::new("input").value_name("INPUT")
            .help("Input file to process with a long explanation"))
        .subcommand(Command::new("serve").about("Serve it")
            .max_term_width(44).display_order(2)
            .arg(Arg::new("bind").long("bind").value_name("ADDR")
                .env("S23_SBIND").default_value("0.0.0.0")
                .help("Bind address for the listening socket"))
            .arg(Arg::new("root").value_name("ROOT")
                .help("Root directory to serve files from")))
        .subcommand(Command::new("build").about("Build it")
            .term_width(38).display_order(1)
            .arg(Arg::new("release").long("release")
                .action(ArgAction::SetTrue)
                .help("Release build with optimizations enabled"))
            .arg(Arg::new("target").value_name("TARGET")
                .help("Target triple to build for")))
}

// envbytes: env_os-ish bytes -- invalid-UTF8 argv tokens
// and env values (injected by the generator) x typed
// parsers x possible values x delimiter x
// allow_hyphen_values x positional x required env leaf.
fn envbytes() -> Command {
    Command::new("demo").version("1.0").about("Env bytes app")
        .arg(Arg::new("name").short('n').long("name")
            .value_name("NAME").env("S23_BNAME").help("Name"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S23_BMODE")
            .default_value("fast").help("Mode"))
        .arg(Arg::new("count").long("count").value_name("N")
            .value_parser(clap::value_parser!(u64).range(0..=9))
            .env("S23_BCOUNT").default_value("1").help("Count"))
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue)
            .env("S23_BFLAG").help("Flag"))
        .arg(Arg::new("ratio").long("ratio").value_name("R")
            .value_parser(clap::value_parser!(f64))
            .env("S23_BRATIO").help("Ratio"))
        .arg(Arg::new("tags").long("tags").value_name("TAG")
            .value_delimiter(',').action(ArgAction::Append)
            .env("S23_BTAGS").help("Tags"))
        .arg(Arg::new("hyphen").long("hyphen").value_name("H")
            .allow_hyphen_values(true).help("Hyphen"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S23_BTOKEN").required(true).help("Token"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// flathelp12: derive flatten_help shape --
// Command::flatten_help(true) at root and on alpha (nested
// inner flattened only through alpha), global arg excluded
// from flat sections, hidden subcommand, display_order,
// long_help/about, env/default suffixes, implicit groups.
fn flathelp12() -> Command {
    Command::new("demo").version("1.0").about("Flatten help app")
        .long_about("Flatten help app, long form")
        .flatten_help(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("parent").long("parent").value_name("P")
            .env("S23_HPARENT").default_value("par").global(true)
            .help("Parent opt").long_help("Parent opt, long form"))
        .arg(Arg::new("format").long("format").value_name("FMT")
            .value_parser(["text", "json"]).help("Format"))
        .group(ArgGroup::new("Root12")
            .args(["parent", "format"]).multiple(true))
        .subcommand(Command::new("alpha").about("Alpha level")
            .long_about("Alpha level, long form")
            .flatten_help(true).display_order(2)
            .arg(Arg::new("child").long("child").value_name("C")
                .env("S23_HCHILD").help("Child opt")
                .long_help("Child opt, long form"))
            .arg(Arg::new("input").value_name("INPUT").help("Input"))
            .subcommand(Command::new("inner").about("Inner level")
                .arg(Arg::new("deep").long("deep").value_name("D")
                    .help("Deep opt"))
                .arg(Arg::new("pos").value_name("POS").help("Pos")))
            .group(ArgGroup::new("Alpha12")
                .args(["child", "input"]).multiple(true)))
        .subcommand(Command::new("beta").about("Beta level")
            .display_order(1)
            .arg(Arg::new("opt").long("opt").value_name("O")
                .env("S23_HOPT").default_value("bopt").help("Beta opt"))
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Beta flag"))
            .group(ArgGroup::new("Beta12")
                .args(["opt", "flag"]).multiple(true)))
        .subcommand(Command::new("secret").about("Secret level")
            .hide(true)
            .arg(Arg::new("key").long("key").value_name("K")
                .help("Key")))
}

const TREES: &[&str] = &[
    "reqifchain", "flatglob", "delimeq", "multidyn",
    "stylenarrow", "envbytes", "flathelp12",
];

fn tree(name: &str) -> Command {
    match name {
        "reqifchain" => reqifchain(),
        "flatglob" => flatglob(),
        "delimeq" => delimeq(),
        "multidyn" => multidyn(),
        "stylenarrow" => stylenarrow(),
        "envbytes" => envbytes(),
        _ => flathelp12(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S23_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S23_TREE").unwrap_or_else(|_| "reqifchain".into());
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
    env: Vec<(String, Vec<u8>)>,
}

fn s(v: &str) -> Vec<u8> { v.as_bytes().to_vec() }

fn pools(tree: &str) -> (Vec<Vec<&'static str>>, Vec<&'static str>) {
    match tree {
        "reqifchain" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"], vec!["help", "help"],
            ],
            vec![
                "--mode", "fast", "slow", "bogus", "--mode=slow",
                "--kind", "full", "lite", "--plan", "basic",
                "pro", "--flag", "--out", "ov", "--token", "tok",
                "--key", "k1", "--combo", "x", "y=1", "z",
                "--need", "nv", "--aa", "--bb", "bv", "--pick",
                "one", "two", "--deep", "dv", "pos1", "leaf",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "flatglob" => (
            vec![
                vec![], vec!["run"], vec!["pack"],
                vec!["pack", "leaf"], vec!["help"],
                vec!["help", "run"], vec!["help", "pack"],
                vec!["help", "pack", "leaf"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--config", "f.toml",
                "--config=f.toml", "--format", "text", "json",
                "bogus", "--jobs", "4", "0", "17", "x",
                "--label", "lab", "--dry", "--token", "tok",
                "--deep", "tgt1", "run", "pack", "leaf",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "delimeq" => (
            vec![
                vec![], vec!["tail"], vec!["help"],
                vec!["help", "tail"],
            ],
            vec![
                "--tags", "--tags=red", "--tags=red,blue",
                "--tags=RED,Green", "--tags=bogus", "--tags=",
                "--tags=red,blue,green", "red", "blue",
                "--nums", "1;2", "1;2;3;4", "x;y", "7", "100",
                "--pair", "a:b", "a", "b", "a:b:c",
                "--opt", "o1,o2", "o3", ";", "--opt=o1,o2",
                "--plain", "a,b", "a;b", "--off", "a,b", "a;b",
                "--", "r1,r2", "r3", "i1,i2", "i3", "--flag",
                "--help", "-h", "--version", "--bogus", "-x",
                "", "-", "tail",
            ],
        ),
        "multidyn" => (
            vec![
                vec![], vec!["status"], vec!["commit"],
                vec!["help"], vec!["help", "status"],
                vec!["sta"], vec!["--stat"], vec!["-s"],
            ],
            vec![
                "status", "sta", "st", "--stat", "-s",
                "commit", "com", "--ci", "--short", "-v",
                "-vv", "--verbose", "--verb", "--config",
                "f.toml", "--message", "msg", "-m", "msg2",
                "--amend", "--all", "-a", "--format", "long",
                "LONG", "l", "short", "bogus", "--secret",
                "sec", "--name", "bob", "path1", "path2",
                "pos1", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-", "help",
                "git", "ls",
            ],
        ),
        "stylenarrow" => (
            vec![
                vec![], vec!["serve"], vec!["build"],
                vec!["help"], vec!["help", "serve"],
                vec!["help", "build"], vec!["help", "help"],
            ],
            vec![
                "--host", "h.example", "--host=h", "--port",
                "80", "0", "65536", "x", "-v", "-vv",
                "--verbose", "--mode", "fast", "f", "slow",
                "secret", "bogus", "in.txt", "--bind",
                "127.0.0.1", "rootdir", "--release", "tgt",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-", "serve", "build",
            ],
        ),
        "envbytes" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--name", "bob", "-n", "alice", "-nbob",
                "--name=bob", "--mode", "fast", "slow",
                "bogus", "--count", "3", "9", "10", "x",
                "--flag", "--ratio", "1.5", "x", "inf",
                "--tags", "a,b", "c", "--hyphen", "-x",
                "--bogus", "in.txt", "--token", "tok",
                "pos1", "leaf", "--help", "-h", "--version",
                "-V", "-x", "--", "", "-",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["alpha"], vec!["alpha", "inner"],
                vec!["beta"], vec!["secret"], vec!["help"],
                vec!["help", "alpha"], vec!["help", "beta"],
                vec!["help", "alpha", "inner"],
            ],
            vec![
                "--parent", "pv", "--format", "text", "json",
                "bogus", "--child", "cv", "in.txt", "--deep",
                "dv", "pos1", "--opt", "ov", "--flag",
                "--key", "k1", "alpha", "beta", "inner",
                "secret", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-",
            ],
        ),
    }
}

fn tree_vars(tree: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match tree {
        "reqifchain" => &[
            ("S23_RMODE", &["fast", "slow", "bogus", ""]),
            ("S23_RKIND", &["full", "lite", "bogus", ""]),
            ("S23_RPLAN", &["basic", "pro", "bogus", ""]),
            ("S23_RFLAG", &["true", "false", "bogus", ""]),
            ("S23_RTOKEN", &["envtok", "", "x y"]),
        ],
        "flatglob" => &[
            ("S23_FCFG", &["envcfg", "", "x y"]),
            ("S23_FJOBS", &["4", "0", "17", "x", ""]),
            ("S23_FLABEL", &["envlab", "", "x y"]),
            ("S23_FTOKEN", &["envtok", "", "x y"]),
        ],
        "delimeq" => &[
            ("S23_DTAGS", &["red", "red,blue", "bogus", "", "RED"]),
            ("S23_DNUMS", &["1;2", "1;2;3;4", "", "x;y", "7"]),
        ],
        "multidyn" => &[
            ("S23_MVERB", &["1", "2", "0", "bogus", ""]),
            ("S23_MCFG", &["envcfg", "", "x y"]),
            ("S23_MSHORT", &["true", "false", "bogus", ""]),
            ("S23_MMSG", &["envmsg", "", "x y"]),
            ("S23_MALL", &["true", "false", "bogus", ""]),
            ("S23_MNAME", &["envname", "", "x y"]),
        ],
        "stylenarrow" => &[
            ("S23_SHOST", &["envhost", "", "x y"]),
            ("S23_SBIND", &["127.0.0.2", "", "x y"]),
        ],
        "envbytes" => &[
            ("S23_BNAME", &["envname", "", "x y"]),
            ("S23_BMODE", &["fast", "slow", "bogus", ""]),
            ("S23_BCOUNT", &["3", "9", "10", "x", ""]),
            ("S23_BFLAG", &["true", "false", "bogus", ""]),
            ("S23_BRATIO", &["1.5", "x", "", "inf"]),
            ("S23_BTAGS", &["a,b", "", "x,y"]),
            ("S23_BTOKEN", &["envtok", "", "x y"]),
        ],
        _ => &[
            ("S23_HPARENT", &["envpar", "", "x y"]),
            ("S23_HCHILD", &["envchild", "", "x y"]),
            ("S23_HOPT", &["envopt", "", "x y"]),
        ],
    }
}

fn styled_tree(tree: &str) -> bool {
    matches!(tree, "stylenarrow" | "flathelp12")
}

fn bad_bytes(rng: &mut Rng) -> Vec<u8> {
    rng.pick(&[
        vec![0xff, 0xfe, b'a'],
        vec![0xff],
        vec![b'a', 0xff, b'b'],
        vec![0xc3, 0x28],
        vec![0xe2, 0x82],
        vec![0xed, 0xa0, 0x80],
        vec![b'-', b'-', 0xff],
        vec![b'-', 0xff],
        vec![b'-', b'n', 0xff],
        b"--name=\xff".to_vec(),
        b"--mode=\xff".to_vec(),
        b"--count=\xff".to_vec(),
        b"--tags=a,\xff".to_vec(),
        vec![0xf0, 0x9f, 0x8e],
        s("café"),
        s("বাংলা"),
        vec![0x1b, b'[', b'3', b'1', b'm', b'r'],
        vec![1, 2, b'a'],
        vec![0x7f, b'a'],
    ]).clone()
}

fn gen_case(rng: &mut Rng, tree: &'static str) -> Case {
    let (prefixes, pool) = pools(tree);
    let mut args: Vec<Vec<u8>> = rng.pick(&prefixes).iter().map(|t| s(t)).collect();
    let extra = rng.below(6);
    for _ in 0..extra {
        if tree == "envbytes" && rng.below(3) == 0 {
            args.push(bad_bytes(rng));
        } else {
            args.push(s(rng.pick(&pool)));
        }
    }
    let argv0 = if tree == "multidyn" {
        rng.pick(&[
            "git", "ls", "demo", "bogus", "/usr/bin/git",
            "./ls", "help", "", "GIT", "git.exe",
            "/opt/bin/demo",
        ]).to_string()
    } else {
        "demo".to_string()
    };
    let mut env: Vec<(String, Vec<u8>)> = vec![];
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), s(rng.pick(&["40", "60", "80", "100", "120", "200"])))),
        2 => env.push(("COLUMNS".into(), s(rng.pick(&["0", "1", "2", "10", "20", "39"])))),
        3 => env.push(("COLUMNS".into(), s(rng.pick(&["abc", "-5", "999999", " 80", "80 "])))),
        _ => {}
    }
    if styled_tree(tree) {
        env.push(("S23_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
        match rng.below(5) {
            0 => env.push(("NO_COLOR".into(), s(rng.pick(&["1", "", "0"])))),
            1 => env.push(("CLICOLOR_FORCE".into(), s(rng.pick(&["1", "0", ""])))),
            2 => {
                env.push(("NO_COLOR".into(), s("1")));
                env.push(("CLICOLOR_FORCE".into(), s("1")));
            }
            3 => env.push(("TERM".into(), s(rng.pick(&["dumb", "xterm-256color", ""])))),
            _ => {}
        }
        if rng.below(4) == 0 {
            env.push(("CLICOLOR".into(), s(rng.pick(&["0", "1", ""]))));
        }
    }
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            if tree == "envbytes" && rng.below(3) == 0 {
                env.push((k.to_string(), bad_bytes(rng)));
            } else {
                env.push((k.to_string(), s(rng.pick(vals))));
            }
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
        .env("S23_TREE", case.tree)
        .env("S23_MODE", "ref")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in &case.env {
        cmd.env(k, OsString::from_vec(v.clone()));
    }
    for (k, v) in extra_env {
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
    let div_path = std::env::var("S23_DIV").unwrap_or_else(|_| "fuzz-r12-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["stylenarrow", "flathelp12"],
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
                let mut extra = vec![("S23_LOCALE".to_string(), loc.to_string())];
                if i % 4 < 2 {
                    extra.push(("S23_STYLE".into(), "always".into()));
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
        k == "COLUMNS" && String::from_utf8_lossy(v).parse::<i64>().map(|n| n < 40).unwrap_or(false)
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
    // multicall dynamic: words[0] is the applet name and
    // argv0 matches it on both sides (r10 multienv shape)
    let applet = if tree == "multidyn" {
        rng.pick(&["git", "ls", "demo", "bogus", "help"]).to_string()
    } else {
        "demo".to_string()
    };
    let mut words: Vec<Vec<u8>> = vec![s(&applet)];
    let n = rng.below(4);
    for _ in 0..n {
        if tree == "envbytes" && rng.below(4) == 0 {
            words.push(bad_bytes(rng));
        } else {
            words.push(s(rng.pick(&pool)));
        }
    }
    if rng.below(5) == 0 {
        words.push(s("--"));
    }
    let cur = rng.pick(&[
        "", "-", "--", "--v", "--ver", "--verb", "--verbose",
        "--c", "--conf", "--config", "--config=", "--config=/t",
        "--mode", "--mode=", "--mode=f", "--mode=fast", "fast",
        "slo", "--kind", "--plan", "--flag", "--out", "--token",
        "--tok", "--key", "--combo", "--need", "--aa", "--bb",
        "--pick", "--deep", "leaf", "help", "--bogus",
        "--format", "--format=j", "--jobs", "--label", "--dry",
        "run", "pack", "--tags", "--tags=", "--tags=r",
        "--tags=red,", "--nums", "--nums=1;", "--pair", "--opt",
        "--plain", "--off", "tail", "--items", "--host",
        "--port", "--bind", "--release", "serve", "build",
        "status", "sta", "st", "--stat", "--sta", "-s",
        "commit", "--ci", "--short", "--message", "-m",
        "--amend", "--all", "-a", "--secret", "--name",
        "--count", "--ratio", "--hyphen", "-n", "alpha",
        "beta", "inner", "secret", "--parent", "--child",
        "--in", "in.txt", "git", "ls", "demo",
    ]);
    if tree == "envbytes" && rng.below(5) == 0 {
        words.push(bad_bytes(rng));
    } else {
        words.push(s(cur));
    }
    let cur_idx = words.len() - 1;
    if rng.below(4) == 0 {
        words.push(s(rng.pick(&pool)));
        if rng.below(3) == 0 {
            words.push(s(rng.pick(&pool)));
        }
    }
    let registration = rng.below(8) == 0;
    let mut env: Vec<(String, Vec<u8>)> =
        vec![("COMPLETE".to_string(), s(shell))];
    let args = if registration {
        vec![]
    } else {
        env.push(("_CLAP_COMPLETE_INDEX".into(), s(&cur_idx.to_string())));
        env.push(("_CLAP_COMPLETE_COMP_TYPE".into(), s(rng.pick(&["9", "63", "33", "37"]))));
        env.push(("_CLAP_COMPLETE_SPACE".into(), s(rng.pick(&["true", "false"]))));
        env.push(("_CLAP_IFS".into(), s("\n")));
        let mut a = vec![s("--")];
        a.extend(words);
        a
    };
    if styled_tree(tree) {
        env.push(("S23_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
    }
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            if tree == "envbytes" && rng.below(3) == 0 {
                env.push((k.to_string(), bad_bytes(rng)));
            } else {
                env.push((k.to_string(), s(rng.pick(vals))));
            }
        }
    }
    Case { tree, argv0: applet, args, env }
}

fn main() {
    let mode = std::env::var("S23_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S23_MODE=run|dyn|locale clap-fuzz-r12 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261230);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

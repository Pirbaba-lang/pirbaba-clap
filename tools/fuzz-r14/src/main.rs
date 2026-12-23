// Fuzz widening round 14 (Step 25 worker C): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S25_MODE): ref / run / dyn / locale, same
// contract as round 13. Dyn is widened: 1200/tree = 8400,
// mid-token cursors, words after the cursor index, `--`
// inside the completion words and tree env vars set
// during completion (env-set context).
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::{PossibleValue, PossibleValuesParser, ValueParser};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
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

// Dump values byte-wise (OsString args keep invalid-UTF8
// bytes; to_string_lossy invented U+FFFD the Pirbaba
// dump never had -- harness artifact, round 13).
fn esc_bytes(b: &[u8]) -> String {
    let mut out = Vec::new();
    for &c in b {
        match c {
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'"' => out.extend_from_slice(b"\\\""),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\t' => out.extend_from_slice(b"\\t"),
            b'\r' => out.extend_from_slice(b"\\r"),
            c if c < 0x20 || c >= 0x7f => {
                out.extend_from_slice(format!("\\x{c:02x}").as_bytes())
            }
            c => out.push(c),
        }
    }
    String::from_utf8_lossy(&out).into_owned()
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
        let vals: Vec<String> = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.get_raw(id).map(|it| it.map(|v| esc_bytes(v.as_bytes())).collect::<Vec<_>>()))).ok().flatten().unwrap_or_default().iter().map(|v| format!("\"{}\"", v)).collect();
        let occ: Vec<String> = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            m.get_raw_occurrences(id).map(|it| {
                it.map(|o| {
                    let inner: Vec<String> =
                        o.map(|v| format!("\"{}\"", esc_bytes(v.as_bytes()))).collect();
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
    match std::env::var("S25_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// overdisp: Step 24 override_help + display_name (never
// fuzzed; new in Step 24) x styled/colour matrix x
// propagate_version x help template {name}/{bin} x
// global env/default. English byte-compared; locale
// sanity in locale mode.
fn overdisp() -> Command {
    Command::new("demo").version("1.0").about("Override display app")
        .display_name("My Demo").propagate_version(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S25_OHOST").default_value("localhost")
            .global(true).help("Host"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).default_value("fast")
            .help("Mode"))
        .subcommand(Command::new("alpha").about("Alpha level")
            .version("2.0").display_name("Alpha App")
            .override_help("ALPHA CUSTOM HELP\nsecond line")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .env("S25_OOPT").help("Alpha opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("beta").about("Beta level")
            .override_help("")
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Beta flag"))
            .arg(Arg::new("need").long("need").value_name("N")
                .required(true).help("Need")))
        .subcommand(Command::new("gamma").about("Gamma level")
            .long_about("Gamma long about text")
            .display_name("Gamma Disp")
            .help_template("{name} {bin} {version}\n{about}\n{usage-heading} {usage}\n{all-args}")
            .arg(Arg::new("x").long("x").value_name("X").help("Ex"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// negreqs: Step 24 subcommand_negates_reqs (never
// fuzzed) x required env arg + required multiple(false)
// group + global env/default + nested negates in `run`
// + a subcommand arg conflicting the global.
fn negreqs() -> Command {
    Command::new("demo").version("1.0").about("Negates reqs app")
        .subcommand_negates_reqs(true)
        .arg(Arg::new("req").long("req").value_name("REQ")
            .env("S25_NREQ").required(true).help("Required"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S25_NMODE")
            .help("Mode"))
        .arg(Arg::new("level").long("level").value_name("LEVEL")
            .value_parser(clap::value_parser!(u64).range(0..=9))
            .env("S25_NLEVEL").help("Level"))
        .arg(Arg::new("cfg").long("cfg").value_name("CFG")
            .env("S25_NCFG").default_value("cfg").global(true)
            .help("Config"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .group(ArgGroup::new("g1").args(["mode", "level"])
            .multiple(false).required(true))
        .subcommand(Command::new("run").about("Run it")
            .subcommand_negates_reqs(true)
            .arg(Arg::new("need").long("need").value_name("NEED")
                .env("S25_NNEED").required(true).help("Need"))
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).conflicts_with("cfg")
                .help("Run flag"))
            .subcommand(Command::new("inner").about("Inner level")
                .arg(Arg::new("deep").long("deep").value_name("D")
                    .required(true).help("Deep"))
                .arg(Arg::new("pos").value_name("POS").help("Pos"))))
        .subcommand(Command::new("plain").about("Plain level")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .help("Plain opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// mutsub14: Step 24 mut_subcommand/mut_subcommands
// (round 13 mutrebuild had mut_arg/args/group only;
// mut_subcommand did not exist yet) x infer_subcommands
// x display_order x global env count: singular mutation
// adding an arg + visible alias, bulk mutation hiding
// gamma and replacing delta with a fresh omega (order
// 999), nested mut_subcommand, then alpha mutated with
// disable_help_flag (moves to end, display order kept).
fn mutsub14() -> Command {
    let alpha = Command::new("alpha").about("Alpha level")
        .display_order(2).visible_alias("al")
        .arg(Arg::new("opt").long("opt").value_name("O")
            .env("S25_MOPT").help("Alpha opt"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("inner").about("Inner level")
            .arg(Arg::new("deep").long("deep").value_name("D")
                .help("Deep")));
    let alpha = alpha.mut_subcommand("inner", |c| {
        c.about("Inner mutated").visible_alias("in")
    });
    let cmd = Command::new("demo").version("1.0")
        .about("Mut subcommand app").infer_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).env("S25_MVERB")
            .global(true).help("Verbose"))
        .subcommand(alpha)
        .subcommand(Command::new("beta").about("Beta level")
            .display_order(1)
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Beta flag")))
        .subcommand(Command::new("gamma").about("Gamma level")
            .arg(Arg::new("key").long("key").value_name("K")
                .required(true).help("Key")))
        .subcommand(Command::new("delta").about("Delta level")
            .arg(Arg::new("x").long("x").value_name("X")
                .help("Ex")));
    let cmd = cmd.mut_subcommand("beta", |c| {
        c.about("Beta mutated").visible_alias("be")
            .arg(Arg::new("extra").long("extra").value_name("E")
                .help("Extra"))
    });
    let cmd = cmd.mut_subcommands(|c| match c.get_name() {
        "alpha" => c.visible_alias("AL"),
        "gamma" => c.hide(true),
        "delta" => Command::new("omega").about("Omega replaced")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .help("Omega opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")),
        _ => c,
    });
    cmd.mut_subcommand("alpha", |c| {
        c.about("Alpha mutated").disable_help_flag(true)
    })
}

// defer14: Step 24 defer (never fuzzed) on the root and
// on two subcommands x propagate_version x global
// env/default: placeholder abouts in parent help,
// deferred required positional / ranged env default /
// deferred global count / deferred nested subcommand.
fn defer14() -> Command {
    Command::new("demo").version("1.0").about("Defer app")
        .propagate_version(true)
        .arg(Arg::new("cfg").long("cfg").value_name("CFG")
            .env("S25_DCFG").default_value("cfg").global(true)
            .help("Config"))
        .subcommand(Command::new("cfg").about("Cfg placeholder")
            .defer(|c| c.about("Config deferred").version("9.9")
                .arg(Arg::new("file").value_name("FILE")
                    .required(true).help("Config file"))
                .arg(Arg::new("format").long("format")
                    .value_name("FMT")
                    .value_parser(["toml", "json"])
                    .env("S25_DFMT").default_value("toml")
                    .help("Format"))
                .subcommand(Command::new("check").about("Check it")
                    .arg(Arg::new("strict").long("strict")
                        .action(ArgAction::SetTrue)
                        .help("Strict")))))
        .subcommand(Command::new("run").about("Run placeholder")
            .defer(|c| c.about("Run deferred")
                .arg(Arg::new("target").value_name("TARGET")
                    .required(true).help("Target"))
                .arg(Arg::new("jobs").long("jobs").value_name("JOBS")
                    .value_parser(clap::value_parser!(u64).range(1..=64))
                    .env("S25_DJOBS").default_value("4")
                    .help("Jobs"))
                .arg(Arg::new("verbose").short('v').long("verbose")
                    .action(ArgAction::Count).global(true)
                    .help("Verbose"))))
        .subcommand(Command::new("plain").about("Plain level")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .help("Plain opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .defer(|c| c.about("Defer app expanded")
            .arg(Arg::new("rootflag").long("rootflag")
                .action(ArgAction::SetTrue).help("Root flag")))
}

// valnames: Step 24 value_names (repeat/overflow/
// delimiter range) + default_values_if(s) chains on an
// env/default mode + bulk aliases (arg aliases/
// visible_aliases/short_aliases/visible_short_aliases,
// subcommand aliases/visible_aliases) + Arg::group(s)
// materialisation + raw positional + number_of_values,
// x infer_long_args. None of these shapes were in
// rounds 4-13 (bulk forms and value_names are Step 24).
#[allow(deprecated)]
fn valnames() -> Command {
    Command::new("demo").version("1.0").about("Value names app")
        .infer_long_args(true)
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S25_VMODE")
            .default_value("fast").help("Mode"))
        .arg(Arg::new("pair").long("pair").num_args(2)
            .value_names(["K", "V"])
            .aliases(["pr", "pair2"]).visible_aliases(["duo"])
            .short_aliases(['p']).visible_short_aliases(['P'])
            .help("Pair"))
        .arg(Arg::new("trio").long("trio").num_args(3)
            .value_names(["A", "B"]).help("Trio"))
        .arg(Arg::new("single").long("single").num_args(1..=3)
            .value_names(["ONE"]).value_delimiter(',')
            .help("Single"))
        .arg(Arg::new("vals").long("vals").num_args(0..)
            .action(ArgAction::Append).value_name("VAL")
            .default_values_if("mode", "fast", ["a", "b"])
            .default_values_ifs([
                ("mode", "slow", vec!["c", "d"]),
            ])
            .help("Vals"))
        .arg(Arg::new("flag").long("flag")
            .action(ArgAction::SetTrue).env("S25_VFLAG")
            .help("Flag"))
        .arg(Arg::new("cfg").long("cfg").value_name("CFG")
            .default_value_if("flag", "true", "flagcfg")
            .default_value_ifs([("mode", "slow", Some("slowcfg"))])
            .help("Cfg"))
        .arg(Arg::new("aa").long("aa").value_name("AA")
            .group("grp").help("Aa"))
        .arg(Arg::new("bb").long("bb").value_name("BB")
            .groups(["grp", "grp2"]).help("Bb"))
        .arg(Arg::new("cc").long("cc").value_name("CC")
            .group("grp2").conflicts_with("grp").help("Cc"))
        .subcommand(Command::new("leaf").about("Leaf level")
            .aliases(["hiddenleaf"]).visible_aliases(["lf", "leaf2"])
            .arg(Arg::new("pair2").long("pair2").num_args(2)
                .value_names(["X"]).help("Pair2"))
            .arg(Arg::new("nums").long("nums").number_of_values(2)
                .value_names(["N1", "N2"])
                .value_parser(clap::value_parser!(i64))
                .help("Nums"))
            .arg(Arg::new("rest").value_name("REST").raw(true)
                .help("Rest")))
}

// extvp: Step 24 external_subcommand_value_parser
// (ranged i64 at root, possible-values in a nested
// host) x global conflicts/requires (round 10
// extglobconf had external+globals but no value
// parser): global-global conflict, subcommand arg
// conflicting a global, env globals.
fn extvp() -> Command {
    Command::new("demo").version("1.0").about("External parser app")
        .external_subcommand_value_parser(
            clap::value_parser!(i64).range(0..=100))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).env("S25_EVERB")
            .global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .env("S25_ECFG").global(true)
            .conflicts_with("verbose").help("Config"))
        .arg(Arg::new("format").long("format").value_name("FMT")
            .value_parser(["text", "json"]).env("S25_EFMT")
            .default_value("text").global(true).help("Format"))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).conflicts_with("config")
                .help("Run flag"))
            .arg(Arg::new("need").long("need").value_name("NEED")
                .env("S25_ENEED").required(true).help("Need"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("host").about("Host level")
            .external_subcommand_value_parser(
                PossibleValuesParser::new(["red", "blue"]))
            .arg(Arg::new("token").long("token").value_name("TOK")
                .env("S25_ETOK").global(true)
                .conflicts_with("format").help("Token"))
            .subcommand(Command::new("inner").about("Inner level")
                .arg(Arg::new("opt").long("opt").value_name("O")
                    .help("Inner opt"))))
}

// globshape: Step 24 command-level next_line_help +
// hide_possible_values (propagating; rounds 4-13 had
// only arg-level forms) + dont_collapse_args_in_usage
// + ValueParser constructors (bool/string/os_string/
// path_buf/possible_values) x styled/colour matrix x
// env/default/possible-value suffixes. English
// byte-compared; locale sanity in locale mode.
#[allow(deprecated)]
fn globshape() -> Command {
    Command::new("demo").version("1.0").about("Global shape app")
        .next_line_help(true).hide_possible_values(true)
        .dont_collapse_args_in_usage(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f").help("Fast mode"),
                PossibleValue::new("slow").help("Slow mode"),
                PossibleValue::new("secret").hide(true),
            ]).env("S25_GMODE").default_value("fast").help("Mode"))
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S25_GHOST").default_value("localhost")
            .help("Host"))
        .arg(Arg::new("flagv").long("flagv").value_name("BOOL")
            .value_parser(ValueParser::bool()).help("Bool value"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .value_parser(ValueParser::string()).help("Name"))
        .arg(Arg::new("path").long("path").value_name("PATH")
            .value_parser(ValueParser::path_buf()).help("Path"))
        .arg(Arg::new("osv").long("osv").value_name("OS")
            .value_parser(ValueParser::os_string()).help("Os value"))
        .arg(Arg::new("color").long("color").value_name("COLOR")
            .value_parser(PossibleValuesParser::new(["red", "blue"]))
            .help("Colour"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("leaf").about("Leaf level")
            .arg(Arg::new("format").long("format").value_name("FMT")
                .value_parser([
                    PossibleValue::new("text").help("Text fmt"),
                    PossibleValue::new("json").help("Json fmt"),
                ]).env("S25_GFMT").default_value("text")
                .help("Format"))
            .arg(Arg::new("opt").long("opt").value_name("O")
                .env("S25_GOPT").default_value("lopt")
                .help("Leaf opt"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("plain").about("Plain level")
            .next_line_help(false).hide_possible_values(false)
            .arg(Arg::new("mode2").long("mode2").value_name("M2")
                .value_parser(["aa", "bb"]).help("Mode2"))
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Plain flag")))
}

const TREES: &[&str] = &[
    "overdisp", "negreqs", "mutsub14", "defer14",
    "valnames", "extvp", "globshape",
];

fn tree(name: &str) -> Command {
    match name {
        "overdisp" => overdisp(),
        "negreqs" => negreqs(),
        "mutsub14" => mutsub14(),
        "defer14" => defer14(),
        "valnames" => valnames(),
        "extvp" => extvp(),
        _ => globshape(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S25_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S25_TREE").unwrap_or_else(|_| "overdisp".into());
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
        "overdisp" => (
            vec![
                vec![], vec!["alpha"], vec!["beta"], vec!["gamma"],
                vec!["help"], vec!["help", "alpha"],
                vec!["help", "beta"], vec!["help", "gamma"],
                vec!["help", "help"],
            ],
            vec![
                "--host", "h.example", "--mode", "fast", "slow",
                "bogus", "--opt", "ov", "pos1", "--flag",
                "--need", "nv", "--x", "xv", "alpha", "beta",
                "gamma", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-",
            ],
        ),
        "negreqs" => (
            vec![
                vec![], vec!["run"], vec!["run", "inner"],
                vec!["plain"], vec!["help"], vec!["help", "run"],
                vec!["help", "plain"],
            ],
            vec![
                "--req", "rv", "--mode", "fast", "slow", "bogus",
                "--level", "3", "9", "10", "--cfg", "cv",
                "pos1", "--need", "nv", "--flag", "--deep",
                "dv", "--opt", "ov", "run", "inner", "plain",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "mutsub14" => (
            vec![
                vec![], vec!["alpha"], vec!["alpha", "inner"],
                vec!["beta"], vec!["gamma"], vec!["omega"],
                vec!["delta"], vec!["help"], vec!["help", "alpha"],
                vec!["help", "beta"], vec!["help", "omega"],
                vec!["alp"], vec!["be"], vec!["AL"], vec!["gam"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--opt", "ov", "pos1",
                "--deep", "dv", "--flag", "--extra", "ev",
                "--key", "k1", "--x", "xv", "alpha", "alp",
                "al", "AL", "beta", "bet", "be", "gamma",
                "gam", "delta", "omega", "ome", "inner",
                "inn", "in", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "", "-",
            ],
        ),
        "defer14" => (
            vec![
                vec![], vec!["cfg"], vec!["cfg", "check"],
                vec!["run"], vec!["plain"], vec!["help"],
                vec!["help", "cfg"], vec!["help", "run"],
                vec!["help", "plain"],
            ],
            vec![
                "--cfg", "cv", "--rootflag", "file.toml",
                "--format", "toml", "json", "bogus", "--strict",
                "tgt1", "--jobs", "4", "64", "65", "0", "-v",
                "-vv", "--verbose", "--opt", "ov", "pos1",
                "cfg", "check", "run", "plain", "--help",
                "-h", "--version", "-V", "--bogus", "-x",
                "--", "", "-",
            ],
        ),
        "valnames" => (
            vec![
                vec![], vec!["leaf"], vec!["lf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--mode", "fast", "slow", "bogus", "--pair",
                "k1", "v1", "--pr", "--duo", "-p", "-P",
                "--trio", "a1", "b1", "c1", "--single", "s1",
                "s1,s2", "--vals", "x1", "x2", "--flag",
                "--cfg", "cv", "--aa", "av", "--bb", "bv",
                "--cc", "cv2", "--pair2", "x1", "y1",
                "--nums", "3", "-4", "bogus", "rest1",
                "--rest", "leaf", "lf", "leaf2", "hiddenleaf",
                "--pai", "--sin", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "", "-",
            ],
        ),
        "extvp" => (
            vec![
                vec![], vec!["run"], vec!["host"],
                vec!["host", "inner"], vec!["help"],
                vec!["help", "run"], vec!["help", "host"],
                vec!["git"], vec!["ext", "1", "2"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--config", "f.toml",
                "--format", "text", "json", "bogus", "--flag",
                "--need", "nv", "pos1", "--token", "tok",
                "--opt", "ov", "run", "host", "inner", "git",
                "0", "42", "100", "101", "-1", "red", "blue",
                "green", "--help", "-h", "--version", "-V",
                "--bogus", "-x", "--", "", "-",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["leaf"], vec!["plain"],
                vec!["help"], vec!["help", "leaf"],
                vec!["help", "plain"], vec!["help", "help"],
            ],
            vec![
                "--mode", "fast", "f", "slow", "secret", "bogus",
                "--host", "h.example", "--flagv", "true",
                "false", "yes", "--name", "bob", "--path",
                "/tmp/x", "--osv", "os1", "--color", "red",
                "blue", "green", "in.txt", "--format", "text",
                "json", "--opt", "ov", "pos1", "--mode2",
                "aa", "bb", "--flag", "leaf", "plain",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
    }
}

fn tree_vars(tree: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match tree {
        "overdisp" => &[
            ("S25_OHOST", &["envhost", "", "x y"]),
            ("S25_OOPT", &["envopt", "", "x y"]),
        ],
        "negreqs" => &[
            ("S25_NREQ", &["envreq", "", "x y"]),
            ("S25_NMODE", &["fast", "slow", "bogus", ""]),
            ("S25_NLEVEL", &["0", "3", "9", "10", "bogus", ""]),
            ("S25_NCFG", &["envcfg", "", "x y"]),
            ("S25_NNEED", &["envneed", "", "x y"]),
        ],
        "mutsub14" => &[
            ("S25_MVERB", &["1", "2", "0", "bogus", ""]),
            ("S25_MOPT", &["envopt", "", "x y"]),
        ],
        "defer14" => &[
            ("S25_DCFG", &["envcfg", "", "x y"]),
            ("S25_DFMT", &["toml", "json", "bogus", ""]),
            ("S25_DJOBS", &["1", "4", "64", "65", "bogus", ""]),
        ],
        "valnames" => &[
            ("S25_VMODE", &["fast", "slow", "bogus", ""]),
            ("S25_VFLAG", &["true", "false", "bogus", ""]),
        ],
        "extvp" => &[
            ("S25_EVERB", &["1", "2", "0", "bogus", ""]),
            ("S25_ECFG", &["envcfg", "", "x y"]),
            ("S25_EFMT", &["text", "json", "bogus", ""]),
            ("S25_ENEED", &["envneed", "", "x y"]),
            ("S25_ETOK", &["envtok", "", "x y"]),
        ],
        _ => &[
            ("S25_GMODE", &["fast", "f", "slow", "secret", "bogus", ""]),
            ("S25_GHOST", &["envhost", "", "x y"]),
            ("S25_GFMT", &["text", "json", "bogus", ""]),
            ("S25_GOPT", &["envopt", "", "x y"]),
        ],
    }
}

fn styled_tree(tree: &str) -> bool {
    matches!(tree, "overdisp" | "globshape")
}

fn gen_case(rng: &mut Rng, tree: &'static str) -> Case {
    let (prefixes, pool) = pools(tree);
    let mut args: Vec<Vec<u8>> = rng.pick(&prefixes).iter().map(|t| s(t)).collect();
    let extra = rng.below(6);
    for _ in 0..extra {
        args.push(s(rng.pick(&pool)));
    }
    let mut env: Vec<(String, Vec<u8>)> = vec![];
    match rng.below(6) {
        0 => {}
        1 => env.push(("COLUMNS".into(), s(rng.pick(&["40", "60", "80", "100", "120", "200"])))),
        2 => env.push(("COLUMNS".into(), s(rng.pick(&["0", "1", "2", "10", "20", "39"])))),
        3 => env.push(("COLUMNS".into(), s(rng.pick(&["abc", "-5", "999999", " 80", "80 "])))),
        _ => {}
    }
    if styled_tree(tree) {
        env.push(("S25_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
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
            env.push((k.to_string(), s(rng.pick(vals))));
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
        .env("S25_TREE", case.tree)
        .env("S25_MODE", "ref")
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
    let div_path = std::env::var("S25_DIV").unwrap_or_else(|_| "fuzz-r14-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["overdisp", "globshape"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree { continue; }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x525);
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
                let mut extra = vec![("S25_LOCALE".to_string(), loc.to_string())];
                if i % 4 < 2 {
                    extra.push(("S25_STYLE".into(), "always".into()));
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
    let mut words: Vec<Vec<u8>> = vec![s("demo")];
    let n = rng.below(4);
    for _ in 0..n {
        words.push(s(rng.pick(&pool)));
    }
    if rng.below(5) == 0 {
        words.push(s("--"));
    }
    let cur = rng.pick(&[
        "", "-", "--", "--host", "--mode", "--mode=", "--mode=f",
        "--opt", "--flag", "--need", "--x", "alpha", "beta",
        "gamma", "help", "--bogus", "--req", "--level",
        "--cfg", "--deep", "run", "inner", "plain",
        "--verbose", "-v", "omega", "ome", "delta", "be",
        "AL", "--extra", "--key", "cfg", "check",
        "--rootflag", "--format", "--format=t", "--strict",
        "--jobs", "--pair", "--duo", "--pr", "-p", "-P",
        "--trio", "--single", "--vals", "--aa", "--bb",
        "--cc", "leaf", "lf", "--pair2", "--nums",
        "--config", "--token", "host", "git", "red",
        "--flagv", "--name", "--path", "--osv", "--color",
        "--color=r", "--mode2", "pos1", "in.txt",
    ]);
    words.push(s(cur));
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
        env.push(("S25_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
    }
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            env.push((k.to_string(), s(rng.pick(vals))));
        }
    }
    Case { tree, argv0: "demo".to_string(), args, env }
}

fn main() {
    let mode = std::env::var("S25_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S25_MODE=run|dyn|locale clap-fuzz-r14 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20270101);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

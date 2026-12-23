// Fuzz widening round 13 (Step 24 worker B): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S24_MODE): ref / run / dyn / locale, same
// contract as round 10. Dyn is widened: 1100/tree = 7700,
// mid-token cursors, words after the cursor index, `--`
// inside the completion words, flag-alias cursors and
// tree env vars set during completion (env-set context).
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command, ValueHint};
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

// Step 24 r13: dump values byte-wise (OsString args keep
// invalid-UTF8 bytes; to_string_lossy invented U+FFFD
// the Pirbaba dump never had -- harness artifact)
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
    match std::env::var("S24_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// mutrebuild: mut_arg / mut_args / mut_group rebuilt
// trees -- registration order after mut_arg (remove+push),
// mut_args renames/default rewrite preserving order,
// mut_group required toggle + move-to-end, subcommand
// mut_arg/mut_args. Final tree is what parses/renders.
fn mutrebuild() -> Command {
    let cmd = Command::new("demo").version("1.0").about("Mut rebuild app")
        .arg(Arg::new("one").long("one").value_name("ONE").help("One"))
        .arg(Arg::new("two").long("two").value_name("TWO").help("Two"))
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue).help("Flag"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).default_value("fast").help("Mode"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .group(ArgGroup::new("g1").args(["one", "two"]).multiple(false).required(true))
        .group(ArgGroup::new("g2").args(["flag"]).required(true))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("x").long("x").value_name("X").help("Ex"))
            .arg(Arg::new("y").long("y").action(ArgAction::SetTrue).help("Why"))
            .arg(Arg::new("lp").value_name("LP").help("Leaf pos"))
            .mut_arg("x", |a| a.long("ex").help("Ex mutated"))
            .mut_args(|a| match a.get_id().as_str() {
                "y" => a.long("why").help("Why mutated"),
                _ => a,
            }));
    cmd.mut_arg("one", |a| a.long("uno").help("Uno mutated"))
        .mut_args(|a| match a.get_id().as_str() {
            "two" => a.long("dos").help("Dos mutated"),
            "mode" => a.default_value("slow"),
            _ => a,
        })
        .mut_group("g1", |g| g.required(false))
}

// osdefaults: the _os family combined -- env_os,
// default_value_os / default_values_os,
// default_missing_value_os / _values_os last-setter-wins
// in both orders, default_value_if_os / _ifs_os, an
// OsString-parser arg, env matrix + invalid-UTF8 argv/env
// bytes injected by the generator.
#[allow(deprecated)]
fn osdefaults() -> Command {
    Command::new("demo").version("1.0").about("Os defaults app")
        .arg(Arg::new("tok").long("tok").value_name("TOK")
            .env_os("S24_TOK").help("Tok"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env_os("S24_NAME").default_value_os("osname").help("Name"))
        .arg(Arg::new("path").long("path").value_name("PATH")
            .value_parser(clap::value_parser!(std::ffi::OsString))
            .env_os("S24_PATH").default_value_os("os/path").help("Path"))
        .arg(Arg::new("tags").long("tags").value_name("TAG")
            .action(ArgAction::Append)
            .default_values_os(["t1", "t2"]).help("Tags"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..=1).env_os("S24_OPT")
            .default_missing_value_os("missos").help("Opt"))
        .arg(Arg::new("opt2").long("opt2").value_name("O2")
            .num_args(0..=2)
            .default_missing_values_os(["m1", "m2"])
            .default_missing_value_os("solo").help("Opt2"))
        .arg(Arg::new("opt3").long("opt3").value_name("O3")
            .num_args(0..=2)
            .default_missing_value_os("solo3")
            .default_missing_values_os(["n1", "n2"]).help("Opt3"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env_os("S24_OMODE")
            .default_value("fast").help("Mode"))
        .arg(Arg::new("cfg").long("cfg").value_name("CFG")
            .default_value_if_os("mode", "fast", "oscfg")
            .default_value_ifs_os([("mode", "slow", "slocfg")])
            .help("Cfg"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("need").long("need").value_name("NEED")
                .env_os("S24_NEED").required(true).help("Need"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// styleget: get_styles round-trips -- attached styles
// read back and one slot rewritten (root), Styles::plain
// (plain sub), fresh-default get_styles mutated and
// discarded (fresh sub, defaults render), partial styled
// defaults (partial sub); colour matrix + env/default/
// possible-value suffixes. English byte-compared; locale
// sanity in locale mode.
fn styleget() -> Command {
    let mut cmd = Command::new("demo").version("3.1").about("Style get app")
        .color(style_color())
        .styles(Styles::styled()
            .header(Style::new().fg_color(Some(AnsiColor::Cyan.into()))))
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S24_SHOST").default_value("localhost").help("Host"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").alias("f").help("Fast mode"),
                PossibleValue::new("slow").help("Slow mode"),
                PossibleValue::new("secret").hide(true),
            ]).help("Mode"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true)
            .help("Verbose output"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"));
    // attached: read back, rewrite header/placeholder slots
    let st = cmd.get_styles().clone()
        .header(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD))
        .usage(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::UNDERLINE))
        .literal(Style::new().fg_color(Some(AnsiColor::Green.into())).effects(Effects::BOLD))
        .placeholder(Style::new().fg_color(Some(AnsiColor::Yellow.into())).effects(Effects::ITALIC))
        .error(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::BOLD))
        .valid(Style::new().fg_color(Some(AnsiColor::Blue.into())))
        .invalid(Style::new().fg_color(Some(AnsiColor::Red.into())).effects(Effects::DIMMED))
        .context(Style::new().fg_color(Some(AnsiColor::White.into())))
        .context_value(Style::new().fg_color(Some(AnsiColor::Cyan.into())));
    cmd = cmd.styles(st);
    let plain = Command::new("plain").about("Plain styles")
        .color(style_color()).styles(Styles::plain())
        .arg(Arg::new("opt").long("opt").value_name("O")
            .env("S24_POPT").default_value("popt").help("Plain opt"))
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue).help("Plain flag"));
    let mut fresh = Command::new("fresh").about("Fresh default styles")
        .color(style_color())
        .arg(Arg::new("opt").long("opt").value_name("O")
            .value_parser(["aa", "bb"]).help("Fresh opt"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"));
    // unset: get_styles is the default; mutating the clone
    // and discarding it must not restyle the command
    let _discarded = fresh.get_styles().clone()
        .header(Style::new().fg_color(Some(AnsiColor::Red.into())));
    fresh = fresh;
    let partial = Command::new("partial").about("Partial styles")
        .color(style_color())
        .styles(Styles::styled()
            .header(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD)))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .env("S24_XOPT").default_value("xopt").help("Partial opt"))
        .arg(Arg::new("need").long("need").value_name("N")
            .required(true).help("Need"));
    cmd.subcommand(plain).subcommand(fresh).subcommand(partial)
}

// flatmulti: flatten_help x multicall (PARITY.md Step 23:
// not measured) -- flatten_help on the multicall root and
// on two applets, globals/env/flag aliases/hidden sub
// inside applets, argv[0] basename dispatch.
fn flatmulti() -> Command {
    Command::new("demo").version("1.0").about("Flatten multicall app")
        .multicall(true).propagate_version(true).flatten_help(true)
        .subcommand(Command::new("git").about("Git applet")
            .flatten_help(true)
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).env("S24_GVERB")
                .global(true).help("Verbose"))
            .arg(Arg::new("config").long("config").value_name("FILE")
                .env("S24_GCFG").default_value("cfg").global(true)
                .help("Config"))
            .subcommand(Command::new("status").about("Status")
                .visible_alias("st").visible_long_flag_alias("stat")
                .short_flag_alias('s')
                .arg(Arg::new("short").short('s').long("short")
                    .action(ArgAction::SetTrue).env("S24_GSHORT")
                    .help("Short"))
                .arg(Arg::new("paths").value_name("PATH")
                    .num_args(0..).action(ArgAction::Append)
                    .help("Paths")))
            .subcommand(Command::new("commit").about("Commit")
                .long_flag_alias("ci")
                .arg(Arg::new("message").short('m').long("message")
                    .value_name("MSG").env("S24_GMSG")
                    .required(true).help("Message"))
                .arg(Arg::new("amend").long("amend")
                    .action(ArgAction::SetTrue).help("Amend")))
            .subcommand(Command::new("secret").about("Secret")
                .hide(true)
                .arg(Arg::new("key").long("key").value_name("K")
                    .help("Key"))))
        .subcommand(Command::new("ls").about("Ls applet")
            .flatten_help(true)
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).env("S24_LALL").help("All"))
            .arg(Arg::new("format").long("format").value_name("FMT")
                .value_parser([
                    PossibleValue::new("long").alias("l").help("Long"),
                    PossibleValue::new("short").help("Short"),
                ]).ignore_case(true).help("Format"))
            .arg(Arg::new("paths").value_name("PATH")
                .num_args(0..).action(ArgAction::Append).help("Paths"))
            .subcommand(Command::new("deep").about("Deep")
                .arg(Arg::new("opt").long("opt").value_name("O")
                    .help("Opt"))
                .arg(Arg::new("pos").value_name("POS").help("Pos"))))
        .subcommand(Command::new("demo").about("Demo applet")
            .arg(Arg::new("name").long("name").value_name("NAME")
                .env("S24_DNAME").help("Name"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

// flatinfer: flatten_help x infer_subcommands /
// infer_long_args x visible+hidden aliases and flag
// aliases x hidden subcommand x global conflicts x help
// template {all-args} + {subcommands} x styles/colour.
fn flatinfer() -> Command {
    Command::new("demo").version("1.0").about("Flatten infer app")
        .flatten_help(true).infer_subcommands(true).infer_long_args(true)
        .color(style_color()).styles(styled())
        .help_template("{about}\n\n{usage-heading} {usage}\n\n{all-args}\n{subcommands}")
        .arg(Arg::new("parent").long("parent").value_name("P")
            .env("S24_IPARENT").default_value("par").global(true)
            .help("Parent opt"))
        .arg(Arg::new("format").long("format").value_name("FMT")
            .value_parser(["text", "json"]).help("Format"))
        .subcommand(Command::new("alpha").about("Alpha level")
            .flatten_help(true).visible_alias("al")
            .visible_long_flag_alias("alp").display_order(2)
            .arg(Arg::new("child").long("child").value_name("C")
                .env("S24_ICHILD").help("Child opt"))
            .arg(Arg::new("input").value_name("INPUT").help("Input"))
            .subcommand(Command::new("inner").about("Inner level")
                .visible_alias("in")
                .arg(Arg::new("deep").long("deep").value_name("D")
                    .help("Deep opt"))
                .arg(Arg::new("pos").value_name("POS").help("Pos"))))
        .subcommand(Command::new("beta").about("Beta level")
            .display_order(1)
            .arg(Arg::new("opt").long("opt").value_name("O")
                .env("S24_IOPT").default_value("bopt").help("Beta opt"))
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).conflicts_with("parent")
                .help("Beta flag")))
        .subcommand(Command::new("secret").about("Secret level")
            .hide(true)
            .arg(Arg::new("key").long("key").value_name("K").help("Key")))
}

// derive13: Step 23 singular derive-schema keys rebuilt
// as builder trees -- required_if_eq with '=' inside the
// value ("mode=fa=st", first-= split), requires_if with
// '=' inside the value ("x=1=token", last-= split),
// env_os / default_os / defaults_os /
// default_missing_value_os keys, command flatten_help
// key, implicit PascalCase groups (multiple=true, direct
// args) per command exactly as clap_derive emits.
#[allow(deprecated)]
fn derive13() -> Command {
    Command::new("demo").version("1.0").about("Derive singular app")
        .flatten_help(true)
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fa=st", "slow"]).env_os("S24_DMODE")
            .global(true).help("Mode"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .default_value_os("dname").help("Name"))
        .arg(Arg::new("tags").long("tags").value_name("TAG")
            .action(ArgAction::Append)
            .default_values_os(["d1", "d2"]).help("Tags"))
        .arg(Arg::new("need").long("need").value_name("N")
            .required_if_eq("mode", "fa=st").help("Need"))
        .arg(Arg::new("pick").long("pick").value_name("P")
            .value_parser(["x=1", "y"])
            .requires_if("x=1", "token").help("Pick"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env_os("S24_DTOKEN").help("Token"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..=1)
            .default_missing_value_os("dmiss").help("Opt"))
        .group(ArgGroup::new("Root13")
            .args(["mode", "name", "tags", "need", "pick", "token", "opt"])
            .multiple(true))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("deep").long("deep").value_name("DEEP")
                .required_if_eq("mode", "slow").help("Deep"))
            .arg(Arg::new("opt2").long("opt2").value_name("O2")
                .num_args(0..=2)
                .default_missing_values_os(["r1", "r2"]).help("Opt2"))
            .arg(Arg::new("target").value_name("TARGET")
                .required(true).help("Target"))
            .group(ArgGroup::new("Run13")
                .args(["deep", "opt2", "target"]).multiple(true)))
}

// countcap: ArgAction::Count caps -- stored u8 saturation
// at 255 from CLI clusters, env/default/default_missing
// count validation (0..=255, >255 errors), default_values
// first-value read, count x conflicts/group, leaf count
// with default 255. Dump vals show the stored count.
fn countcap() -> Command {
    Command::new("demo").version("1.0").about("Count cap app")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).env("S24_CVERB")
            .default_value("200").help("Verbose"))
        .arg(Arg::new("quiet").short('q').long("quiet")
            .action(ArgAction::Count).num_args(0..=1)
            .require_equals(true)
            .default_missing_value("250").help("Quiet"))
        .arg(Arg::new("level").long("level")
            .action(ArgAction::Count).env("S24_CLEVEL").help("Level"))
        .arg(Arg::new("capped").long("capped")
            .action(ArgAction::Count)
            .default_values(["5", "7"]).help("Capped"))
        .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue)
            .conflicts_with("verbose").help("Flag"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("deep").short('d').long("deep")
                .action(ArgAction::Count).env("S24_CDEEP")
                .default_value("255").help("Deep"))
            .arg(Arg::new("opt").long("opt").value_name("O").help("Opt")))
}

const TREES: &[&str] = &[
    "mutrebuild", "osdefaults", "styleget", "flatmulti",
    "flatinfer", "derive13", "countcap",
];

fn tree(name: &str) -> Command {
    match name {
        "mutrebuild" => mutrebuild(),
        "osdefaults" => osdefaults(),
        "styleget" => styleget(),
        "flatmulti" => flatmulti(),
        "flatinfer" => flatinfer(),
        "derive13" => derive13(),
        _ => countcap(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S24_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S24_TREE").unwrap_or_else(|_| "mutrebuild".into());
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
        "mutrebuild" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"], vec!["help", "help"],
            ],
            vec![
                "--uno", "u1", "--one", "o1", "--dos", "d1",
                "--two", "t1", "--flag", "--mode", "fast",
                "slow", "bogus", "--mode=slow", "pos1",
                "--ex", "e1", "--x", "x1", "--why", "--y",
                "lp1", "leaf", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "", "-",
            ],
        ),
        "osdefaults" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--tok", "tok1", "--name", "bob", "--path",
                "/tmp/x", "--tags", "ta", "tb", "--opt",
                "ov", "--opt2", "o2v", "--opt3", "o3v",
                "--mode", "fast", "slow", "bogus", "--cfg",
                "cfg1", "--need", "nv", "pos1", "leaf",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "styleget" => (
            vec![
                vec![], vec!["plain"], vec!["fresh"],
                vec!["partial"], vec!["help"],
                vec!["help", "plain"], vec!["help", "fresh"],
                vec!["help", "partial"], vec!["help", "help"],
            ],
            vec![
                "--host", "h.example", "--mode", "fast", "f",
                "slow", "secret", "bogus", "-v", "-vv",
                "--verbose", "in.txt", "--opt", "aa", "bb",
                "ov", "--flag", "--need", "nv", "pos1",
                "plain", "fresh", "partial", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--",
                "", "-",
            ],
        ),
        "flatmulti" => (
            vec![
                vec![], vec!["status"], vec!["commit"],
                vec!["deep"], vec!["help"],
                vec!["help", "status"], vec!["sta"],
                vec!["--stat"], vec!["-s"],
            ],
            vec![
                "status", "sta", "st", "--stat", "-s",
                "commit", "com", "--ci", "--short", "-v",
                "-vv", "--verbose", "--config", "f.toml",
                "--message", "msg", "-m", "msg2", "--amend",
                "--all", "-a", "--format", "long", "LONG",
                "l", "short", "bogus", "--name", "bob",
                "--opt", "ov", "--key", "k1", "secret",
                "deep", "path1", "pos1", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--",
                "", "-", "help", "git", "ls",
            ],
        ),
        "flatinfer" => (
            vec![
                vec![], vec!["alpha"], vec!["alpha", "inner"],
                vec!["beta"], vec!["secret"], vec!["help"],
                vec!["help", "alpha"], vec!["help", "beta"],
                vec!["alp"], vec!["al"], vec!["--alp"],
            ],
            vec![
                "--parent", "pv", "--par", "--format", "text",
                "json", "bogus", "--child", "cv", "--chi",
                "in.txt", "--deep", "dv", "pos1", "--opt",
                "ov", "--flag", "--key", "k1", "alpha",
                "alp", "al", "--alp", "beta", "bet",
                "inner", "inn", "in", "secret", "sec",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-",
            ],
        ),
        "derive13" => (
            vec![
                vec![], vec!["run"], vec!["help"],
                vec!["help", "run"],
            ],
            vec![
                "--mode", "fa=st", "slow", "bogus",
                "--mode=fa=st", "--name", "bob", "--tags",
                "ta", "tb", "--need", "nv", "--pick", "x=1",
                "y", "--pick=x=1", "--token", "tok",
                "--opt", "ov", "--deep", "dv", "--opt2",
                "o2v", "tgt1", "run", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--",
                "", "-",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "-v", "-vv", "-vvvvvvvvvv",
                "-vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv",
                "--verbose", "-q", "--quiet", "--quiet=3",
                "--quiet=250", "--quiet=256", "--quiet=bogus",
                "-qq", "--level", "--level=2", "--capped",
                "--flag", "pos1", "-d", "-dd", "--deep",
                "--opt", "ov", "leaf", "--help", "-h",
                "--version", "-V", "--bogus", "-x", "--",
                "", "-",
            ],
        ),
    }
}

fn tree_vars(tree: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match tree {
        "mutrebuild" => &[],
        "osdefaults" => &[
            ("S24_TOK", &["envtok", "", "x y"]),
            ("S24_NAME", &["envname", "", "x y"]),
            ("S24_PATH", &["env/path", "", "x y"]),
            ("S24_OPT", &["envopt", "", "x y"]),
            ("S24_OMODE", &["fast", "slow", "bogus", ""]),
            ("S24_NEED", &["envneed", "", "x y"]),
        ],
        "styleget" => &[
            ("S24_SHOST", &["envhost", "", "x y"]),
            ("S24_POPT", &["envpopt", "", "x y"]),
            ("S24_XOPT", &["envxopt", "", "x y"]),
        ],
        "flatmulti" => &[
            ("S24_GVERB", &["1", "2", "0", "bogus", ""]),
            ("S24_GCFG", &["envcfg", "", "x y"]),
            ("S24_GSHORT", &["true", "false", "bogus", ""]),
            ("S24_GMSG", &["envmsg", "", "x y"]),
            ("S24_LALL", &["true", "false", "bogus", ""]),
            ("S24_DNAME", &["envname", "", "x y"]),
        ],
        "flatinfer" => &[
            ("S24_IPARENT", &["envpar", "", "x y"]),
            ("S24_ICHILD", &["envchild", "", "x y"]),
            ("S24_IOPT", &["envopt", "", "x y"]),
        ],
        "derive13" => &[
            ("S24_DMODE", &["fa=st", "slow", "bogus", ""]),
            ("S24_DTOKEN", &["envtok", "", "x y"]),
        ],
        _ => &[
            ("S24_CVERB", &["0", "1", "200", "255", "256", "999", "-1", "bogus", ""]),
            ("S24_CLEVEL", &["0", "3", "255", "256", "bogus", ""]),
            ("S24_CDEEP", &["0", "1", "255", "256", "bogus", ""]),
        ],
    }
}

fn styled_tree(tree: &str) -> bool {
    matches!(tree, "styleget" | "flatinfer")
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
        b"--tok=\xff".to_vec(),
        b"--mode=\xff".to_vec(),
        b"--path=\xff".to_vec(),
        b"--tags=\xff".to_vec(),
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
        if tree == "osdefaults" && rng.below(3) == 0 {
            args.push(bad_bytes(rng));
        } else {
            args.push(s(rng.pick(&pool)));
        }
    }
    let argv0 = if tree == "flatmulti" {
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
        env.push(("S24_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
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
            if tree == "osdefaults" && rng.below(3) == 0 {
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
        .env("S24_TREE", case.tree)
        .env("S24_MODE", "ref")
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
    let div_path = std::env::var("S24_DIV").unwrap_or_else(|_| "fuzz-r13-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["styleget", "flatinfer"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree { continue; }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x524);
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
                let mut extra = vec![("S24_LOCALE".to_string(), loc.to_string())];
                if i % 4 < 2 {
                    extra.push(("S24_STYLE".into(), "always".into()));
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
    let applet = if tree == "flatmulti" {
        rng.pick(&["git", "ls", "demo", "bogus", "help"]).to_string()
    } else {
        "demo".to_string()
    };
    let mut words: Vec<Vec<u8>> = vec![s(&applet)];
    let n = rng.below(4);
    for _ in 0..n {
        if tree == "osdefaults" && rng.below(4) == 0 {
            words.push(bad_bytes(rng));
        } else {
            words.push(s(rng.pick(&pool)));
        }
    }
    if rng.below(5) == 0 {
        words.push(s("--"));
    }
    let cur = rng.pick(&[
        "", "-", "--", "--u", "--uno", "--dos", "--flag",
        "--mode", "--mode=", "--mode=f", "--mode=fast",
        "--ex", "--why", "leaf", "help", "--bogus",
        "--tok", "--name", "--path", "--tags", "--opt",
        "--opt2", "--opt3", "--cfg", "--need", "--host",
        "--verbose", "-v", "plain", "fresh", "partial",
        "status", "sta", "st", "--stat", "--sta", "-s",
        "commit", "--ci", "--short", "--message", "-m",
        "--amend", "--all", "-a", "--format", "--format=l",
        "--config", "--config=", "deep", "git", "ls",
        "demo", "alpha", "alp", "al", "--alp", "beta",
        "bet", "inner", "inn", "secret", "--parent",
        "--par", "--child", "--chi", "--key", "--pick",
        "--pick=x", "--token", "--deep", "run", "tgt1",
        "--quiet", "--quiet=", "--level", "--capped",
        "-q", "-d", "pos1", "in.txt",
    ]);
    if tree == "osdefaults" && rng.below(5) == 0 {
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
        env.push(("S24_STYLE".into(), s(rng.pick(&["always", "auto", "never"]))));
    }
    for (k, vals) in tree_vars(tree) {
        if rng.below(3) == 0 {
            if tree == "osdefaults" && rng.below(3) == 0 {
                env.push((k.to_string(), bad_bytes(rng)));
            } else {
                env.push((k.to_string(), s(rng.pick(vals))));
            }
        }
    }
    Case { tree, argv0: applet, args, env }
}

fn main() {
    let mode = std::env::var("S24_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S24_MODE=run|dyn|locale clap-fuzz-r13 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261230);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

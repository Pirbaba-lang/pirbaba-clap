// Fuzz widening round 5 (Step 16 worker B): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S16_MODE):
//   ref     parse/dynamic entry for the tree in S16_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: locsty sanity on the Pirbaba side only
//           (bn/banglish locale is a Pirbaba extension with
//           no upstream counterpart; English byte-compared
//           in `run` via the locsty tree)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S16_DIV (default
// fuzz-r5-div.txt in cwd), capped per tree.
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::CommandExt;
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

// envconf: env + default + conflict/requires mixes,
// hide_env(_values), exclusive, default_missing + env,
// env delimiter vec, env positional, env flag/count.
fn envconf() -> Command {
    Command::new("demo").version("1.0").about("Env app")
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .global(true).env("S16_VERB").help("Verbose"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).env("S16_MODE2")
            .default_value("slow").help("Mode"))
        .arg(Arg::new("level").long("level").value_name("N")
            .env("S16_LEVEL").hide_env_values(true)
            .default_value("1").default_value_if("mode", "fast", "9")
            .help("Level"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env("S16_TOKEN").hide_env(true).conflicts_with("plain")
            .help("Token"))
        .arg(Arg::new("plain").long("plain").action(ArgAction::SetTrue)
            .help("Plain"))
        .arg(Arg::new("user").long("user").value_name("USER")
            .env("S16_USER").requires("pass").help("User"))
        .arg(Arg::new("pass").long("pass").value_name("PASS")
            .env("S16_PASS").hide_env_values(true).help("Pass"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..=1).default_missing_value("yes")
            .env("S16_OPT").default_value("no").help("Opt"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(',').action(ArgAction::Append)
            .env("S16_CSV").help("Csv"))
        .arg(Arg::new("file").value_name("FILE")
            .env("S16_FILE").help("File"))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("force").short('f').long("force")
                .action(ArgAction::SetTrue).env("S16_FORCE").help("Force"))
            .arg(Arg::new("solo").long("solo").exclusive(true)
                .action(ArgAction::SetTrue).help("Solo"))
            .arg(Arg::new("path").value_name("PATH").help("Path")))
        .subcommand(Command::new("cfg").about("Config")
            .arg(Arg::new("only").long("only").value_name("ONLY")
                .exclusive(true).env("S16_ONLY").help("Only"))
            .arg(Arg::new("other").long("other").action(ArgAction::SetTrue)
                .help("Other")))
}

// multiext: multicall + external subcommands + globals
// (root globals do not exist under multicall; applet-level
// globals, nested external, infer, propagate-version).
fn multiext() -> Command {
    Command::new("demo").version("2.0").about("Multicall ext app")
        .multicall(true).propagate_version(true).infer_long_args(true)
        .subcommand(Command::new("git").about("Git applet")
            .allow_external_subcommands(true).infer_subcommands(true)
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).global(true).help("Verbose"))
            .arg(Arg::new("config").long("config").value_name("FILE")
                .env("S16_CFG").default_value("cfg").global(true).help("Config"))
            .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
            .subcommand(Command::new("status").about("Status")
                .visible_alias("st")
                .arg(Arg::new("short").short('s').long("short")
                    .action(ArgAction::SetTrue).help("Short")))
            .subcommand(Command::new("remote").about("Remote")
                .allow_external_subcommands(true)
                .arg(Arg::new("token").long("token").value_name("TOK")
                    .global(true).help("Token"))
                .subcommand(Command::new("add").about("Add remote")
                    .arg(Arg::new("url").value_name("URL").required(true)
                        .help("Url")))))
        .subcommand(Command::new("ls").about("List files")
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).global(true).help("All"))
            .arg(Arg::new("path").value_name("PATH")
                .num_args(0..).action(ArgAction::Append).help("Path"))
            .subcommand(Command::new("inner").about("Inner ls")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep"))))
        .subcommand(Command::new("demo").about("Self applet")
            .arg_required_else_help(true)
            .arg(Arg::new("name").long("name").value_name("NAME").help("Name")))
}

// locsty: locale x styled x template combos. English is
// byte-compared here; bn/banglish sanity in `locale` mode.
fn locsty() -> Command {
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
    let color = match std::env::var("S16_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    };
    Command::new("demo").version("3.1").author("Au Thor")
        .about("Styled template app")
        .long_about("Styled template app, long form with enough words to wrap at narrow widths for sure and then some more words")
        .before_help("BH").after_help("AH")
        .before_long_help("BLH").after_long_help("ALH")
        .color(color).styles(styles)
        .help_template("{before-help}{about-with-newline}{usage-heading} {usage}\n\n{all-args}{after-help}")
        .next_help_heading("Naming")
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env("S16_CFG").default_value("bob").help("Name"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").help("Fast mode help"),
                PossibleValue::new("slow").help("Slow mode help").alias("sl"),
                PossibleValue::new("secret").help("Secret mode").hide(true),
            ])
            .help_heading("Behaviour").help("Mode")
            .long_help("Mode, long form with words"))
        .arg(Arg::new("wide").long("wide").value_name("W")
            .next_line_help(true).display_order(5)
            .help("Wide help that sits on the next line always"))
        .arg(Arg::new("req").long("req").value_name("R").required(true)
            .help("Required one"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("go").about("Go").long_about("Go long form")
            .help_template("{usage-heading} {usage}\n{options}~{positionals}~{subcommands}")
            .arg(Arg::new("x").long("x").value_name("X").help("X"))
            .arg(Arg::new("y").value_name("Y").required(true).help("Y"))
            .subcommand(Command::new("deep").about("Deep sub")
                .arg(Arg::new("z").long("z").action(ArgAction::SetTrue)
                    .help("Z"))))
        .subcommand(Command::new("stop").about("Stop")
            .help_template("{tab}{name} {version}\n{usage}\n{subcommands}"))
}

// derive5: derive-schema shapes rebuilt, incl. the lost
// Step-14-remainder 2400-shape families (implicit-group /
// required-vec / help-usage / external / vec-pos; those
// divergences were fixed at Step 15 residue -- prove exact
// now). Each subcommand is one derive struct shape with its
// implicit PascalCase group (multiple=true, direct args),
// exactly as clap_derive emits.
fn derive5() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app")
        // struct Flat { tag: Vec<String>, rest: Vec<String> }
        // implicit group "Flat" over both (flatten shape)
        .subcommand(Command::new("flat").about("Flatten vec")
            .arg(Arg::new("tag").long("tag").value_name("TAG")
                .action(ArgAction::Append).help("Tag"))
            .arg(Arg::new("rest").value_name("REST")
                .num_args(1..).action(ArgAction::Append).help("Rest"))
            .group(ArgGroup::new("Flat").args(["tag", "rest"]).multiple(true)))
        // struct Req { req: Vec<String> } required vec pos
        .subcommand(Command::new("reqvec").about("Required vec")
            .arg(Arg::new("flag").long("flag").action(ArgAction::SetTrue)
                .help("Flag"))
            .arg(Arg::new("req").value_name("REQ").required(true)
                .num_args(1..).action(ArgAction::Append).help("Req"))
            .group(ArgGroup::new("Reqvec").args(["flag", "req"]).multiple(true)))
        // required vec option + required pair positional
        // (help-usage / missing-list spelling shapes)
        .subcommand(Command::new("reqopt").about("Required opt vec")
            .arg(Arg::new("item").long("item").value_name("I")
                .required(true).num_args(1..).action(ArgAction::Append)
                .help("Item"))
            .arg(Arg::new("pair").value_name("PAIR").required(true)
                .num_args(2).help("Pair"))
            .group(ArgGroup::new("Reqopt").args(["item", "pair"]).multiple(true)))
        // external_subcommand derive shape
        .subcommand(Command::new("ext").about("External host")
            .allow_external_subcommands(true)
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).global(true).help("Verbose"))
            .subcommand(Command::new("known").about("Known sub")
                .arg(Arg::new("x").long("x").help("X")))
            .group(ArgGroup::new("Ext").args(["verbose"]).multiple(true)))
        // vec positional variants: last vec, trailing var arg,
        // plain Append positional (per-value react), vec+last
        .subcommand(Command::new("vecs").about("Vec variants")
            .arg(Arg::new("head").value_name("HEAD").help("Head"))
            .arg(Arg::new("tail").value_name("TAIL").last(true)
                .num_args(1..).action(ArgAction::Append).help("Tail"))
            .group(ArgGroup::new("Vecs").args(["head", "tail"]).multiple(true)))
        .subcommand(Command::new("plainvec").about("Plain append pos")
            .arg(Arg::new("rest").value_name("REST")
                .action(ArgAction::Append).help("Rest"))
            .group(ArgGroup::new("Plainvec").args(["rest"]).multiple(true)))
        .subcommand(Command::new("trail").about("Trailing var arg")
            .arg(Arg::new("cmd").value_name("CMD").required(true).help("Cmd"))
            .arg(Arg::new("args").value_name("ARGS").num_args(1..)
                .trailing_var_arg(true).allow_hyphen_values(true).help("Args"))
            .group(ArgGroup::new("Trail").args(["cmd", "args"]).multiple(true)))
        // flatten group required + multiple(false) choice,
        // group requires an outside arg
        .subcommand(Command::new("choice").about("Group choice")
            .arg(Arg::new("fast").long("fast").action(ArgAction::SetTrue)
                .help("Fast"))
            .arg(Arg::new("slow").long("slow").action(ArgAction::SetTrue)
                .help("Slow"))
            .arg(Arg::new("out").long("out").value_name("OUT").help("Out"))
            .group(ArgGroup::new("Mode").args(["fast", "slow"])
                .required(true).multiple(false).requires("out"))
            .group(ArgGroup::new("Choice").args(["fast", "slow", "out"])
                .multiple(true)))
}

// groupreq: groups + requires(_all) + required_unless_*
// + exclusive + overrides_with / args_override_self.
fn groupreq() -> Command {
    Command::new("demo").version("1.0").about("Group app").args_override_self(true)
        .arg(Arg::new("fast").long("fast").action(ArgAction::SetTrue)
            .help("Fast"))
        .arg(Arg::new("slow").long("slow").action(ArgAction::SetTrue)
            .help("Slow"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .arg(Arg::new("src").long("src").value_name("SRC")
            .required_unless_present_any(["fast", "slow"]).help("Src"))
        .arg(Arg::new("dst").long("dst").value_name("DST")
            .required_unless_present_all(["fast", "name"]).help("Dst"))
        .arg(Arg::new("a").long("a").action(ArgAction::SetTrue)
            .requires_all(["b", "c"]).help("A"))
        .arg(Arg::new("b").long("b").value_name("B").help("B"))
        .arg(Arg::new("c").long("c").value_name("C").help("C"))
        .arg(Arg::new("color").long("color").value_name("WHEN")
            .value_parser(["always", "auto", "never"])
            .overrides_with("no-color").help("Color"))
        .arg(Arg::new("no-color").long("no-color")
            .action(ArgAction::SetTrue).overrides_with("color")
            .help("No color"))
        .arg(Arg::new("level").long("level").value_name("N")
            .help("Level"))
        .group(ArgGroup::new("mode").args(["fast", "slow"])
            .required(false).multiple(false))
        .group(ArgGroup::new("extra").args(["name"]).conflicts_with("mode"))
        .subcommand(Command::new("pick").about("Pick one")
            .arg(Arg::new("aa").long("aa").action(ArgAction::SetTrue)
                .help("Aa"))
            .arg(Arg::new("bb").long("bb").action(ArgAction::SetTrue)
                .help("Bb"))
            .arg(Arg::new("solo").long("solo").exclusive(true)
                .action(ArgAction::SetTrue).help("Solo"))
            .group(ArgGroup::new("pickg").args(["aa", "bb"]).required(true)))
}

// numparse: typed value parsers + ignore_case + negative
// numbers + require_equals + hyphen values + delimiters.
fn numparse() -> Command {
    Command::new("demo").version("1.0").about("Num app")
        .allow_negative_numbers(true)
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .help("Port"))
        .arg(Arg::new("delta").long("delta").value_name("D")
            .value_parser(clap::value_parser!(i64).range(-10..=10))
            .help("Delta"))
        .arg(Arg::new("ratio").long("ratio").value_name("R")
            .value_parser(clap::value_parser!(f64)).help("Ratio"))
        .arg(Arg::new("flag").long("flag").value_name("F")
            .value_parser(clap::builder::BoolValueParser::new())
            .help("Flag"))
        .arg(Arg::new("maybe").long("maybe").value_name("M")
            .value_parser(clap::builder::BoolishValueParser::new())
            .help("Maybe"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["Fast", "Slow"]).ignore_case(true).help("Mode"))
        .arg(Arg::new("eq").long("eq").value_name("E")
            .require_equals(true).num_args(0..=1)
            .default_missing_value("dflt").help("Eq"))
        .arg(Arg::new("hyph").long("hyph").value_name("H")
            .allow_hyphen_values(true).help("Hyph"))
        .arg(Arg::new("nums").long("nums").value_name("N")
            .value_delimiter(',').value_parser(clap::value_parser!(i64))
            .action(ArgAction::Append).help("Nums"))
        .arg(Arg::new("count").value_name("COUNT")
            .value_parser(clap::value_parser!(i64)).help("Count"))
        .subcommand(Command::new("calc").about("Calc")
            .allow_negative_numbers(false)
            .arg(Arg::new("x").value_name("X")
                .value_parser(clap::value_parser!(f64)).help("X"))
            .arg(Arg::new("y").value_name("Y")
                .value_parser(clap::value_parser!(u64)).help("Y")))
}

// disable: disable_help/version/help-subcommand, custom
// help/version flags, arg_required_else_help +
// subcommand_required, term_width/max_term_width,
// override_usage, bin_name.
fn disable() -> Command {
    Command::new("demo").version("9.9").about("Disable app")
        .bin_name("mytool")
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .subcommand(Command::new("nohelp").about("No help flag")
            .disable_help_flag(true)
            .arg(Arg::new("help").long("help").value_name("H").help("Own help"))
            .arg(Arg::new("x").long("x").action(ArgAction::SetTrue).help("X")))
        .subcommand(Command::new("nover").about("No version flag")
            .disable_version_flag(true).version("1.1")
            .arg(Arg::new("version").long("version").value_name("V")
                .help("Own version")))
        .subcommand(Command::new("nohelpsub").about("No help subcommand")
            .disable_help_subcommand(true)
            .arg(Arg::new("y").long("y").action(ArgAction::SetTrue).help("Y"))
            .subcommand(Command::new("inner").about("Inner")
                .arg(Arg::new("z").long("z").help("Z"))))
        .subcommand(Command::new("custom").about("Custom help/version")
            .disable_help_flag(true).disable_version_flag(true)
            .version("2.2")
            .arg(Arg::new("assist").short('A').long("assist")
                .action(ArgAction::Help).help("Assist"))
            .arg(Arg::new("ver").short('W').long("ver")
                .action(ArgAction::Version).help("Ver"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("needsub").about("Sub required")
            .subcommand_required(true).arg_required_else_help(true)
            .arg(Arg::new("own").long("own").action(ArgAction::SetTrue)
                .help("Own"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("w").long("w").help("W"))))
        .subcommand(Command::new("width").about("Width app with several words to wrap around")
            .term_width(50).max_term_width(70)
            .override_usage("width [--special] <FILE>...")
            .arg(Arg::new("special").long("special")
                .action(ArgAction::SetTrue)
                .help("Special flag with a fairly long help text to wrap"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
}

const TREES: &[&str] = &[
    "envconf", "multiext", "locsty", "derive5", "groupreq", "numparse", "disable",
];

fn tree(name: &str) -> Command {
    match name {
        "envconf" => envconf(),
        "multiext" => multiext(),
        "locsty" => locsty(),
        "derive5" => derive5(),
        "groupreq" => groupreq(),
        "numparse" => numparse(),
        _ => disable(),
    }
}

fn ref_main() -> i32 {
    if std::env::var("S16_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S16_TREE").unwrap_or_else(|_| "envconf".into());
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
    match tree {
        "envconf" => (
            vec![
                vec![], vec!["run"], vec!["cfg"], vec!["help"],
                vec!["help", "run"], vec!["help", "cfg"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--mode", "fast", "slow", "bogus",
                "--mode=fast", "--level", "5", "--token", "tok", "--plain",
                "--user", "bob", "--pass", "pw", "--opt", "--opt=yes", "no",
                "--csv", "x,y", "--csv=z", "file.txt", "--help", "-h",
                "--version", "-V", "--bogus", "--", "-x", "", "-",
                "--force", "-f", "--solo", "path", "--only", "one", "--other",
            ],
        ),
        "multiext" => (
            vec![
                vec![], vec!["status"], vec!["st"], vec!["remote"],
                vec!["remote", "add"], vec!["frobnicate"], vec!["help"],
                vec!["help", "status"], vec!["remote", "ext1"], vec!["inner"],
            ],
            vec![
                "-v", "-vv", "--verbose", "--verb", "--config", "f.cfg",
                "--config=x", "--name", "bob", "--help", "-h", "--version",
                "-V", "--bogus", "--", "-x", "a", "b", "--short", "-s",
                "--token", "tok", "url", "--all", "-a", "path1", "path2",
                "--deep", "status", "remote", "add", "", "-", "help",
            ],
        ),
        "locsty" => (
            vec![
                vec![], vec!["go"], vec!["stop"], vec!["help"],
                vec!["help", "go"], vec!["help", "stop"], vec!["go", "deep"],
                vec!["help", "go", "deep"],
            ],
            vec![
                "--name", "bob", "--mode", "fast", "slow", "sl", "secret",
                "bogus", "--mode=fast", "--wide", "w", "--req", "r",
                "--req=r", "input.txt", "--help", "-h", "--version", "-V",
                "--bogus", "--x", "xv", "yv", "--z", "--", "-x", "",
            ],
        ),
        "derive5" => (
            vec![
                vec![], vec!["flat"], vec!["reqvec"], vec!["reqopt"],
                vec!["ext"], vec!["ext", "known"], vec!["ext", "plug1"],
                vec!["vecs"], vec!["plainvec"], vec!["trail"],
                vec!["choice"], vec!["help"], vec!["help", "flat"],
                vec!["help", "reqvec"], vec!["help", "reqopt"],
                vec!["help", "choice"], vec!["help", "vecs"],
            ],
            vec![
                "--tag", "t1", "--tag=t2", "a", "b", "c", "--flag",
                "--item", "i1", "i2", "--item=i3", "p1", "p2", "-v", "-vv",
                "--verbose", "--x", "xv", "head", "--", "t1", "t2",
                "--fast", "--slow", "--out", "o", "cmd", "--help", "-h",
                "--version", "--bogus", "-x", "", "-",
            ],
        ),
        "groupreq" => (
            vec![vec![], vec!["pick"], vec!["help"], vec!["help", "pick"]],
            vec![
                "--fast", "--slow", "--name", "bob", "--src", "s",
                "--dst", "d", "--a", "--b", "bv", "--c", "cv",
                "--color", "always", "auto", "never", "bogus",
                "--no-color", "--level", "1", "2", "--aa", "--bb",
                "--solo", "--help", "-h", "--version", "--bogus",
                "--", "-x", "",
            ],
        ),
        "numparse" => (
            vec![vec![], vec!["calc"], vec!["help"], vec!["help", "calc"]],
            vec![
                "--port", "80", "0", "65535", "65536", "-1", "abc", "1.5",
                "--delta", "-10", "10", "11", "-11", "--ratio", "1.5",
                "-0.5", "inf", "NaN", "1e3", "--flag", "true", "false",
                "yes", "--maybe", "on", "off", "y", "n", "1", "0",
                "--mode", "Fast", "fast", "FAST", "slow", "bogus",
                "--eq", "--eq=v", "--eq=", "--hyph", "-x", "--bogus",
                "--nums", "1,2,3", "4", "-5", "x,y", "-3", "42",
                "--help", "-h", "--version", "--", "",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["nohelp"], vec!["nover"], vec!["nohelpsub"],
                vec!["nohelpsub", "inner"], vec!["custom"], vec!["needsub"],
                vec!["needsub", "leaf"], vec!["width"], vec!["help"],
                vec!["help", "nohelp"], vec!["help", "custom"],
                vec!["help", "needsub"], vec!["help", "width"],
                vec!["nohelpsub", "help"], vec!["needsub", "help"],
            ],
            vec![
                "--name", "bob", "--help", "-h", "--version", "-V",
                "--help=hv", "--version=vv", "--x", "--y", "--z", "zv",
                "--assist", "-A", "--ver", "-W", "posval", "--own",
                "--w", "wv", "--special", "file.txt", "--bogus",
                "--", "-x", "", "leaf", "inner",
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
    let argv0 = if tree == "multiext" {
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
    if tree == "locsty" {
        env.push(("S16_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
        if rng.below(3) == 0 {
            env.push(("S16_CFG".into(), rng.pick(&["envname", "", "x y"]).to_string()));
        }
    }
    if tree == "envconf" {
        // env matrix: each var independently present/absent
        // with valid, empty, and invalid values
        let vars: &[(&str, &[&str])] = &[
            ("S16_VERB", &["1", "3", "true", "bogus", ""]),
            ("S16_MODE2", &["fast", "slow", "bogus", ""]),
            ("S16_LEVEL", &["7", "", "x y"]),
            ("S16_TOKEN", &["envtok", ""]),
            ("S16_USER", &["envuser", ""]),
            ("S16_PASS", &["envpass", ""]),
            ("S16_OPT", &["envopt", ""]),
            ("S16_CSV", &["a,b,c", "solo", "", "a,,b"]),
            ("S16_FILE", &["envfile.txt", ""]),
            ("S16_FORCE", &["true", "false", "1", "bogus", ""]),
            ("S16_ONLY", &["envonly", ""]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
            }
        }
    }
    if tree == "multiext" && rng.below(3) == 0 {
        env.push(("S16_CFG".into(), rng.pick(&["envcfg", "", "x y"]).to_string()));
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
        .env("S16_TREE", case.tree)
        .env("S16_MODE", "ref")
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
    let div_path = std::env::var("S16_DIV").unwrap_or_else(|_| "fuzz-r5-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["locsty"],
        _ => TREES.to_vec(),
    };
    for tree in trees {
        if let Some(f) = filter {
            if f != tree {
                continue;
            }
        }
        let mut rng = Rng(seed ^ (tree.len() as u64) << 32 ^ 0x516);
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
                let o = spawn(pr_bin, &case, &[("S16_LOCALE".into(), loc.into())]);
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
        "", "-", "--", "--m", "--mo", "--n", "r", "run", "f", "--mode",
        "fa", "--tag", "--verbose", "help", "--bogus", "remote", "add",
        "--config", "x", "--fast", "--port", "8", "--color", "al",
        "flat", "choice", "--item", "git", "ls", "--assist",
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
    let argv0 = if tree == "multiext" {
        rng.pick(&["git", "ls", "demo"]).to_string()
    } else {
        "demo".into()
    };
    Case { tree, argv0, args, env }
}

fn main() {
    let mode = std::env::var("S16_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S16_MODE=run|dyn|locale clap-fuzz-r5 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261223);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

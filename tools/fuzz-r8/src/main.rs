// Fuzz widening round 8 (Step 19 worker D): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S19_MODE):
//   ref     parse/dynamic entry for the tree in S19_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: flagalias + narrowtmpl sanity on the
//           Pirbaba side only (bn/banglish locale is a
//           Pirbaba extension with no upstream counterpart;
//           English byte-compared in `run` via those trees)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S19_DIV (default
// fuzz-r8-div.txt in cwd), capped per tree.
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
// Round 8 families: flagalias, negargterm, reqcycle,
// derive8, envdefconf, multiextflag, narrowtmpl. None of
// these combinations were covered by rounds 4/5/6/7
// (see README).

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
    match std::env::var("S19_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// flagalias: subcommand flag aliases (visible/hidden long
// and short) x styled/colour matrix x infer_subcommands,
// global args, required arg inside a flag-invoked sub.
// English byte-compared; Bangla/Banglish locale sanity in
// `locale` mode.
fn flagalias() -> Command {
    Command::new("demo").version("3.0").long_version("3.0-long")
        .about("Flag alias app")
        .long_about("Flag alias app, long form with words")
        .infer_subcommands(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE")
            .default_value("cfg").global(true).help("Config"))
        .subcommand(Command::new("build").about("Build it")
            .long_about("Build it, long form")
            .visible_alias("b")
            .visible_long_flag_alias("compile")
            .long_flag_alias("make")
            .visible_short_flag_alias('B')
            .short_flag_alias('k')
            .arg(Arg::new("release").short('r').long("release")
                .action(ArgAction::SetTrue).help("Release"))
            .arg(Arg::new("target").long("target").value_name("T")
                .required(true).help("Target")))
        .subcommand(Command::new("test").about("Test it")
            .long_flag_alias("check")
            .short_flag_alias('t')
            .arg(Arg::new("filter").long("filter").value_name("F")
                .help("Filter"))
            .arg(Arg::new("name").value_name("NAME").help("Name")))
        .subcommand(Command::new("clean").about("Clean it")
            .visible_long_flag_alias("wipe")
            .arg(Arg::new("all").long("all")
                .action(ArgAction::SetTrue).help("All"))
            .arg(Arg::new("dry-run").long("dry-run")
                .action(ArgAction::SetTrue).help("Dry run")))
}

// negargterm: per-arg allow_negative_numbers (no
// command-level setting) x value_terminator x delimiter
// num_args ranges x require_equals, negative positional
// runs before `--`, subcommand with its own mix.
fn negargterm() -> Command {
    Command::new("demo").version("1.0").about("Neg arg term app")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("offset").long("offset").value_name("N")
            .value_parser(clap::value_parser!(i64).range(-100..=100))
            .allow_negative_numbers(true).help("Offset"))
        .arg(Arg::new("ratio").long("ratio").value_name("R")
            .value_parser(clap::value_parser!(f64))
            .allow_negative_numbers(false).help("Ratio"))
        .arg(Arg::new("nums").long("nums").value_name("N")
            .value_delimiter(',').num_args(1..=3)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64))
            .allow_negative_numbers(true)
            .value_terminator("END").help("Nums"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(';').num_args(2)
            .action(ArgAction::Append).require_equals(true)
            .value_parser(clap::value_parser!(i64))
            .allow_negative_numbers(true).help("Csv"))
        .arg(Arg::new("items").value_name("ITEM").required(true)
            .num_args(1..).action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64))
            .allow_negative_numbers(true)
            .value_terminator(";").help("Items"))
        .arg(Arg::new("tail").value_name("TAIL").required(true)
            .help("Tail"))
        .subcommand(Command::new("plain").about("Plain sub")
            .arg(Arg::new("delta").long("delta").value_name("D")
                .value_parser(clap::value_parser!(i64)).help("Delta"))
            .arg(Arg::new("x").value_name("X")
                .value_parser(clap::value_parser!(i64))
                .allow_negative_numbers(true).help("X"))
            .arg(Arg::new("y").value_name("Y").help("Y")))
}

// reqcycle: requires cycles (arg<->arg, in a subcommand
// with and without a required group) x group
// requires/conflicts x requires_all x
// required_unless_present_any/all x conflicts_with_all.
fn reqcycle() -> Command {
    Command::new("demo").version("1.0").about("Requires cycle app")
        .arg(Arg::new("a").long("a").action(ArgAction::SetTrue)
            .requires("b").help("A"))
        .arg(Arg::new("b").long("b").value_name("B")
            .requires("a").help("B"))
        .arg(Arg::new("c").long("c").action(ArgAction::SetTrue)
            .requires_all(["d", "e"]).help("C"))
        .arg(Arg::new("d").long("d").value_name("D").help("D"))
        .arg(Arg::new("e").long("e").action(ArgAction::SetTrue)
            .requires("grp1").help("E"))
        .arg(Arg::new("f").long("f").value_name("F")
            .required_unless_present_any(["a", "c"]).help("F"))
        .arg(Arg::new("g").long("g").value_name("G")
            .required_unless_present_all(["d", "e"]).help("G"))
        .arg(Arg::new("h").long("h").action(ArgAction::SetTrue)
            .conflicts_with_all(["i", "j"]).help("H"))
        .arg(Arg::new("i").long("i").action(ArgAction::SetTrue)
            .help("I"))
        .arg(Arg::new("j").long("j").value_name("J").help("J"))
        .group(ArgGroup::new("grp1").args(["i", "j"])
            .multiple(false))
        .group(ArgGroup::new("grp2").args(["c"]).requires("d"))
        .group(ArgGroup::new("grp3").args(["h"])
            .conflicts_with("grp1"))
        .subcommand(Command::new("leaf").about("Leaf cycle")
            .arg(Arg::new("x").long("x").action(ArgAction::SetTrue)
                .requires("y").help("X"))
            .arg(Arg::new("y").long("y").value_name("Y")
                .requires("x").help("Y"))
            .group(ArgGroup::new("pick").args(["x", "y"])
                .required(true).multiple(false)))
        .subcommand(Command::new("pair").about("Pair cycle")
            .arg(Arg::new("x").long("x").action(ArgAction::SetTrue)
                .requires("y").help("X"))
            .arg(Arg::new("y").long("y").value_name("Y")
                .requires("x").help("Y"))
            .arg(Arg::new("z").long("z").value_name("Z")
                .required_unless_present("x").help("Z")))
}

// derive8: derive-schema widen -- root
// subcommand_required + arg_required_else_help, two-level
// flatten (env + default), Option<Vec> + require_equals
// Option, SCREAMING ValueEnum + ignore_case, group
// conflicts inside a struct, count + ranged default.
// Implicit PascalCase group per subcommand as clap_derive
// emits.
fn derive8() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 8")
        .subcommand_required(true).arg_required_else_help(true)
        .subcommand(Command::new("flat2").about("Flatten two levels")
            .arg(Arg::new("host").long("host").value_name("HOST")
                .env("S19_HOST").default_value("localhost")
                .help("Host"))
            .arg(Arg::new("port").long("port").value_name("PORT")
                .value_parser(clap::value_parser!(u64).range(1..=65535))
                .default_value("8080").help("Port"))
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).help("Verbose"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .required(true).help("Name"))
            .group(ArgGroup::new("Flat2")
                .args(["host", "port", "verbose", "name"])
                .multiple(true)))
        .subcommand(Command::new("optvec").about("Option vec")
            .arg(Arg::new("tag").long("tag").value_name("TAG")
                .num_args(0..).action(ArgAction::Append)
                .help("Tag"))
            .arg(Arg::new("opt").long("opt").value_name("O")
                .num_args(0..=1).require_equals(true)
                .default_missing_value("yes").help("Opt"))
            .arg(Arg::new("files").value_name("FILE")
                .num_args(0..).action(ArgAction::Append)
                .help("Files"))
            .group(ArgGroup::new("Optvec")
                .args(["tag", "opt", "files"]).multiple(true)))
        .subcommand(Command::new("enumup").about("Enum upper")
            .arg(Arg::new("mode").long("mode").value_name("MODE")
                .ignore_case(true)
                .value_parser([
                    PossibleValue::new("FAST_MODE").help("Fast")
                        .alias("fast-mode"),
                    PossibleValue::new("SLOW_MODE").help("Slow"),
                ])
                .help("Mode"))
            .arg(Arg::new("level").long("level").value_name("LEVEL")
                .value_parser([
                    PossibleValue::new("LOW").help("Low"),
                    PossibleValue::new("HIGH").help("High")
                        .hide(true),
                ])
                .default_value("LOW").help("Level"))
            .group(ArgGroup::new("Enumup")
                .args(["mode", "level"]).multiple(true)))
        .subcommand(Command::new("grpconf").about("Group conflict")
            .arg(Arg::new("alpha").long("alpha")
                .action(ArgAction::SetTrue).help("Alpha"))
            .arg(Arg::new("beta").long("beta").value_name("B")
                .help("Beta"))
            .arg(Arg::new("gamma").long("gamma").value_name("G")
                .help("Gamma"))
            .arg(Arg::new("delta").long("delta").value_name("D")
                .required_unless_present("choice").help("Delta"))
            .group(ArgGroup::new("choice").args(["alpha", "beta"])
                .multiple(true).conflicts_with("other"))
            .group(ArgGroup::new("other").args(["gamma"]))
            .group(ArgGroup::new("Grpconf")
                .args(["alpha", "beta", "gamma", "delta"])
                .multiple(true)))
        .subcommand(Command::new("count8").about("Count jobs")
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).help("Verbose"))
            .arg(Arg::new("force").long("force")
                .action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("jobs").long("jobs").value_name("JOBS")
                .value_parser(clap::value_parser!(u64).range(1..=64))
                .default_value("4").help("Jobs"))
            .arg(Arg::new("input").value_name("INPUT")
                .required(true).help("Input"))
            .group(ArgGroup::new("Count8")
                .args(["verbose", "force", "jobs", "input"])
                .multiple(true)))
}

// envdefconf: env x overrides_with x default_value_ifs
// (two rules) x conflicts_with_all x hide_env_values x
// exclusive env x required_unless + env, env matrix
// (valid/empty/invalid per var).
fn envdefconf() -> Command {
    Command::new("demo").version("1.0").about("Env default conflict app")
        .arg(Arg::new("fast").long("fast")
            .action(ArgAction::SetTrue).env("S19_FAST")
            .overrides_with("slow").help("Fast"))
        .arg(Arg::new("slow").long("slow")
            .action(ArgAction::SetTrue).env("S19_SLOW")
            .overrides_with("fast").help("Slow"))
        .arg(Arg::new("level").long("level").value_name("N")
            .default_value("1")
            .default_value_ifs([("fast", "true", "9"), ("slow", "true", "2")])
            .help("Level"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env("S19_NAME").conflicts_with_all(["src", "dst"])
            .help("Name"))
        .arg(Arg::new("src").long("src").value_name("SRC")
            .env("S19_SRC").help("Src"))
        .arg(Arg::new("dst").long("dst").value_name("DST")
            .default_value("dflt").help("Dst"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["auto", "manual"]).env("S19_MODEV")
            .default_value("auto").hide_env_values(true)
            .help("Mode"))
        .arg(Arg::new("solo").long("solo").exclusive(true)
            .action(ArgAction::SetTrue).env("S19_SOLO")
            .help("Solo"))
        .arg(Arg::new("need").long("need").value_name("NEED")
            .env("S19_NEED")
            .required_unless_present_any(["name", "src"])
            .help("Need"))
        .subcommand(Command::new("pick").about("Pick one")
            .arg(Arg::new("aa").long("aa")
                .action(ArgAction::SetTrue).env("S19_AA")
                .overrides_with("bb").help("Aa"))
            .arg(Arg::new("bb").long("bb")
                .action(ArgAction::SetTrue).env("S19_BB")
                .overrides_with("aa").help("Bb"))
            .arg(Arg::new("cc").long("cc").value_name("CC")
                .default_value("0")
                .default_value_if("aa", "true", "7").help("Cc")))
}

// multiextflag: multicall x external subcommands x flag
// aliases (applet-level and nested), globals, argv[0]
// basename dispatch incl. paths/unknown/empty/upper-case.
fn multiextflag() -> Command {
    Command::new("demo").version("2.0").about("Multicall ext flag app")
        .multicall(true).propagate_version(true)
        .subcommand(Command::new("git").about("Git applet")
            .long_flag_alias("g")
            .allow_external_subcommands(true)
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).global(true).help("Verbose"))
            .arg(Arg::new("config").long("config").value_name("FILE")
                .env("S19_CFG").default_value("cfg").global(true)
                .help("Config"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .subcommand(Command::new("status").about("Status")
                .visible_alias("st")
                .visible_long_flag_alias("stat")
                .short_flag_alias('S')
                .arg(Arg::new("short").short('s').long("short")
                    .action(ArgAction::SetTrue).help("Short")))
            .subcommand(Command::new("remote").about("Remote")
                .allow_external_subcommands(true)
                .arg(Arg::new("token").long("token").value_name("TOK")
                    .global(true).help("Token"))
                .subcommand(Command::new("add").about("Add remote")
                    .arg(Arg::new("url").value_name("URL")
                        .required(true).help("Url")))))
        .subcommand(Command::new("ls").about("List files")
            .visible_long_flag_alias("list")
            .short_flag_alias('l')
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).global(true).help("All"))
            .arg(Arg::new("path").value_name("PATH")
                .num_args(0..).action(ArgAction::Append)
                .help("Path"))
            .subcommand(Command::new("inner").about("Inner ls")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep"))))
        .subcommand(Command::new("demo").about("Self applet")
            .arg_required_else_help(true)
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name")))
}

// narrowtmpl: narrow COLUMNS focus (gen_case biases this
// tree to 0..=60 + malformed) x help templates (root and
// subcommand) x styled/colour matrix x headings /
// next_line_help / env+default suffixes / long help
// wrapping. English byte-compared; locale sanity in
// `locale` mode.
fn narrowtmpl() -> Command {
    Command::new("demo").version("4.2").about("Narrow template app")
        .long_about("Narrow template app, long form with several words to wrap around")
        .before_help("Before help text that is long enough to wrap at narrow widths")
        .after_help("After help text that is long enough to wrap at narrow widths")
        .before_long_help("Before long help text that is long enough to wrap at narrow widths")
        .after_long_help("After long help text that is long enough to wrap at narrow widths")
        .help_template("{before-help}{about-with-newline}{usage-heading} {usage}\n\n{all-args}{after-help}")
        .color(style_color()).styles(styled())
        .arg(Arg::new("host").long("host").value_name("HOST")
            .env("S19_HOST").default_value("localhost")
            .help_heading("Network")
            .help("Host name to connect to for the remote service endpoint")
            .long_help("Host name to connect to for the remote service endpoint, long form"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(u64).range(1..=65535))
            .default_value("8080").help_heading("Network")
            .help("Port number"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).next_line_help(true)
            .help("Verbose output with a long explanation that wraps")
            .long_help("Verbose output with a long explanation that wraps, long form"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").help("Fast mode")
                    .alias("f"),
                PossibleValue::new("slow").help("Slow mode"),
            ])
            .help("Mode"))
        .arg(Arg::new("input").value_name("INPUT")
            .help("Input file to process with a long explanation"))
        .subcommand(Command::new("serve").about("Serve it")
            .long_about("Serve it, long form with several words to wrap around")
            .help_template("{tab}{name} {version}\n{usage}\n{options}~{positionals}~{subcommands}")
            .arg(Arg::new("bind").long("bind").value_name("ADDR")
                .help_heading("Network")
                .help("Bind address for the listening socket endpoint"))
            .arg(Arg::new("workers").long("workers").value_name("N")
                .next_line_help(true)
                .help("Worker count with a long explanation that wraps"))
            .arg(Arg::new("path").value_name("PATH").help("Path"))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("x").long("x").value_name("X")
                    .help("X"))))
}

const TREES: &[&str] = &[
    "flagalias", "negargterm", "reqcycle", "derive8",
    "envdefconf", "multiextflag", "narrowtmpl",
];

fn tree(name: &str) -> Command {
    match name {
        "flagalias" => flagalias(),
        "negargterm" => negargterm(),
        "reqcycle" => reqcycle(),
        "derive8" => derive8(),
        "envdefconf" => envdefconf(),
        "multiextflag" => multiextflag(),
        _ => narrowtmpl(),
    }
}
fn ref_main() -> i32 {
    if std::env::var("S19_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S19_TREE").unwrap_or_else(|_| "flagalias".into());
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
        "flagalias" => (
            vec![
                vec![], vec!["build"], vec!["b"], vec!["bui"],
                vec!["test"], vec!["clean"], vec!["help"],
                vec!["help", "build"], vec!["help", "test"],
                vec!["help", "clean"], vec!["help", "help"],
            ],
            vec![
                "--compile", "--make", "-B", "-k", "-vB", "-Bv",
                "-vk", "--compile=x", "--check", "-t", "-vt",
                "--wipe", "--verbose", "-v", "-vv", "--config",
                "f.cfg", "--config=x", "--release", "-r",
                "--target", "tgt", "--target=tgt", "--filter",
                "flt", "nameval", "--all", "--dry-run",
                "--help", "-h", "--version", "-V", "--bogus",
                "-x", "--", "", "-", "build", "test", "clean",
            ],
        ),
        "negargterm" => (
            vec![
                vec![], vec!["plain"], vec!["help"],
                vec!["help", "plain"],
            ],
            vec![
                "-5", "-0.5", "--", "-", "--offset", "-42",
                "--offset=-7", "101", "--ratio", "-2.5",
                "--ratio=-1.5", "--nums", "1,-2", "-3,-4,-5",
                "1,2,3,4", "x,y", "END", "--csv", "1;-2",
                "--csv=1;-2", "--csv=-3;-4", "a", "b", "tail",
                ";", "-v", "-vv", "--help", "-h", "--version",
                "--bogus", "-x", "", "--delta", "-9", "5",
                "-1", "-2", "0", "--nums=-1,-2", "plain",
            ],
        ),
        "reqcycle" => (
            vec![
                vec![], vec!["leaf"], vec!["pair"],
                vec!["help"], vec!["help", "leaf"],
                vec!["help", "pair"],
            ],
            vec![
                "--a", "--b", "bv", "--c", "--d", "dv", "--e",
                "--f", "fv", "--g", "gv", "--h", "--i", "--j",
                "jv", "--x", "--y", "yv", "--z", "zv",
                "--help", "-h", "--version", "--bogus", "-x",
                "--", "", "leaf", "pair",
            ],
        ),
        "derive8" => (
            vec![
                vec![], vec!["flat2"], vec!["optvec"],
                vec!["enumup"], vec!["grpconf"], vec!["count8"],
                vec!["help"], vec!["help", "flat2"],
                vec!["help", "optvec"], vec!["help", "enumup"],
                vec!["help", "grpconf"], vec!["help", "count8"],
            ],
            vec![
                "--host", "h1", "--host=h2", "--port", "80",
                "0", "65536", "abc", "-v", "-vv", "--verbose",
                "--name", "bob", "--tag", "t1", "t2", "--opt",
                "--opt=yes", "--opt=no", "no", "file.txt",
                "--mode", "FAST_MODE", "fast_mode", "fast-mode",
                "SLOW_MODE", "bogus", "--level", "LOW", "HIGH",
                "low", "--alpha", "--beta", "bv", "--gamma",
                "gv", "--delta", "dv", "--force", "--jobs",
                "1", "64", "65", "input.txt", "--help", "-h",
                "--version", "--bogus", "-x", "", "-", "--",
            ],
        ),
        "envdefconf" => (
            vec![
                vec![], vec!["pick"], vec!["help"],
                vec!["help", "pick"],
            ],
            vec![
                "--fast", "--slow", "--level", "1", "5",
                "--name", "bob", "--src", "s", "--dst", "d",
                "--mode", "auto", "manual", "bogus", "--solo",
                "--need", "nv", "--aa", "--bb", "--cc", "3",
                "--help", "-h", "--version", "--bogus", "--",
                "-x", "",
            ],
        ),
        "multiextflag" => (
            vec![
                vec![], vec!["git"], vec!["ls"], vec!["demo"],
                vec!["help"], vec!["help", "git"],
                vec!["help", "ls"], vec!["status"],
                vec!["remote"], vec!["remote", "add"],
                vec!["inner"],
            ],
            vec![
                "--g", "--list", "-l", "--stat", "-S", "st",
                "status", "remote", "add", "inner", "extcmd",
                "arg1", "--verbose", "-v", "-vv", "--config",
                "f.cfg", "--name", "bob", "--short", "-s",
                "--token", "tok", "https://x", "--all", "-a",
                "path1", "--deep", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "", "-", "help",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["serve"], vec!["serve", "leaf"],
                vec!["help"], vec!["help", "serve"],
                vec!["help", "serve", "leaf"],
            ],
            vec![
                "--host", "h1", "--port", "80", "0", "abc",
                "-v", "-vv", "--verbose", "--mode", "fast",
                "f", "slow", "bogus", "input.txt", "--bind",
                "127.0.0.1", "--workers", "4", "path1", "--x",
                "xv", "leaf", "--help", "-h", "--version",
                "--bogus", "-x", "", "-", "--", "serve",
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
    let argv0 = if tree == "multiextflag" {
        rng.pick(&[
            "git", "ls", "demo", "bogus", "/usr/bin/git", "./ls",
            "help", "", "GIT", "git.exe", "/opt/bin/demo",
        ])
        .to_string()
    } else {
        "demo".to_string()
    };
    let mut env: Vec<(String, String)> = vec![];
    if tree == "narrowtmpl" {
        // narrow focus: mostly 0..=60, some malformed/wide
        match rng.below(8) {
            0..=4 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "5", "10", "15", "20", "25", "30", "35", "39", "40", "45", "50", "60"]).to_string())),
            5 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
            6 => env.push(("COLUMNS".into(), rng.pick(&["80", "100", "120", "200"]).to_string())),
            _ => {}
        }
    } else {
        match rng.below(6) {
            0 => {}
            1 => env.push(("COLUMNS".into(), rng.pick(&["40", "60", "80", "100", "120", "200"]).to_string())),
            2 => env.push(("COLUMNS".into(), rng.pick(&["0", "1", "2", "10", "20", "39"]).to_string())),
            3 => env.push(("COLUMNS".into(), rng.pick(&["abc", "-5", "999999", " 80", "80 "]).to_string())),
            _ => {}
        }
    }
    if tree == "flagalias" || tree == "narrowtmpl" {
        env.push(("S19_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
    if tree == "envdefconf" {
        let vars: &[(&str, &[&str])] = &[
            ("S19_FAST", &["true", "false", "1", "bogus", ""]),
            ("S19_SLOW", &["true", "false", "bogus", ""]),
            ("S19_NAME", &["envname", "", "x y"]),
            ("S19_SRC", &["envsrc", ""]),
            ("S19_MODEV", &["auto", "manual", "bogus", ""]),
            ("S19_SOLO", &["true", "false", "bogus", ""]),
            ("S19_NEED", &["envneed", ""]),
            ("S19_AA", &["true", "false", "bogus", ""]),
            ("S19_BB", &["true", "false", "bogus", ""]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
            }
        }
    }
    if (tree == "derive8" || tree == "narrowtmpl") && rng.below(3) == 0 {
        env.push(("S19_HOST".into(), rng.pick(&["envhost", "", "x y"]).to_string()));
    }
    if tree == "multiextflag" && rng.below(3) == 0 {
        env.push(("S19_CFG".into(), rng.pick(&["envcfg", "", "x y"]).to_string()));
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
        .env("S19_TREE", case.tree)
        .env("S19_MODE", "ref")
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
    let div_path = std::env::var("S19_DIV").unwrap_or_else(|_| "fuzz-r8-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["flagalias", "narrowtmpl"],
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
                let o = spawn(pr_bin, &case, &[("S19_LOCALE".into(), loc.into())]);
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
        "", "-", "--", "--m", "--mo", "--n", "r", "f", "--mode",
        "fa", "--tag", "--verbose", "help", "--bogus", "--offset", "-5",
        "--config", "x", "--fast", "--compile", "--make", "--check",
        "--wipe", "-B", "-k", "-t", "build", "bui", "test", "clean",
        "--target", "--filter", "--release", "--nums", "END", ";",
        "--csv", "--ratio", "plain", "--a", "--b", "--grp", "leaf",
        "pair", "flat2", "optvec", "enumup", "grpconf", "count8",
        "--host", "--port", "--opt", "--level", "FAST_MODE", "--alpha",
        "--jobs", "--force", "--slow", "--name", "--src", "--dst",
        "--solo", "--need", "--aa", "git", "ls", "status", "--stat",
        "-S", "--g", "--list", "-l", "remote", "inner", "--all",
        "--token", "serve", "--bind", "--workers", "--dry-run",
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
    let argv0 = if tree == "multiextflag" {
        rng.pick(&["git", "ls", "demo"]).to_string()
    } else {
        "demo".into()
    };
    Case { tree, argv0, args, env }
}

fn main() {
    let mode = std::env::var("S19_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S19_MODE=run|dyn|locale clap-fuzz-r8 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261226);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

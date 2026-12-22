// Fuzz widening round 6 (Step 17 worker D): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S17_MODE):
//   ref     parse/dynamic entry for the tree in S17_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: envlocsty sanity on the Pirbaba side only
//           (bn/banglish locale is a Pirbaba extension with
//           no upstream counterpart; English byte-compared
//           in `run` via the envlocsty tree)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S17_DIV (default
// fuzz-r6-div.txt in cwd), capped per tree.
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
// Round 6 families: negterm, helpact, envlocsty,
// deriveschema, cluster, delimnum, conflicorder.

// negterm: negative numbers x value terminator x `--` x
// last/trailing/hyphen shapes. Upstream command-level
// allow_negative_numbers is spelled per-arg in Pirbaba
// (all root args only; it does not inherit into
// subcommands, `plain` explicitly off). hyph's
// allow_hyphen positional makes unknown flag tokens
// option values upstream (MaybeHyphenValue).
fn negterm() -> Command {
    Command::new("demo").version("1.0").about("Neg term app")
        .allow_negative_numbers(true)
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("offset").long("offset").value_name("N")
            .value_parser(clap::value_parser!(i64).range(-100..=100))
            .help("Offset"))
        .arg(Arg::new("ratio").long("ratio").value_name("R")
            .value_parser(clap::value_parser!(f64)).help("Ratio"))
        .arg(Arg::new("nums").long("nums").value_name("N")
            .value_delimiter(',').num_args(1..)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64))
            .value_terminator(";").help("Nums"))
        .arg(Arg::new("items").value_name("ITEM").required(true)
            .num_args(1..).action(ArgAction::Append)
            .value_terminator(";").help("Items"))
        .arg(Arg::new("tail").value_name("TAIL").required(true)
            .help("Tail"))
        .subcommand(Command::new("plain").about("No negatives")
            .allow_negative_numbers(false)
            .arg(Arg::new("delta").long("delta").value_name("D")
                .value_parser(clap::value_parser!(i64)).help("Delta"))
            .arg(Arg::new("x").value_name("X")
                .value_parser(clap::value_parser!(i64)).help("X")))
        .subcommand(Command::new("hyph").about("Hyphen capture")
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Flag"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .arg(Arg::new("rest").value_name("REST").num_args(1..)
                .action(ArgAction::Append).allow_hyphen_values(true)
                .help("Rest")))
        .subcommand(Command::new("lasty").about("Last positional")
            .arg(Arg::new("flag").long("flag")
                .action(ArgAction::SetTrue).help("Flag"))
            .arg(Arg::new("head").value_name("HEAD").help("Head"))
            .arg(Arg::new("tail").value_name("TAIL").last(true)
                .num_args(1..).action(ArgAction::Append).help("Tail")))
}

// helpact: help/version action precedence vs required,
// unknown, clusters, `help` subcommand nesting, custom
// Help/Version actions, long_version, disabled flags.
fn helpact() -> Command {
    Command::new("demo").version("4.2").long_version("4.2-long")
        .about("Help action app")
        .long_about("Help action app, long form")
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("req").long("req").value_name("R")
            .required(true).help("Required one")
            .long_help("Required one, long form"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help("Name").long_help("Name, long form"))
        .subcommand(Command::new("custom").about("Custom actions")
            .disable_help_flag(true).disable_version_flag(true)
            .version("2.2").long_version("2.2-long")
            .arg(Arg::new("assist").short('A').long("assist")
                .action(ArgAction::Help).help("Assist"))
            .arg(Arg::new("ver").short('W').long("ver")
                .action(ArgAction::Version).help("Ver"))
            .arg(Arg::new("need").long("need").value_name("N")
                .required(true).help("Need"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
        .subcommand(Command::new("nested").about("Nested help")
            .subcommand_required(true).arg_required_else_help(true)
            .arg(Arg::new("own").long("own")
                .action(ArgAction::SetTrue).help("Own"))
            .subcommand(Command::new("leaf").about("Leaf")
                .long_about("Leaf, long form")
                .arg(Arg::new("x").long("x").value_name("X")
                    .help("X").long_help("X, long form"))))
        .subcommand(Command::new("nohelp").about("Own help arg")
            .disable_help_flag(true)
            .arg(Arg::new("help").long("help").value_name("H")
                .help("Own help"))
            .arg(Arg::new("x").long("x")
                .action(ArgAction::SetTrue).help("X")))
        .subcommand(Command::new("nohelpsub").about("No help sub")
            .disable_help_subcommand(true)
            .arg(Arg::new("y").long("y")
                .action(ArgAction::SetTrue).help("Y"))
            .subcommand(Command::new("inner").about("Inner")
                .arg(Arg::new("z").long("z").value_name("Z")
                    .help("Z"))))
}

// envlocsty: env x styled x template combos. English is
// byte-compared here; bn/banglish sanity in `locale` mode
// (Pirbaba-only extension, no upstream counterpart).
fn envlocsty() -> Command {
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
    let color = match std::env::var("S17_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    };
    Command::new("demo").version("3.2").author("Au Thor")
        .about("Env styled app")
        .long_about("Env styled app, long form with enough words to wrap at narrow widths for sure and then some")
        .before_help("BH").after_help("AH")
        .before_long_help("BLH").after_long_help("ALH")
        .color(color).styles(styles)
        .help_template("{before-help}{about-with-newline}{usage-heading} {usage}\n\n{all-args}{after-help}")
        .next_help_heading("Naming")
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env("S17_NAME").default_value("bob").help("Name"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").help("Fast mode help"),
                PossibleValue::new("slow").help("Slow mode help")
                    .alias("sl"),
                PossibleValue::new("secret").help("Secret mode")
                    .hide(true),
            ])
            .env("S17_MODE3").default_value("fast")
            .help_heading("Behaviour").help("Mode")
            .long_help("Mode, long form with words"))
        .arg(Arg::new("level").long("level").value_name("N")
            .env("S17_LEVEL").hide_env_values(true)
            .default_value("1").help("Level"))
        .arg(Arg::new("token").long("token").value_name("TOK")
            .env("S17_TOKEN").hide_env(true).help("Token"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(',').action(ArgAction::Append)
            .env("S17_CSV").default_value("d1,d2").help("Csv"))
        .arg(Arg::new("flag").long("flag")
            .action(ArgAction::SetTrue).env("S17_FLAG")
            .help("Flag"))
        .arg(Arg::new("count").short('v').long("count")
            .action(ArgAction::Count).env("S17_COUNT")
            .help("Count"))
        .arg(Arg::new("req").long("req").value_name("R")
            .required(true).help("Required one"))
        .arg(Arg::new("input").value_name("INPUT")
            .env("S17_INPUT").help("Input"))
        .subcommand(Command::new("go").about("Go")
            .long_about("Go long form")
            .help_template("{usage-heading} {usage}\n{options}~{positionals}~{subcommands}")
            .arg(Arg::new("x").long("x").value_name("X")
                .env("S17_X").default_value("dx").help("X"))
            .arg(Arg::new("y").value_name("Y").required(true)
                .help("Y"))
            .subcommand(Command::new("deep").about("Deep sub")
                .arg(Arg::new("z").long("z")
                    .action(ArgAction::SetTrue).help("Z"))))
        .subcommand(Command::new("stop").about("Stop")
            .help_template("{tab}{name} {version}\n{usage}\n{subcommands}"))
}

// deriveschema: derive-schema widen -- nested flatten
// groups, Option<Vec>/Vec shapes, bool/count fields,
// ValueEnum aliases, env+default_missing, global derive
// arg, args_conflicts_with_subcommands. Each subcommand
// carries its implicit PascalCase group (multiple=true,
// direct args) exactly as clap_derive emits.
fn deriveschema() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 6")
        // struct Flat2 { #[command(flatten)] inner: Inner,
        //   gamma: Option<String> } Inner { alpha, beta }
        .subcommand(Command::new("flat2").about("Nested flatten")
            .arg(Arg::new("alpha").long("alpha")
                .action(ArgAction::SetTrue).help("Alpha"))
            .arg(Arg::new("beta").long("beta").value_name("B")
                .help("Beta"))
            .arg(Arg::new("gamma").value_name("GAMMA").help("Gamma"))
            .group(ArgGroup::new("Inner").args(["alpha", "beta"])
                .multiple(true))
            .group(ArgGroup::new("Flat2")
                .args(["alpha", "beta", "gamma"]).multiple(true)))
        // Option<Vec<String>> + Vec<String> positional
        .subcommand(Command::new("optvec").about("Option vec")
            .arg(Arg::new("tag").long("tag").value_name("TAG")
                .num_args(0..).action(ArgAction::Append)
                .help("Tag"))
            .arg(Arg::new("item").long("item").value_name("I")
                .num_args(1..).action(ArgAction::Append)
                .help("Item"))
            .arg(Arg::new("rest").value_name("REST").num_args(0..)
                .action(ArgAction::Append).help("Rest"))
            .group(ArgGroup::new("Optvec")
                .args(["tag", "item", "rest"]).multiple(true)))
        // bool / SetFalse / count fields
        .subcommand(Command::new("bools").about("Bool fields")
            .arg(Arg::new("on").long("on")
                .action(ArgAction::SetTrue).help("On"))
            .arg(Arg::new("off").long("off")
                .action(ArgAction::SetFalse).help("Off"))
            .arg(Arg::new("maybe").long("maybe").value_name("M")
                .value_parser(clap::builder::BoolishValueParser::new())
                .help("Maybe"))
            .arg(Arg::new("verbose").short('v').long("verbose")
                .action(ArgAction::Count).help("Verbose"))
            .group(ArgGroup::new("Bools")
                .args(["on", "off", "maybe", "verbose"])
                .multiple(true)))
        // ValueEnum arg + enum subcommands with aliases
        .subcommand(Command::new("enumsub").about("Enum shapes")
            .arg(Arg::new("color").long("color").value_name("C")
                .value_parser([
                    PossibleValue::new("red").help("Red one")
                        .alias("r"),
                    PossibleValue::new("green").help("Green one")
                        .alias("g"),
                    PossibleValue::new("blue").help("Blue one")
                        .hide(true),
                ])
                .ignore_case(true).help("Color"))
            .group(ArgGroup::new("Enumsub").args(["color"])
                .multiple(true))
            .subcommand(Command::new("run").about("Run variant")
                .visible_alias("r")
                .arg(Arg::new("speed").long("speed")
                    .value_name("S").help("Speed")))
            .subcommand(Command::new("walk").about("Walk variant")
                .alias("w")
                .arg(Arg::new("pace").long("pace")
                    .value_name("P").help("Pace"))))
        // env + default + default_missing derive fields
        .subcommand(Command::new("envdef").about("Env default")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .num_args(0..=1).default_missing_value("yes")
                .env("S17_OPT").default_value("no").help("Opt"))
            .arg(Arg::new("host").long("host").value_name("H")
                .env("S17_HOST").default_value("localhost")
                .help("Host"))
            .arg(Arg::new("port").long("port").value_name("P")
                .value_parser(clap::value_parser!(u64).range(1..=65535))
                .env("S17_PORT").help("Port"))
            .group(ArgGroup::new("Envdef")
                .args(["opt", "host", "port"]).multiple(true)))
        // global derive arg + nested subcommand
        .subcommand(Command::new("glob").about("Global derive")
            .arg(Arg::new("config").long("config")
                .value_name("FILE").env("S17_CFG")
                .default_value("cfg").global(true).help("Config"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .group(ArgGroup::new("Glob").args(["config", "name"])
                .multiple(true))
            .subcommand(Command::new("inner").about("Inner")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep"))))
        // args_conflicts_with_subcommands derive shape
        .subcommand(Command::new("confsub").about("Args vs sub")
            .args_conflicts_with_subcommands(true)
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .arg(Arg::new("file").value_name("FILE").help("File"))
            .group(ArgGroup::new("Confsub").args(["name", "file"])
                .multiple(true))
            .subcommand(Command::new("run").about("Run sub")
                .arg(Arg::new("x").long("x").value_name("X")
                    .help("X"))))
}

// cluster: short clusters, attached/equals values,
// infer_long_args ambiguity, infer_subcommands, arg and
// subcommand aliases (visible + hidden).
fn cluster() -> Command {
    Command::new("demo").version("1.0").about("Cluster app")
        .infer_long_args(true).infer_subcommands(true)
        .arg(Arg::new("aaa").short('a').long("aaa")
            .action(ArgAction::SetTrue).help("Aaa"))
        .arg(Arg::new("bbb").short('b').long("bbb")
            .action(ArgAction::SetTrue).help("Bbb"))
        .arg(Arg::new("out").short('o').long("output")
            .value_name("OUT").visible_alias("out")
            .help("Output"))
        .arg(Arg::new("outlier").long("outlier").value_name("OL")
            .alias("ol").help("Outlier"))
        .arg(Arg::new("pick").short('p').long("pick")
            .value_name("P").num_args(0..=1)
            .default_missing_value("dflt").help("Pick"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("file").value_name("FILE").help("File"))
        .subcommand(Command::new("build").about("Build it")
            .visible_alias("b")
            .arg(Arg::new("release").short('r').long("release")
                .action(ArgAction::SetTrue).help("Release"))
            .arg(Arg::new("target").long("target")
                .value_name("T").help("Target")))
        .subcommand(Command::new("bundle").about("Bundle it")
            .alias("bun")
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).help("All")))
}

// delimnum: num_args ranges x delimiters x defaults x
// require_equals x terminator subcommand shapes.
fn delimnum() -> Command {
    Command::new("demo").version("1.0").about("Delim app")
        .arg(Arg::new("pair").long("pair").value_name("P")
            .num_args(2).help("Pair"))
        .arg(Arg::new("range").long("range").value_name("R")
            .num_args(2..=3).action(ArgAction::Append)
            .help("Range"))
        .arg(Arg::new("many").long("many").value_name("M")
            .num_args(1..).action(ArgAction::Append)
            .value_delimiter(';').help("Many"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(',').action(ArgAction::Append)
            .default_values(["d1", "d2"]).help("Csv"))
        .arg(Arg::new("opt").long("opt").value_name("O")
            .num_args(0..=1).default_missing_value("yes")
            .help("Opt"))
        .arg(Arg::new("eq").long("eq").value_name("E")
            .require_equals(true).num_args(0..=1)
            .default_missing_value("dflt").help("Eq"))
        .arg(Arg::new("first").value_name("FIRST").help("First"))
        .arg(Arg::new("rest").value_name("REST").num_args(0..)
            .action(ArgAction::Append).help("Rest"))
        .subcommand(Command::new("term").about("Terminator sub")
            .arg(Arg::new("vals").long("vals").value_name("V")
                .num_args(1..).action(ArgAction::Append)
                .value_terminator("END").help("Vals"))
            .arg(Arg::new("multi").value_name("MULTI")
                .num_args(1..).action(ArgAction::Append)
                .required(true).value_terminator(";")
                .help("Multi"))
            .arg(Arg::new("tail").value_name("TAIL")
                .required(true).help("Tail")))
}

// conflicorder: conflicts/requires/exclusive/overrides/
// default_value_if ordering and error precedence.
fn conflicorder() -> Command {
    Command::new("demo").version("1.0").about("Conflict app")
        .arg(Arg::new("fast").long("fast")
            .action(ArgAction::SetTrue).help("Fast"))
        .arg(Arg::new("slow").long("slow")
            .action(ArgAction::SetTrue).help("Slow"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help("Name"))
        .arg(Arg::new("src").long("src").value_name("SRC")
            .required_unless_present_any(["fast", "slow"])
            .help("Src"))
        .arg(Arg::new("dst").long("dst").value_name("DST")
            .required_unless_present_all(["fast", "name"])
            .help("Dst"))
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
            .default_value("1")
            .default_value_if("fast", "true", "9")
            .help("Level"))
        .arg(Arg::new("solo").long("solo").exclusive(true)
            .action(ArgAction::SetTrue).help("Solo"))
        .group(ArgGroup::new("mode").args(["fast", "slow"])
            .required(false).multiple(false))
        .group(ArgGroup::new("extra").args(["name"])
            .conflicts_with("mode"))
        .subcommand(Command::new("pick").about("Pick one")
            .args_conflicts_with_subcommands(true)
            .arg(Arg::new("aa").long("aa")
                .action(ArgAction::SetTrue).help("Aa"))
            .arg(Arg::new("bb").long("bb")
                .action(ArgAction::SetTrue).help("Bb"))
            .arg(Arg::new("solo").long("solo").exclusive(true)
                .action(ArgAction::SetTrue).help("Solo"))
            .group(ArgGroup::new("pickg").args(["aa", "bb"])
                .required(true))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("w").long("w").value_name("W")
                    .help("W"))))
}

const TREES: &[&str] = &[
    "negterm", "helpact", "envlocsty", "deriveschema",
    "cluster", "delimnum", "conflicorder",
];

fn tree(name: &str) -> Command {
    match name {
        "negterm" => negterm(),
        "helpact" => helpact(),
        "envlocsty" => envlocsty(),
        "deriveschema" => deriveschema(),
        "cluster" => cluster(),
        "delimnum" => delimnum(),
        _ => conflicorder(),
    }
}
fn ref_main() -> i32 {
    if std::env::var("S17_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S17_TREE").unwrap_or_else(|_| "negterm".into());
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
        "negterm" => (
            vec![
                vec![], vec!["plain"], vec!["hyph"], vec!["lasty"],
                vec!["help"], vec!["help", "plain"],
                vec!["help", "hyph"], vec!["help", "lasty"],
            ],
            vec![
                "-5", "-0.5", "-1e3", "--", "-", ";", "--offset",
                "-42", "--offset=-7", "--offset", "101", "--ratio",
                "-2.5", "inf", "--nums", "1,-2,3", "-4", "x,y",
                "a", "b", "tail", "-v", "-vv", "--verbose",
                "--help", "-h", "--version", "-V", "--bogus", "-x",
                "", "--delta", "-9", "5", "--flag", "--name",
                "bob", "--name=-x", "head", "-0", "--offset=-0",
            ],
        ),
        "helpact" => (
            vec![
                vec![], vec!["custom"], vec!["nested"],
                vec!["nested", "leaf"], vec!["nohelp"],
                vec!["nohelpsub"], vec!["nohelpsub", "inner"],
                vec!["help"], vec!["help", "custom"],
                vec!["help", "nested"], vec!["help", "nested", "leaf"],
                vec!["help", "help"], vec!["nested", "help"],
                vec!["nested", "help", "leaf"],
                vec!["nohelpsub", "help"],
            ],
            vec![
                "--help", "-h", "--version", "-V", "-vh", "-hv",
                "-vV", "-Vv", "--help=x", "--version=x", "--req",
                "r", "--req=r", "--name", "bob", "-v", "--bogus",
                "--", "-x", "", "help", "--assist", "-A", "--ver",
                "-W", "--need", "n", "posval", "--own", "--x",
                "xv", "--y", "--z", "zv", "leaf", "inner",
                "--help=help",
            ],
        ),
        "envlocsty" => (
            vec![
                vec![], vec!["go"], vec!["stop"], vec!["help"],
                vec!["help", "go"], vec!["help", "stop"],
                vec!["go", "deep"], vec!["help", "go", "deep"],
            ],
            vec![
                "--name", "bob", "--mode", "fast", "slow", "sl",
                "secret", "bogus", "--mode=fast", "--level", "5",
                "--token", "tok", "--csv", "x,y", "--csv=z",
                "--flag", "-v", "-vv", "--count", "--req", "r",
                "--req=r", "input.txt", "--help", "-h",
                "--version", "-V", "--bogus", "--x", "xv", "yv",
                "--z", "--", "-x", "",
            ],
        ),
        "deriveschema" => (
            vec![
                vec![], vec!["flat2"], vec!["optvec"],
                vec!["bools"], vec!["enumsub"],
                vec!["enumsub", "run"], vec!["enumsub", "r"],
                vec!["enumsub", "walk"], vec!["enumsub", "w"],
                vec!["envdef"], vec!["glob"], vec!["glob", "inner"],
                vec!["confsub"], vec!["confsub", "run"],
                vec!["help"], vec!["help", "flat2"],
                vec!["help", "optvec"], vec!["help", "enumsub"],
                vec!["help", "glob"], vec!["help", "confsub"],
            ],
            vec![
                "--alpha", "--beta", "bv", "gamma", "--tag",
                "t1", "t2", "--tag=t3", "--item", "i1", "i2",
                "--on", "--off", "--maybe", "yes", "no", "bogus",
                "-v", "-vv", "--verbose", "--color", "red", "r",
                "RED", "green", "g", "blue", "--opt", "--opt=yes",
                "--host", "h", "--port", "80", "0", "65536",
                "--config", "f.cfg", "--config=x", "--name",
                "bob", "--deep", "file.txt", "--x", "xv",
                "--speed", "s", "--pace", "p", "--help", "-h",
                "--version", "--bogus", "-x", "", "-", "--",
                "a", "b",
            ],
        ),
        "cluster" => (
            vec![
                vec![], vec!["build"], vec!["b"], vec!["bundle"],
                vec!["bun"], vec!["bui"], vec!["bund"], vec!["help"],
                vec!["help", "build"], vec!["help", "bundle"],
            ],
            vec![
                "-a", "-b", "-ab", "-ba", "-aboVAL", "-oVAL",
                "-o=VAL", "-ov", "-av", "-vvv", "-v", "--aaa",
                "--bbb", "--output", "out.txt", "--output=x",
                "--out", "--outp", "--outl", "--ol", "olv",
                "--pick", "-p", "-pVAL", "--pick=pv", "--verb",
                "--ver", "--verbose", "file.txt", "--help", "-h",
                "-ah", "-ha", "--version", "-V", "--bogus", "-x",
                "--", "-", "", "--=x", "-o", "build", "bundle",
                "-r", "--release", "--target", "tgt", "--all",
            ],
        ),
        "delimnum" => (
            vec![
                vec![], vec!["term"], vec!["help"],
                vec!["help", "term"],
            ],
            vec![
                "--pair", "p1", "p2", "p3", "--range", "r1",
                "r2", "r3", "r4", "--many", "a;b;c", "d", "e;f",
                "--csv", "x,y", "z", "a,,b", ",,", "--csv=",
                "--opt", "--opt=yes", "no", "--eq", "--eq=v",
                "--eq=", "first", "rest1", "rest2", "--vals",
                "v1", "v2", "END", "m1", "m2", ";", "tail",
                "--help", "-h", "--version", "--bogus", "-x",
                "--", "", "-", "--pair=p1",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["pick"], vec!["pick", "leaf"],
                vec!["help"], vec!["help", "pick"],
            ],
            vec![
                "--fast", "--slow", "--name", "bob", "--src",
                "s", "--dst", "d", "--a", "--b", "bv", "--c",
                "cv", "--color", "always", "auto", "never",
                "bogus", "--no-color", "--level", "1", "2",
                "--solo", "--aa", "--bb", "--w", "wv", "leaf",
                "--help", "-h", "--version", "--bogus", "--",
                "-x", "",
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
    if tree == "envlocsty" {
        env.push(("S17_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
        // env matrix: each var independently present/absent
        // with valid, empty, and invalid values
        let vars: &[(&str, &[&str])] = &[
            ("S17_NAME", &["envname", "", "x y"]),
            ("S17_MODE3", &["fast", "slow", "sl", "secret", "bogus", ""]),
            ("S17_LEVEL", &["7", "", "x y"]),
            ("S17_TOKEN", &["envtok", ""]),
            ("S17_CSV", &["a,b,c", "solo", "", "a,,b"]),
            ("S17_FLAG", &["true", "false", "1", "bogus", ""]),
            ("S17_COUNT", &["1", "3", "true", "bogus", ""]),
            ("S17_INPUT", &["envinput.txt", ""]),
            ("S17_X", &["envx", ""]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
            }
        }
    }
    if tree == "deriveschema" {
        let vars: &[(&str, &[&str])] = &[
            ("S17_OPT", &["envopt", ""]),
            ("S17_HOST", &["envhost", ""]),
            ("S17_PORT", &["8080", "0", "bogus", ""]),
            ("S17_CFG", &["envcfg", "", "x y"]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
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
        .env("S17_TREE", case.tree)
        .env("S17_MODE", "ref")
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
    let div_path = std::env::var("S17_DIV").unwrap_or_else(|_| "fuzz-r6-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["envlocsty"],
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
                let o = spawn(pr_bin, &case, &[("S17_LOCALE".into(), loc.into())]);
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
        "fa", "--tag", "--verbose", "help", "--bogus", "--offset", "-5",
        "--config", "x", "--fast", "--port", "8", "--color", "al",
        "flat2", "optvec", "--item", "--assist", "--out", "--output",
        "build", "bui", "--pair", "--csv", "--vals", "END", ";",
        "--solo", "--level", "enumsub", "glob", "confsub", "-a",
        "--alpha", "--on", "--off", "nested", "leaf", "custom",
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
    let argv0 = "demo".to_string();
    Case { tree, argv0, args, env }
}

fn main() {
    let mode = std::env::var("S17_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S17_MODE=run|dyn|locale clap-fuzz-r6 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261224);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

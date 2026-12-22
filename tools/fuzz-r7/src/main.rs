// Fuzz widening round 7 (Step 18 worker C): seeded
// differential harness, pirbaba-clap vs real clap 4.6.10.
// Tooling only, never shipped; no Python.
//
// Modes (env S18_MODE):
//   ref     parse/dynamic entry for the tree in S18_TREE
//           (argv passed verbatim, argv[0] included)
//   run     driver: seeded cases per tree, byte-compare
//           stdout/stderr/exit + matches dump vs the Pirbaba
//           binary given as argv[1]
//   dyn     driver: dynamic-completion (COMPLETE protocol)
//           cases vs the Pirbaba binary (all 7 trees)
//   locale  driver: helpsl sanity on the Pirbaba side only
//           (bn/banglish locale is a Pirbaba extension with
//           no upstream counterpart; English byte-compared
//           in `run` via the helpsl tree)
//
// Driver args: <pr-bin> [seed] [per-tree] [tree-filter]
// Divergence details are written to $S18_DIV (default
// fuzz-r7-div.txt in cwd), capped per tree.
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
// Round 7 families: helpsl, negdelim, termclear,
// aliasvis, envgroup, grpover, derive7. None of these
// combinations were covered by rounds 4/5/6 (see README).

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
    match std::env::var("S18_STYLE").as_deref() {
        Ok("auto") => ColorChoice::Auto,
        Ok("never") => ColorChoice::Never,
        _ => ColorChoice::Always,
    }
}

// helpsl: HelpShort/HelpLong custom actions (punctuation
// shorts) x styled/colour matrix x required/clusters/=x,
// auto help still present at root, disabled in a sub.
fn helpsl() -> Command {
    Command::new("demo").version("5.1").long_version("5.1-long")
        .about("Help short long app")
        .long_about("Help short long app, long form with words")
        .color(style_color()).styles(styled())
        .arg(Arg::new("assist").short('?').long("assist")
            .action(ArgAction::HelpShort).help("Assist short"))
        .arg(Arg::new("manual").short('!').long("manual")
            .action(ArgAction::HelpLong).help("Manual long"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("req").long("req").value_name("R")
            .required(true).help("Required one")
            .long_help("Required one, long form"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help("Name").long_help("Name, long form"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("plain").about("Plain sub")
            .long_about("Plain sub, long form")
            .arg(Arg::new("doc").long("doc")
                .action(ArgAction::HelpLong).help("Doc long"))
            .arg(Arg::new("x").long("x").value_name("X")
                .help("X").long_help("X, long form")))
        .subcommand(Command::new("noauto").about("No auto help")
            .disable_help_flag(true).disable_version_flag(true)
            .version("2.2").long_version("2.2-long")
            .arg(Arg::new("assist").short('?').long("assist")
                .action(ArgAction::HelpShort).help("Assist short"))
            .arg(Arg::new("need").long("need").value_name("N")
                .required(true).help("Need")))
}

// negdelim: command-level allow_negative_numbers x
// delimiter num_args raw-token counting x typed values.
// Arg-level false on offset is overridden by the command
// setting upstream; subcommands do not inherit it.
fn negdelim() -> Command {
    Command::new("demo").version("1.0").about("Neg delim app")
        .allow_negative_numbers(true)
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("offset").long("offset").value_name("N")
            .value_parser(clap::value_parser!(i64).range(-100..=100))
            .allow_negative_numbers(false).help("Offset"))
        .arg(Arg::new("ratio").long("ratio").value_name("R")
            .value_parser(clap::value_parser!(f64)).help("Ratio"))
        .arg(Arg::new("nums").long("nums").value_name("N")
            .value_delimiter(',').num_args(2..=3)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64)).help("Nums"))
        .arg(Arg::new("csv").long("csv").value_name("C")
            .value_delimiter(';').num_args(2)
            .action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64)).help("Csv"))
        .arg(Arg::new("items").value_name("ITEM").required(true)
            .num_args(1..).action(ArgAction::Append)
            .value_parser(clap::value_parser!(i64)).help("Items"))
        .arg(Arg::new("tail").value_name("TAIL").required(true)
            .help("Tail"))
        .subcommand(Command::new("off").about("Negatives off")
            .allow_negative_numbers(false)
            .arg(Arg::new("delta").long("delta").value_name("D")
                .value_parser(clap::value_parser!(i64)).help("Delta"))
            .arg(Arg::new("x").value_name("X")
                .value_parser(clap::value_parser!(i64)).help("X")))
        .subcommand(Command::new("on").about("Negatives on")
            .allow_negative_numbers(true)
            .arg(Arg::new("delta").long("delta").value_name("D")
                .value_parser(clap::value_parser!(i64)).help("Delta"))
            .arg(Arg::new("x").value_name("X")
                .value_parser(clap::value_parser!(i64)).help("X")))
}

// termclear: value_terminator cleared (None), replaced,
// and empty-string, x delimiter/num_args/interruption.
fn termclear() -> Command {
    Command::new("demo").version("1.0").about("Term clear app")
        .arg(Arg::new("flag").long("flag")
            .action(ArgAction::SetTrue).help("Flag"))
        .arg(Arg::new("vals").long("vals").value_name("V")
            .num_args(1..).action(ArgAction::Append)
            .value_terminator(";").value_terminator(None::<&str>)
            .help("Vals cleared"))
        .arg(Arg::new("vals2").long("vals2").value_name("V")
            .num_args(1..).action(ArgAction::Append)
            .value_terminator("END").value_terminator("STOP")
            .help("Vals replaced"))
        .arg(Arg::new("vals3").long("vals3").value_name("V")
            .num_args(1..).action(ArgAction::Append)
            .value_terminator("").help("Vals empty term"))
        .arg(Arg::new("pair").long("pair").value_name("P")
            .num_args(2).value_delimiter(',')
            .action(ArgAction::Append)
            .value_terminator("END").help("Pair"))
        .arg(Arg::new("multi").value_name("MULTI")
            .num_args(1..).action(ArgAction::Append)
            .required(true).value_terminator(";").help("Multi"))
        .arg(Arg::new("tail").value_name("TAIL")
            .required(true).help("Tail"))
        .subcommand(Command::new("sub").about("Term sub")
            .arg(Arg::new("a").long("a").value_name("A")
                .num_args(1..).action(ArgAction::Append)
                .value_terminator(";").value_terminator(None::<&str>)
                .help("A cleared"))
            .arg(Arg::new("b").value_name("B").num_args(1..)
                .action(ArgAction::Append).required(true)
                .value_terminator("END").help("B"))
            .arg(Arg::new("tail").value_name("TAIL")
                .required(true).help("Tail")))
}

// aliasvis: visible/hidden long+short arg aliases,
// possible-value visible/hidden aliases, visible/hidden
// subcommand aliases, styled alias spec, infer_long_args.
fn aliasvis() -> Command {
    Command::new("demo").version("1.0").about("Alias app")
        .infer_long_args(true)
        .color(style_color()).styles(styled())
        .arg(Arg::new("out").short('o').long("output")
            .value_name("OUT").visible_alias("out").alias("o2")
            .visible_short_alias('O').short_alias('0')
            .help("Output"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).visible_alias("verb")
            .help("Verbose"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser([
                PossibleValue::new("fast").help("Fast mode")
                    .alias("f"),
                PossibleValue::new("slow").help("Slow mode")
                    .alias("s"),
                PossibleValue::new("secret").help("Secret mode")
                    .hide(true).alias("sec"),
            ])
            .help("Mode"))
        .arg(Arg::new("file").value_name("FILE").help("File"))
        .subcommand(Command::new("build").about("Build it")
            .visible_alias("b").alias("bd")
            .arg(Arg::new("release").short('r').long("release")
                .action(ArgAction::SetTrue).visible_alias("rel")
                .help("Release"))
            .arg(Arg::new("target").long("target")
                .value_name("T").help("Target")))
        .subcommand(Command::new("bundle").about("Bundle it")
            .visible_alias("bun")
            .arg(Arg::new("all").short('a').long("all")
                .action(ArgAction::SetTrue).help("All")))
        .subcommand(Command::new("ghost").about("Ghost sub")
            .hide(true).visible_alias("g")
            .arg(Arg::new("x").long("x").value_name("X")
                .help("X")))
}

// envgroup: env x required/multiple/conflicting/requiring
// groups, exclusive + env, default_value_if on env flag.
fn envgroup() -> Command {
    Command::new("demo").version("1.0").about("Env group app")
        .arg(Arg::new("fast").long("fast")
            .action(ArgAction::SetTrue).env("S18_FAST")
            .help("Fast"))
        .arg(Arg::new("slow").long("slow")
            .action(ArgAction::SetTrue).env("S18_SLOW")
            .help("Slow"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .env("S18_NAME").help("Name"))
        .arg(Arg::new("src").long("src").value_name("SRC")
            .env("S18_SRC").help("Src"))
        .arg(Arg::new("level").long("level").value_name("N")
            .default_value("1")
            .default_value_if("fast", "true", "9").help("Level"))
        .arg(Arg::new("solo").long("solo").exclusive(true)
            .action(ArgAction::SetTrue).env("S18_SOLO")
            .help("Solo"))
        .group(ArgGroup::new("mode").args(["fast", "slow"])
            .required(true).multiple(false))
        .group(ArgGroup::new("extra").args(["name"])
            .conflicts_with("mode").requires("src"))
        .subcommand(Command::new("pick").about("Pick one")
            .arg(Arg::new("aa").long("aa")
                .action(ArgAction::SetTrue).env("S18_AA")
                .help("Aa"))
            .arg(Arg::new("bb").long("bb")
                .action(ArgAction::SetTrue).env("S18_BB")
                .help("Bb"))
            .arg(Arg::new("cc").long("cc")
                .action(ArgAction::SetTrue).requires("pickg")
                .help("Cc"))
            .group(ArgGroup::new("pickg").args(["aa", "bb"])
                .required(true).multiple(false)))
}

// grpover: groups x overrides_with x command-level
// args_override_self (propagates to subcommand) x repeat
// Set / exclusive / group conflicts.
fn grpover() -> Command {
    Command::new("demo").version("1.0").about("Group override app")
        .args_override_self(true)
        .arg(Arg::new("fast").long("fast")
            .action(ArgAction::SetTrue).overrides_with("slow")
            .help("Fast"))
        .arg(Arg::new("slow").long("slow")
            .action(ArgAction::SetTrue).overrides_with("fast")
            .help("Slow"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help("Name"))
        .arg(Arg::new("color").long("color").value_name("WHEN")
            .value_parser(["always", "auto", "never"])
            .overrides_with("no-color").help("Color"))
        .arg(Arg::new("no-color").long("no-color")
            .action(ArgAction::SetTrue).overrides_with("color")
            .help("No color"))
        .arg(Arg::new("verbose").short('v').long("verbose")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("solo").long("solo").exclusive(true)
            .action(ArgAction::SetTrue).help("Solo"))
        .group(ArgGroup::new("mode").args(["fast", "slow"])
            .multiple(false))
        .group(ArgGroup::new("extra").args(["name"])
            .conflicts_with("mode"))
        .subcommand(Command::new("leaf").about("Leaf")
            .arg(Arg::new("aa").long("aa")
                .action(ArgAction::SetTrue).overrides_with("bb")
                .help("Aa"))
            .arg(Arg::new("bb").long("bb")
                .action(ArgAction::SetTrue).overrides_with("aa")
                .help("Bb"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .group(ArgGroup::new("pickg").args(["aa", "bb"])
                .required(true).multiple(false)))
}

// derive7: derive-schema shapes not in round 6 --
// #[group(required, multiple=false)] inside a struct,
// Option<Option<T>>, Vec<ValueEnum> kebab + visible
// alias, flatten global + env, arg_required_else_help
// with subcommands, rename_all kebab fields. Implicit
// PascalCase group per subcommand as clap_derive emits.
fn derive7() -> Command {
    Command::new("demo").version("1.2.3").about("Derive app 7")
        .subcommand(Command::new("grp").about("Group derive")
            .arg(Arg::new("alpha").long("alpha")
                .action(ArgAction::SetTrue).help("Alpha"))
            .arg(Arg::new("beta").long("beta").value_name("B")
                .help("Beta"))
            .arg(Arg::new("gamma").long("gamma").value_name("G")
                .required_unless_present("choice").help("Gamma"))
            .group(ArgGroup::new("choice").args(["alpha", "beta"])
                .required(true).multiple(false))
            .group(ArgGroup::new("Grp")
                .args(["alpha", "beta", "gamma"]).multiple(true)))
        .subcommand(Command::new("optopt").about("Option option")
            .arg(Arg::new("opt").long("opt").value_name("O")
                .num_args(0..=1).default_missing_value("yes")
                .help("Opt"))
            .arg(Arg::new("kind").long("kind").value_name("K")
                .num_args(1..).action(ArgAction::Append)
                .value_parser([
                    PossibleValue::new("dry-run").help("Dry run")
                        .alias("dr"),
                    PossibleValue::new("wet-run").help("Wet run"),
                    PossibleValue::new("hidden-one").hide(true),
                ])
                .help("Kind"))
            .arg(Arg::new("tag").long("tag").value_name("TAG")
                .num_args(0..).action(ArgAction::Append)
                .help("Tag"))
            .group(ArgGroup::new("Optopt")
                .args(["opt", "kind", "tag"]).multiple(true)))
        .subcommand(Command::new("flatglob").about("Flatten global")
            .arg(Arg::new("config").long("config")
                .value_name("FILE").env("S18_CFG")
                .default_value("cfg").global(true).help("Config"))
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .group(ArgGroup::new("Flatglob")
                .args(["config", "name"]).multiple(true))
            .subcommand(Command::new("inner").about("Inner")
                .arg(Arg::new("deep").long("deep")
                    .action(ArgAction::SetTrue).help("Deep"))))
        .subcommand(Command::new("argeh").about("Arg else help")
            .arg_required_else_help(true)
            .arg(Arg::new("name").long("name").value_name("NAME")
                .help("Name"))
            .group(ArgGroup::new("Argeh").args(["name"])
                .multiple(true))
            .subcommand(Command::new("leaf").about("Leaf")
                .arg(Arg::new("x").long("x").value_name("X")
                    .help("X"))))
        .subcommand(Command::new("renamed").about("Renamed fields")
            .arg(Arg::new("dry_run").long("dry-run")
                .action(ArgAction::SetTrue).help("Dry run"))
            .arg(Arg::new("max_count").long("max-count")
                .value_name("MAX_COUNT")
                .value_parser(clap::value_parser!(u64).range(1..=10))
                .help("Max count"))
            .arg(Arg::new("file_name").value_name("FILE_NAME")
                .help("File name"))
            .group(ArgGroup::new("Renamed")
                .args(["dry_run", "max_count", "file_name"])
                .multiple(true)))
}

const TREES: &[&str] = &[
    "helpsl", "negdelim", "termclear", "aliasvis",
    "envgroup", "grpover", "derive7",
];

fn tree(name: &str) -> Command {
    match name {
        "helpsl" => helpsl(),
        "negdelim" => negdelim(),
        "termclear" => termclear(),
        "aliasvis" => aliasvis(),
        "envgroup" => envgroup(),
        "grpover" => grpover(),
        _ => derive7(),
    }
}
fn ref_main() -> i32 {
    if std::env::var("S18_PANIC").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let name = std::env::var("S18_TREE").unwrap_or_else(|_| "helpsl".into());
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
        "helpsl" => (
            vec![
                vec![], vec!["plain"], vec!["noauto"],
                vec!["help"], vec!["help", "plain"],
                vec!["help", "noauto"], vec!["help", "help"],
            ],
            vec![
                "--assist", "-?", "--manual", "-!", "-h",
                "--help", "-V", "--version", "-v", "-vv",
                "-v?", "-?v", "-v!", "-hv", "-vh",
                "--assist=x", "--manual=x", "--help=x",
                "--req", "r", "--req=r", "--name", "bob",
                "posval", "--doc", "--x", "xv", "--need", "n",
                "--bogus", "-x", "--", "", "plain", "noauto",
            ],
        ),
        "negdelim" => (
            vec![
                vec![], vec!["off"], vec!["on"],
                vec!["help"], vec!["help", "off"],
                vec!["help", "on"],
            ],
            vec![
                "-5", "-0.5", "--", "-", "--offset", "-42",
                "--offset=-7", "101", "--ratio", "-2.5",
                "--nums", "1,-2", "-3,-4,-5", "1,2,3,4",
                "x,y", "--csv", "1;-2", "-3;-4;-5", "a",
                "b", "tail", "-v", "-vv", "--help", "-h",
                "--version", "--bogus", "-x", "",
                "--delta", "-9", "5", "-1", "-2", "0",
                "--nums=-1,-2", "--csv=-1;-2",
            ],
        ),
        "termclear" => (
            vec![
                vec![], vec!["sub"], vec!["help"],
                vec!["help", "sub"],
            ],
            vec![
                "--flag", "--vals", "v1", "v2", ";", "END",
                "STOP", "", "--vals2", "--vals3", "--pair",
                "p1,p2", "p3", "m1", "m2", "tail", "--a",
                "--b", "--help", "-h", "--version",
                "--bogus", "-x", "--", "-", "a", "b",
                "--vals=v1", "--pair=p1,p2",
            ],
        ),
        "aliasvis" => (
            vec![
                vec![], vec!["build"], vec!["b"], vec!["bd"],
                vec!["bundle"], vec!["bun"], vec!["ghost"],
                vec!["g"], vec!["help"], vec!["help", "build"],
                vec!["help", "bundle"], vec!["help", "ghost"],
            ],
            vec![
                "-o", "out.txt", "-oVAL", "-O", "-OVAL",
                "-0", "-0VAL", "--output", "--output=x",
                "--out", "--out=x", "--o2", "--ou", "--o",
                "-v", "-vv", "--verbose", "--verb", "--ver",
                "--mode", "fast", "f", "slow", "s", "secret",
                "sec", "bogus", "--mode=fast", "--mode=f",
                "file.txt", "--help", "-h", "--version",
                "-V", "--bogus", "-x", "--", "-", "",
                "-r", "--release", "--rel", "--target",
                "tgt", "-a", "--all", "--x", "xv", "build",
            ],
        ),
        "envgroup" => (
            vec![
                vec![], vec!["pick"], vec!["help"],
                vec!["help", "pick"],
            ],
            vec![
                "--fast", "--slow", "--name", "bob",
                "--src", "s", "--level", "1", "2",
                "--solo", "--aa", "--bb", "--cc",
                "--help", "-h", "--version", "--bogus",
                "--", "-x", "",
            ],
        ),
        "grpover" => (
            vec![
                vec![], vec!["leaf"], vec!["help"],
                vec!["help", "leaf"],
            ],
            vec![
                "--fast", "--slow", "--name", "bob",
                "--name=amy", "--color", "always", "auto",
                "never", "bogus", "--no-color", "-v",
                "-vv", "--verbose", "--solo", "--aa",
                "--bb", "--help", "-h", "--version",
                "--bogus", "--", "-x", "",
            ],
        ),
        _ => (
            vec![
                vec![], vec!["grp"], vec!["optopt"],
                vec!["flatglob"], vec!["flatglob", "inner"],
                vec!["argeh"], vec!["argeh", "leaf"],
                vec!["renamed"], vec!["help"],
                vec!["help", "grp"], vec!["help", "optopt"],
                vec!["help", "flatglob"],
                vec!["help", "argeh"],
                vec!["help", "renamed"],
            ],
            vec![
                "--alpha", "--beta", "bv", "--gamma", "gv",
                "--opt", "--opt=yes", "no", "--kind",
                "dry-run", "dr", "wet-run", "hidden-one",
                "bogus", "--tag", "t1", "t2", "--config",
                "f.cfg", "--config=x", "--name", "bob",
                "--deep", "--x", "xv", "leaf", "--dry-run",
                "--max-count", "1", "10", "0", "11",
                "file.txt", "--help", "-h", "--version",
                "--bogus", "-x", "", "-", "--", "a",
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
    if tree == "helpsl" || tree == "aliasvis" {
        env.push(("S18_STYLE".into(), rng.pick(&["always", "auto", "never"]).to_string()));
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
    if tree == "envgroup" {
        let vars: &[(&str, &[&str])] = &[
            ("S18_FAST", &["true", "false", "1", "bogus", ""]),
            ("S18_SLOW", &["true", "false", "bogus", ""]),
            ("S18_NAME", &["envname", "", "x y"]),
            ("S18_SRC", &["envsrc", ""]),
            ("S18_SOLO", &["true", "false", "bogus", ""]),
            ("S18_AA", &["true", "false", "bogus", ""]),
            ("S18_BB", &["true", "false", "bogus", ""]),
        ];
        for (k, vals) in vars {
            if rng.below(3) == 0 {
                env.push((k.to_string(), rng.pick(vals).to_string()));
            }
        }
    }
    if tree == "derive7" && rng.below(3) == 0 {
        env.push(("S18_CFG".into(), rng.pick(&["envcfg", "", "x y"]).to_string()));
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
        .env("S18_TREE", case.tree)
        .env("S18_MODE", "ref")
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
    let div_path = std::env::var("S18_DIV").unwrap_or_else(|_| "fuzz-r7-div.txt".into());
    let mut div = std::fs::File::create(&div_path).expect("div file");
    let mut grand_exact = 0usize;
    let mut grand_total = 0usize;
    let trees: Vec<&str> = match mode {
        "locale" => vec!["helpsl"],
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
                let o = spawn(pr_bin, &case, &[("S18_LOCALE".into(), loc.into())]);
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
        "--config", "x", "--fast", "--color", "al", "--assist",
        "--manual", "-?", "--out", "--output", "--verb", "build",
        "bui", "bun", "ghost", "--pair", "--csv", "--vals", "END",
        ";", "--solo", "--level", "--alpha", "--kind", "dry-run",
        "grp", "optopt", "flatglob", "argeh", "renamed", "leaf",
        "--name", "--src", "--aa", "--dry-run", "--max-count",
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
    let mode = std::env::var("S18_MODE").unwrap_or_else(|_| "run".into());
    if mode == "ref" {
        std::process::exit(ref_main());
    }
    let argv: Vec<String> = std::env::args().collect();
    let pr_bin = argv.get(1).cloned().unwrap_or_else(|| {
        eprintln!("usage: S18_MODE=run|dyn|locale clap-fuzz-r7 <pr-bin> [seed] [per-tree] [tree]");
        std::process::exit(64);
    });
    let seed: u64 = argv.get(2).and_then(|v| v.parse().ok()).unwrap_or(20261225);
    let per_tree: usize = argv.get(3).and_then(|v| v.parse().ok()).unwrap_or(600);
    let filter = argv.get(4).map(|v| v.as_str());
    std::process::exit(run_driver(&mode, &pr_bin, seed, per_tree, filter));
}

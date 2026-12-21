// Real-clap reference for the pirbaba-clap diff harness.
// Usage: clap-diff-ref <tree> <output>
// Trees: demo headings groups override styled
// Outputs: help longhelp man version err
//          bash zsh fish elvish powershell        (fresh generate)
//          bash-after zsh-after fish-after
//          elvish-after powershell-after          (help rendered first)
use clap::builder::{PossibleValue, PossibleValuesParser, Styles};
use clap::{Arg, ArgAction, ArgGroup, ColorChoice, Command, ValueHint};
use clap_complete::aot::{generate, Bash, Elvish, Fish, PowerShell, Zsh};
use clap_complete::engine::{
    ArgValueCandidates, ArgValueCompleter, CompletionCandidate, PathCompleter,
    SubcommandCandidates, ValueCompleter,
};
use std::ffi::OsStr;
use std::io::Write;

fn demo() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Demo app")
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(ArgAction::Count)
                .help("Verbose output"),
        )
        .arg(
            Arg::new("color")
                .long("color")
                .value_name("WHEN")
                .value_parser(PossibleValuesParser::new([
                    PossibleValue::new("auto").help("Auto detect"),
                    PossibleValue::new("always").help("Always colour"),
                    PossibleValue::new("never"),
                    PossibleValue::new("secret").hide(true),
                ]))
                .help("Colour mode"),
        )
        .arg(
            Arg::new("config")
                .long("config")
                .value_name("FILE")
                .value_hint(ValueHint::FilePath)
                .help("Config file"),
        )
        .arg(
            Arg::new("output")
                .long("output")
                .value_name("DIR")
                .value_hint(ValueHint::DirPath)
                .help("Output dir"),
        )
        .arg(
            Arg::new("tags")
                .long("tags")
                .value_name("TAG")
                .value_delimiter(',')
                .value_parser(PossibleValuesParser::new(["red", "green", "blue"]))
                .help("Tags"),
        )
        .arg(
            Arg::new("input")
                .value_name("INPUT")
                .value_hint(ValueHint::AnyPath)
                .help("Input path"),
        )
        .subcommand(
            Command::new("add")
                .about("Add things")
                .visible_alias("a")
                .alias("ad")
                .arg(
                    Arg::new("force")
                        .short('f')
                        .long("force")
                        .action(ArgAction::SetTrue)
                        .help("Force it"),
                )
                .arg(Arg::new("name").value_name("NAME").help("Thing name")),
        )
        .subcommand(
            Command::new("remote")
                .about("Manage remotes")
                .subcommand(Command::new("add").about("Add a remote"))
                .subcommand(Command::new("list").about("List remotes").visible_alias("ls")),
        )
}

fn headings() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .long_version("1.2.3-long")
        .author("Pirbaba contributors")
        .about("Headings app")
        .after_help("Extra info here")
        .arg(
            Arg::new("plain")
                .long("plain")
                .action(ArgAction::SetTrue)
                .help("Plain flag"),
        )
        .arg(
            Arg::new("host")
                .long("host")
                .value_name("HOST")
                .help_heading("Network Options")
                .help("Host to connect to"),
        )
        .arg(
            Arg::new("mode")
                .long("mode")
                .value_name("MODE")
                .help_heading("Network Options")
                .env("DEMO_MODE")
                .value_parser(PossibleValuesParser::new([
                    PossibleValue::new("fast").help("Go fast"),
                    PossibleValue::new("slow"),
                ]))
                .help("Run mode"),
        )
        .arg(
            Arg::new("input")
                .value_name("INPUT")
                .help_heading("Files")
                .help("Input file"),
        )
        .subcommand(Command::new("run").about("Run it"))
}

fn groups() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Groups app")
        .subcommand_value_name("VERB")
        .subcommand_help_heading("Verbs")
        .subcommand_required(true)
        .arg(
            Arg::new("count")
                .short('c')
                .long("count")
                .action(ArgAction::Count)
                .help("Count"),
        )
        .arg(
            Arg::new("xonly")
                .short('x')
                .action(ArgAction::SetTrue)
                .help("Short only"),
        )
        .arg(
            Arg::new("multi")
                .long("multi")
                .value_name("VAL")
                .num_args(1..)
                .help("Multi values"),
        )
        .arg(
            Arg::new("fast")
                .long("fast")
                .action(ArgAction::SetTrue)
                .help("Fast mode"),
        )
        .arg(
            Arg::new("slow")
                .short('s')
                .action(ArgAction::SetTrue)
                .help("Slow mode"),
        )
        .arg(
            Arg::new("req")
                .long("req")
                .value_name("REQ")
                .help("Required thing"),
        )
        .arg(Arg::new("src").value_name("SRC").help("Source"))
        .arg(Arg::new("dst").value_name("DST").help("Destination"))
        .group(
            ArgGroup::new("mode")
                .args(["fast", "slow"])
                .required(true),
        )
        .group(ArgGroup::new("pair").args(["req", "src"]).required(true))
        .subcommand(Command::new("go").about("Go now"))
}

fn override_tree() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Override app")
        .override_usage("demo [OPTIONS] <FILE>\ndemo --special <FILE>\nother-form --x")
        .arg(
            Arg::new("special")
                .long("special")
                .action(ArgAction::SetTrue)
                .help("Special mode"),
        )
        .arg(Arg::new("file").value_name("FILE").help("The file"))
}

fn styled() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Styled app")
        .color(ColorChoice::Always)
        .styles(Styles::styled())
        .arg(
            Arg::new("host")
                .long("host")
                .value_name("HOST")
                .help_heading("Network Options")
                .help("Host"),
        )
        .arg(
            Arg::new("port")
                .long("port")
                .value_name("PORT")
                .help_heading("Network Options")
                .help("Port"),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .value_name("FMT")
                .help_heading("Output Options")
                .help("Format"),
        )
        .arg(
            Arg::new("quiet")
                .short('q')
                .long("quiet")
                .action(ArgAction::SetTrue)
                .help_heading("Output Options")
                .help("Quiet"),
        )
        .subcommand(Command::new("add").about("Add things"))
}

// Dynamic-completion edge tree (not in the static output loop):
// multi-value possible values, short value arg, allow_hyphen,
// hidden arg/subcommand, display_order, positional possible
// values (fixed + variadic), global arg, require_equals.
fn dyn_tree() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Dyn app")
        .arg(
            Arg::new("multi")
                .long("multi")
                .value_name("M")
                .num_args(1..)
                .value_parser(PossibleValuesParser::new([
                    PossibleValue::new("aa").help("A: one\\path\nsecond line"),
                    PossibleValue::new("bb"),
                    PossibleValue::new("cc"),
                ]))
                .help("Multi"),
        )
        .arg(
            Arg::new("opt")
                .short('o')
                .long("opt")
                .value_name("O")
                .value_parser(PossibleValuesParser::new(["x", "y"]))
                .help("Opt"),
        )
        .arg(
            Arg::new("hyphen")
                .long("hyphen")
                .value_name("H")
                .allow_hyphen_values(true)
                .value_parser(PossibleValuesParser::new(["-a", "-b", "plain"]))
                .help("Hyphen"),
        )
        .arg(
            Arg::new("hidden-opt")
                .long("hidden-opt")
                .action(ArgAction::SetTrue)
                .hide(true)
                .help("Hidden"),
        )
        .arg(
            Arg::new("zeta")
                .long("zeta")
                .action(ArgAction::SetTrue)
                .display_order(2)
                .help("Zeta"),
        )
        .arg(
            Arg::new("alpha")
                .long("alpha")
                .action(ArgAction::SetTrue)
                .display_order(1)
                .visible_alias("aardvark")
                .alias("hidden-alpha")
                .help("Alpha"),
        )
        .arg(
            Arg::new("global")
                .long("global")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Global"),
        )
        .arg(
            Arg::new("eq")
                .long("eq")
                .value_name("E")
                .require_equals(true)
                .value_parser(PossibleValuesParser::new(["p", "q"]))
                .help("Eq"),
        )
        .arg(
            Arg::new("exe")
                .long("exe")
                .value_name("EXE")
                .value_hint(ValueHint::ExecutablePath)
                .help("Exe"),
        )
        .arg(
            Arg::new("dir")
                .long("dir")
                .value_name("DIR")
                .value_hint(ValueHint::DirPath)
                .help("Dir"),
        )
        .arg(
            Arg::new("choice")
                .value_name("CHOICE")
                .value_parser(PossibleValuesParser::new(["red", "green"]))
                .help("Choice"),
        )
        .arg(
            Arg::new("rest")
                .value_name("REST")
                .num_args(0..)
                .value_parser(PossibleValuesParser::new(["one", "two"]))
                .help("Rest"),
        )
        .subcommand(Command::new("vis").about("Vis").display_order(2))
        .subcommand(Command::new("aaa").about("Aaa").display_order(1))
        .subcommand(Command::new("secret-sub").about("Secret").hide(true))
        .subcommand(
            Command::new("plain").about("Plain").visible_alias("zzz").visible_alias("aaa-alias").arg(
                Arg::new("flag")
                    .long("flag")
                    .action(ArgAction::SetTrue)
                    .help("Flag"),
            ),
        )
}

struct PairCompleter;
impl ValueCompleter for PairCompleter {
    fn complete(&self, _current: &OsStr) -> Vec<CompletionCandidate> {
        vec![CompletionCandidate::new("first-value")]
    }
    fn complete_at(&self, arg_index: usize, _current: &OsStr) -> Vec<CompletionCandidate> {
        if arg_index == 0 {
            vec![
                CompletionCandidate::new("first-value").help(Some("First".into())),
                CompletionCandidate::new("shared"),
            ]
        } else {
            vec![
                CompletionCandidate::new("second-value"),
                CompletionCandidate::new("shared"),
            ]
        }
    }
}

// Step 6 tree: visible/hidden short aliases, display_order 0
// and ties, next_display_order reseed, num_args exact/min
// invocation rendering, static candidates, lazy completer,
// PathCompleter filter, external subcommand candidates.
fn step6_tree() -> Command {
    let mut cmd = Command::new("demo")
        .version("1.2.3")
        .about("Step6 app")
        .allow_external_subcommands(true)
        .add(SubcommandCandidates::new(|| {
            vec![
                CompletionCandidate::new("ext-one").help(Some("External one".into())),
                CompletionCandidate::new("run"),
                CompletionCandidate::new("ext-two"),
            ]
        }))
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(ArgAction::Count)
                .visible_short_alias('W')
                .short_alias('x')
                .display_order(0)
                .help("Verbose output"),
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .visible_alias("out")
                .visible_short_alias('O')
                .short_alias('p')
                .value_name("FILE")
                .help("Output file"),
        )
        .arg(
            Arg::new("pair")
                .long("pair")
                .value_name("PAIR")
                .num_args(2)
                .help("Pair values"),
        )
        .arg(
            Arg::new("many")
                .long("many")
                .value_name("MANY")
                .num_args(3..)
                .help("Many values"),
        )
        .arg(
            Arg::new("mode")
                .long("mode")
                .value_name("MODE")
                .add(ArgValueCandidates::new(|| {
                    vec![
                        CompletionCandidate::new("fast").help(Some("Go fast".into())),
                        CompletionCandidate::new("slow"),
                        CompletionCandidate::new("shared"),
                        CompletionCandidate::new("shared"),
                    ]
                }))
                .help("Mode"),
        )
        .arg(
            Arg::new("pick")
                .long("pick")
                .value_name("PICK")
                .num_args(2)
                .add(ArgValueCompleter::new(PairCompleter))
                .help("Pick two"),
        )
        .arg(
            Arg::new("file")
                .long("file")
                .value_name("FILE")
                .add(ArgValueCompleter::new(PathCompleter::any().filter(|p| {
                    p.is_dir()
                        || p.extension().map(|e| e == "prr").unwrap_or(false)
                })))
                .help("Source file"),
        );
    cmd = cmd.next_display_order(10);
    cmd = cmd
        .arg(
            Arg::new("late")
                .long("late")
                .action(ArgAction::SetTrue)
                .help("Late flag"),
        )
        .subcommand(Command::new("run").about("Run it").display_order(0))
        .subcommand(Command::new("aaa").about("Aaa"));
    cmd
}

fn tree(name: &str) -> Command {
    match name {
        "demo" => demo(),
        "dyn" => dyn_tree(),
        "headings" => headings(),
        "groups" => groups(),
        "override" => override_tree(),
        "styled" => styled(),
        "step6" => step6_tree(),
        _ => panic!("unknown tree {name}"),
    }
}

fn main() {
    // Dynamic completion (clap_complete unstable-dynamic): upstream
    // entry point first in main, explicit bin/completer so the
    // registration bytes are deterministic. Tree is selected by
    // CLAP_DIFF_TREE (harness-only); CLAP_DIFF_BIN /
    // CLAP_DIFF_COMPLETER override the fixed bin/completer (used
    // for the shell-quoting registration cases).
    let dyn_tree = std::env::var("CLAP_DIFF_TREE").unwrap_or_else(|_| "demo".to_string());
    let completer =
        std::env::var("CLAP_DIFF_COMPLETER").unwrap_or_else(|_| "/opt/demo-bin/demo".to_string());
    let bin = std::env::var("CLAP_DIFF_BIN").unwrap_or_else(|_| "demo".to_string());
    clap_complete::CompleteEnv::with_factory(move || tree(&dyn_tree))
        .bin(bin)
        .completer(completer)
        .complete();
    let args: Vec<String> = std::env::args().collect();
    let mut cmd = tree(&args[1]);
    let out = std::io::stdout();
    let mut w = out.lock();
    match args[2].as_str() {
        "help" => {
            if args[1] == "styled" {
                write!(w, "{}", cmd.render_help().ansi()).unwrap();
            } else {
                cmd.write_help(&mut w).unwrap();
            }
        }
        "longhelp" => {
            if args[1] == "styled" {
                write!(w, "{}", cmd.render_long_help().ansi()).unwrap();
            } else {
                cmd.write_long_help(&mut w).unwrap();
            }
        }
        "man" => {
            let man = clap_mangen::Man::new(cmd);
            man.render(&mut w).unwrap();
        }
        "version" => {
            writeln!(w, "{}", cmd.render_version()).unwrap();
        }
        "err" => {
            let e = cmd
                .try_get_matches_from_mut(["demo", "--nope"])
                .unwrap_err();
            if args[1] == "styled" {
                write!(w, "{}", e.render().ansi()).unwrap();
            } else {
                write!(w, "{}", e.render()).unwrap();
            }
            std::process::exit(e.exit_code());
        }
        shell => {
            let (shell, after) = match shell.strip_suffix("-after") {
                Some(s) => (s, true),
                None => (shell, false),
            };
            if after {
                let mut sink = Vec::new();
                cmd.write_help(&mut sink).unwrap();
            }
            match shell {
                "bash" => generate(Bash, &mut cmd, "demo", &mut w),
                "zsh" => generate(Zsh, &mut cmd, "demo", &mut w),
                "fish" => generate(Fish, &mut cmd, "demo", &mut w),
                "elvish" => generate(Elvish, &mut cmd, "demo", &mut w),
                "powershell" => generate(PowerShell, &mut cmd, "demo", &mut w),
                _ => panic!("unknown output {shell}"),
            }
        }
    }
}

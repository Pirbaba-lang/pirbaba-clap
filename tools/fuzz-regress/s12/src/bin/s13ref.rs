// Step 13 worker E reference: real clap 4.6.10 (+ clap_complete
// unstable-dynamic, clap_mangen, clap derive).
// Env: S13_TREE, S13_MODE (dyn|parse|static), S13_BIN, S13_COMP.
use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, CommandFactory, ValueHint};
use clap_complete::engine::{
    ArgValueCandidates, ArgValueCompleter, CompletionCandidate, PathCompleter,
    SubcommandCandidates, ValueCompleter,
};
use std::ffi::OsStr;
use std::io::Write;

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
        let src = match m.value_source(id) {
            Some(clap::parser::ValueSource::CommandLine) => "cli",
            Some(clap::parser::ValueSource::EnvVariable) => "env",
            Some(clap::parser::ValueSource::DefaultValue) => "default",
            _ => "none",
        };
        let idx = match m.index_of(id) {
            Some(i) => i.to_string(),
            None => "none".to_string(),
        };
        let vals: Vec<String> = m
            .get_raw(id)
            .map(|it| it.map(|v| format!("\"{}\"", esc(&v.to_string_lossy()))).collect())
            .unwrap_or_default();
        let occ: Vec<String> = m
            .get_raw_occurrences(id)
            .map(|it| {
                it.map(|o| {
                    let inner: Vec<String> =
                        o.map(|v| format!("\"{}\"", esc(&v.to_string_lossy()))).collect();
                    format!("[{}]", inner.join(","))
                })
                .collect()
            })
            .unwrap_or_default();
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

// ---------- custom completers (mirrored in pr13/main.prr) ----------

struct PickCompleter;
impl ValueCompleter for PickCompleter {
    fn complete(&self, _current: &OsStr) -> Vec<CompletionCandidate> {
        vec![CompletionCandidate::new("pick-default")]
    }
    fn complete_at(&self, arg_index: usize, _current: &OsStr) -> Vec<CompletionCandidate> {
        match arg_index {
            0 => vec![
                CompletionCandidate::new("first").help(Some("First pick".into())),
                CompletionCandidate::new("shared"),
                CompletionCandidate::new("hid-pick").hide(true),
                CompletionCandidate::new("tagged")
                    .tag(Some("Group A".into()))
                    .display_order(Some(5)),
                CompletionCandidate::new("plain"),
            ],
            1 => vec![
                CompletionCandidate::new("second"),
                CompletionCandidate::new("shared"),
                CompletionCandidate::new("first"),
            ],
            _ => vec![CompletionCandidate::new("third")],
        }
    }
}

struct EchoCompleter;
impl ValueCompleter for EchoCompleter {
    fn complete(&self, current: &OsStr) -> Vec<CompletionCandidate> {
        let cur = current.to_string_lossy().into_owned();
        let derived = if cur.is_empty() {
            "empty-cur".to_string()
        } else {
            format!("{cur}-x")
        };
        vec![
            CompletionCandidate::new(derived),
            CompletionCandidate::new("static-echo"),
            CompletionCandidate::new(cur),
        ]
    }
}

struct PrefixCompleter;
impl ValueCompleter for PrefixCompleter {
    fn complete(&self, _current: &OsStr) -> Vec<CompletionCandidate> {
        vec![
            CompletionCandidate::new("one").add_prefix("pre-"),
            CompletionCandidate::new("two").help(Some("Second".into())).add_prefix("pre-"),
        ]
    }
}
struct FixedCompleter(&'static [&'static str]);
impl ValueCompleter for FixedCompleter {
    fn complete(&self, _current: &OsStr) -> Vec<CompletionCandidate> {
        self.0.iter().map(|v| CompletionCandidate::new(*v)).collect()
    }
}

fn cand(v: &str) -> CompletionCandidate {
    CompletionCandidate::new(v)
}

// ---------- dynamic trees ----------

fn dyn2() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Dyn2 app")
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(ArgAction::Count)
                .visible_short_alias('W')
                .short_alias('x')
                .help("Verbose"),
        )
        .arg(
            Arg::new("mode")
                .long("mode")
                .value_name("MODE")
                .add(ArgValueCandidates::new(|| {
                    vec![
                        cand("fast").help(Some("Go fast".into()))
                            .tag(Some("Speed".into())).display_order(Some(2)),
                        cand("slow").tag(Some("Speed".into())).display_order(Some(1)),
                        cand("shared"),
                        cand("shared"),
                        cand("hid-mode").hide(true),
                        cand("alpha").id(Some("same".into())),
                        cand("alpine").id(Some("same".into())),
                        cand("beta").tag(Some("Other".into())),
                        cand("zero").display_order(Some(0)),
                        cand("with space"),
                        cand("uni-λ"),
                    ]
                }))
                .help("Mode"),
        )
        .arg(
            Arg::new("pick")
                .long("pick")
                .value_name("PICK")
                .num_args(2)
                .add(ArgValueCompleter::new(PickCompleter))
                .help("Pick two"),
        )
        .arg(
            Arg::new("echo")
                .long("echo")
                .value_name("ECHO")
                .add(ArgValueCompleter::new(EchoCompleter))
                .help("Echo current"),
        )
        .arg(
            Arg::new("both")
                .long("both")
                .value_name("BOTH")
                .value_parser(PossibleValuesParser::new(["pv1", "pv2"]))
                .add(ArgValueCompleter::new(FixedCompleter(&["cust1", "cust2"])))
                .help("Both sources"),
        )
        .arg(
            Arg::new("bothstatic")
                .long("bothstatic")
                .value_name("BS")
                .value_parser(PossibleValuesParser::new(["pv1", "pv2"]))
                .add(ArgValueCandidates::new(|| vec![cand("stat1"), cand("stat2")]))
                .help("Static over possible"),
        )
        .arg(
            Arg::new("delim")
                .long("delim")
                .value_name("D")
                .value_delimiter(',')
                .add(ArgValueCandidates::new(|| {
                    vec![cand("red"), cand("green"), cand("blue")]
                }))
                .help("Delimited static"),
        )
        .arg(
            Arg::new("delimcust")
                .long("delimcust")
                .value_name("DC")
                .value_delimiter(',')
                .add(ArgValueCompleter::new(FixedCompleter(&["red", "green"])))
                .help("Delimited custom"),
        )
        .arg(
            Arg::new("eq")
                .long("eq")
                .value_name("E")
                .require_equals(true)
                .add(ArgValueCandidates::new(|| vec![cand("p"), cand("q")]))
                .help("Equals only"),
        )
        .arg(
            Arg::new("mmm")
                .short('m')
                .long("mmm")
                .value_name("M")
                .add(ArgValueCompleter::new(FixedCompleter(&["s-one", "s-two"])))
                .help("Short completer"),
        )
        .arg(
            Arg::new("patharg")
                .long("patharg")
                .value_name("FILE")
                .add(ArgValueCompleter::new(PathCompleter::any().filter(|p| {
                    p.is_dir() || p.extension().map(|e| e == "prr").unwrap_or(false)
                })))
                .help("Path completer"),
        )
        .arg(
            Arg::new("filearg")
                .long("filearg")
                .value_name("FILE")
                .add(ArgValueCompleter::new(PathCompleter::file()))
                .help("File completer"),
        )
        .arg(
            Arg::new("dirarg")
                .long("dirarg")
                .value_name("DIR")
                .add(ArgValueCompleter::new(PathCompleter::dir()))
                .help("Dir completer"),
        )
        .arg(
            Arg::new("hintarg")
                .long("hintarg")
                .value_name("FILE")
                .value_hint(ValueHint::FilePath)
                .help("Hint only"),
        )
        .arg(
            Arg::new("exearg")
                .long("exearg")
                .value_name("EXE")
                .value_hint(ValueHint::ExecutablePath)
                .help("Exe hint"),
        )
        .arg(
            Arg::new("glob")
                .long("glob")
                .value_name("G")
                .global(true)
                .add(ArgValueCandidates::new(|| vec![cand("g-one"), cand("g-two")]))
                .help("Global static"),
        )
        .arg(
            Arg::new("hiddenopt")
                .long("hiddenopt")
                .value_name("H")
                .hide(true)
                .add(ArgValueCandidates::new(|| vec![cand("h-one")]))
                .help("Hidden opt"),
        )
        .arg(
            Arg::new("stdioarg")
                .long("stdioarg")
                .value_name("FILE")
                .add(ArgValueCompleter::new(PathCompleter::file().stdio()))
                .help("Stdio file"),
        )
        .arg(
            Arg::new("cdarg")
                .long("cdarg")
                .value_name("FILE")
                .add(ArgValueCompleter::new(
                    PathCompleter::any().current_dir("beta"),
                ))
                .help("Cd file"),
        )
        .arg(
            Arg::new("prefixarg")
                .long("prefixarg")
                .value_name("P")
                .add(ArgValueCompleter::new(PrefixCompleter))
                .help("Prefix custom"),
        )
        .arg(
            Arg::new("pos")
                .value_name("POS")
                .add(ArgValueCompleter::new(FixedCompleter(&["pos-one", "pos-two"])))
                .help("Positional completer"),
        )
        .subcommand(
            Command::new("run")
                .about("Run it")
                .visible_alias("r")
                .alias("execute")
                .arg(
                    Arg::new("level")
                        .long("level")
                        .value_name("LEVEL")
                        .add(ArgValueCandidates::new(|| {
                            vec![
                                cand("low").help(Some("Low level".into())),
                                cand("high"),
                            ]
                        }))
                        .help("Level"),
                )
                .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
                .arg(Arg::new("file").value_name("FILE").value_hint(ValueHint::AnyPath).help("File")),
        )
        .subcommand(
            Command::new("deep").about("Deep").subcommand(
                Command::new("inner").about("Inner").arg(
                    Arg::new("deepopt")
                        .long("deepopt")
                        .value_name("D")
                        .add(ArgValueCompleter::new(FixedCompleter(&["deep-one", "deep-two"])))
                        .help("Deep opt"),
                ),
            ),
        )
        .subcommand(
            Command::new("secret-sub")
                .about("Secret")
                .hide(true)
                .arg(
                    Arg::new("sopt")
                        .long("sopt")
                        .value_name("S")
                        .add(ArgValueCandidates::new(|| vec![cand("s-one")]))
                        .help("Secret opt"),
                ),
        )
}

fn ext2() -> Command {
    Command::new("demo")
        .version("1.2.3")
        .about("Ext2 app")
        .allow_external_subcommands(true)
        .add(SubcommandCandidates::new(|| {
            vec![
                cand("ext-one").help(Some("External one".into())),
                cand("run"),
                cand("ext-two").tag(Some("External".into())).display_order(Some(3)),
                cand("ext-hid").hide(true),
                cand("alpha").id(Some("same".into())),
                cand("alpine").id(Some("same".into())),
                cand("help"),
                cand("zzz-ext").display_order(Some(0)),
            ]
        }))
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(ArgAction::Count)
                .help("Verbose"),
        )
        .arg(
            Arg::new("name")
                .long("name")
                .value_name("NAME")
                .add(ArgValueCandidates::new(|| vec![cand("n-one"), cand("n-two")]))
                .help("Name"),
        )
        .arg(
            Arg::new("config")
                .long("config")
                .value_name("FILE")
                .global(true)
                .add(ArgValueCandidates::new(|| vec![cand("c-one")]))
                .help("Config"),
        )
        .subcommand(
            Command::new("run")
                .about("Run it")
                .visible_alias("r")
                .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
                .arg(Arg::new("file").value_name("FILE").help("File")),
        )
        .subcommand(
            Command::new("remote").about("Remote").subcommand(
                Command::new("add").about("Add").arg(
                    Arg::new("url")
                        .value_name("URL")
                        .add(ArgValueCompleter::new(FixedCompleter(&["https://a", "https://b"])))
                        .help("Url"),
                ),
            ),
        )
        .subcommand(
            Command::new("plug")
                .about("Plugin host")
                .allow_external_subcommands(true)
                .add(SubcommandCandidates::new(|| {
                    vec![
                        cand("plug-one").help(Some("Plug one".into())),
                        cand("plug-two"),
                        cand("inner"),
                    ]
                }))
                .arg(
                    Arg::new("popt")
                        .long("popt")
                        .value_name("P")
                        .add(ArgValueCandidates::new(|| vec![cand("p-one")]))
                        .help("Plug opt"),
                )
                .subcommand(Command::new("inner").about("Inner plug")),
        )
}

fn multi2() -> Command {
    Command::new("busybox")
        .version("1.2.3")
        .about("Multicall app")
        .multicall(true)
        .subcommand(
            Command::new("ls")
                .about("List")
                .arg(Arg::new("all").short('a').long("all").action(ArgAction::SetTrue).help("All"))
                .arg(
                    Arg::new("sort")
                        .long("sort")
                        .value_name("SORT")
                        .add(ArgValueCandidates::new(|| {
                            vec![cand("name"), cand("size"), cand("time")]
                        }))
                        .help("Sort"),
                )
                .arg(
                    Arg::new("path")
                        .value_name("PATH")
                        .action(ArgAction::Append)
                        .value_hint(ValueHint::AnyPath)
                        .help("Path"),
                ),
        )
        .subcommand(
            Command::new("cp")
                .about("Copy")
                .arg(Arg::new("recursive").short('r').long("recursive").action(ArgAction::SetTrue).help("Recursive"))
                .arg(
                    Arg::new("mode")
                        .long("mode")
                        .value_name("MODE")
                        .add(ArgValueCompleter::new(FixedCompleter(&["fast", "slow"])))
                        .help("Mode"),
                )
                .arg(Arg::new("src").value_name("SRC").help("Src"))
                .arg(Arg::new("dst").value_name("DST").help("Dst")),
        )
        .subcommand(
            Command::new("echo")
                .about("Echo")
                .arg(Arg::new("nonewline").short('n').action(ArgAction::SetTrue).help("No newline"))
                .arg(
                    Arg::new("args")
                        .value_name("ARGS")
                        .num_args(0..)
                        .value_parser(PossibleValuesParser::new(["hello", "world"]))
                        .help("Args"),
                ),
        )
        .subcommand(
            Command::new("secret")
                .about("Secret applet")
                .hide(true)
                .arg(
                    Arg::new("x")
                        .long("x")
                        .value_name("X")
                        .add(ArgValueCandidates::new(|| vec![cand("x-one")]))
                        .help("X"),
                ),
        )
}

// ---------- derive trees (schemas in ../schemas) ----------

mod derive_trees {
    use clap::{Args, Parser, Subcommand, ValueEnum};
    use std::path::PathBuf;

    #[derive(Clone, Debug, ValueEnum)]
    pub enum Mode {
        Normal,
        Loud,
    }

    #[derive(Clone, Debug, ValueEnum)]
    #[value(rename_all = "kebab-case")]
    pub enum Color {
        #[value(help = "Bright red colour", alias = "bred")]
        BrightRed,
        #[value(help = "Deep blue")]
        DeepBlue,
        #[value(hide = true)]
        SecretTone,
        Plain,
    }

    #[derive(Parser, Debug)]
    #[command(name = "tool", version = "2.0", author = "Pirbaba contributors",
              about = "Tool app", long_about = "Tool app, long form", alias = "t",
              group(clap::ArgGroup::new("output").args(["debug", "quiet"]).multiple(false)))]
    pub struct Tool {
        /// Verbose output
        #[arg(short, long, action = clap::ArgAction::Count)]
        pub verbose: u8,
        /// Name of the person
        #[arg(short, long, value_name = "NAME", env = "TOOL_NAME")]
        pub name: String,
        /// Number of times
        #[arg(short, long, value_name = "COUNT", default_value_t = 1,
              value_parser = clap::value_parser!(i64).range(1..=10))]
        pub count: i64,
        /// Ratio value
        #[arg(long, value_name = "RATIO")]
        pub ratio: Option<f64>,
        /// Level value
        #[arg(long, value_name = "LEVEL", default_value_t = 3)]
        pub level: u64,
        /// Turn debugging on
        #[arg(short, long, conflicts_with = "quiet")]
        pub debug: bool,
        /// Be quiet
        #[arg(short, long)]
        pub quiet: bool,
        /// Tag to attach
        #[arg(long, value_name = "TAG", action = clap::ArgAction::Append)]
        pub tag: Vec<String>,
        /// Greeting mode
        #[arg(long, value_name = "MODE", value_enum, ignore_case = true,
              default_value_t = Mode::Normal)]
        pub mode: Mode,
        /// Colour choice
        #[arg(long, value_name = "COLOR", value_enum)]
        pub color: Option<Color>,
        /// Output file
        #[arg(long = "output", value_name = "FILE", default_value_os_t = PathBuf::from("out.txt"))]
        pub out_file: PathBuf,
        /// Optional value
        #[arg(long, value_name = "OPT", num_args = 0..=1, default_missing_value = "yes")]
        pub opt: Option<String>,
        /// Pair of values
        #[arg(long, value_name = "PAIR", num_args = 2)]
        pub pair: Vec<String>,
        /// Delimited values
        #[arg(long, value_name = "ITEM", value_delimiter = ',',
              action = clap::ArgAction::Append)]
        pub delim: Vec<String>,
        /// Host to connect to
        #[arg(long, value_name = "HOST", help_heading = "Network Options")]
        pub host: Option<String>,
        /// Hidden thing
        #[arg(long, hide = true)]
        pub hidden_thing: Option<String>,
        /// Format choice
        #[arg(long, value_name = "FMT", value_parser = ["json", "yaml", "toml"])]
        pub format: Option<String>,
        /// Global config
        #[arg(long, value_name = "FILE", global = true)]
        pub config: Option<String>,
        #[command(subcommand)]
        pub command: Option<ToolCmd>,
    }

    impl std::fmt::Display for Mode {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Mode::Normal => write!(f, "normal"),
                Mode::Loud => write!(f, "loud"),
            }
        }
    }

    #[derive(Subcommand, Debug)]
    pub enum ToolCmd {
        /// Add a file
        #[command(visible_alias = "a")]
        Add {
            /// File to add
            file: String,
            /// Force it
            #[arg(long)]
            force: bool,
            #[command(subcommand)]
            sub: Option<AddCmd>,
        },
        /// Remove files
        #[command(visible_alias = "rm")]
        Remove {
            /// Recursive
            #[arg(short, long)]
            recursive: bool,
            /// Paths to remove
            #[arg(num_args = 1..)]
            paths: Vec<String>,
        },
    }

    #[derive(Subcommand, Debug)]
    pub enum AddCmd {
        /// Add a remote
        Remote {
            /// Remote URL
            url: String,
            /// Force the remote
            #[arg(long)]
            force: bool,
        },
    }

    // ----- d2: defaults-heavy -----
    #[derive(Clone, Debug, ValueEnum)]
    #[value(rename_all = "SCREAMING_SNAKE_CASE")]
    pub enum Speed {
        VeryFast,
        VerySlow,
    }

    #[derive(Args, Debug)]
    pub struct Common {
        /// Verbose output
        #[arg(short, long, action = clap::ArgAction::Count)]
        pub verbose: u8,
        /// Config file
        #[arg(long, value_name = "FILE")]
        pub config: Option<PathBuf>,
    }

    #[derive(Parser, Debug)]
    #[command(name = "pkg", version = "0.9", about = "Pkg app",
              infer_long_args = true, propagate_version = true,
              subcommand_required = true, arg_required_else_help = true)]
    pub struct Pkg {
        #[command(flatten)]
        pub common: Common,
        /// Item to include
        #[arg(long)]
        pub item: Vec<String>,
        /// Flag value
        #[arg(long, action = clap::ArgAction::Set)]
        pub flag_value: Option<bool>,
        /// Cache enabled
        #[arg(long, action = clap::ArgAction::SetFalse)]
        pub cache: bool,
        /// Speed choice
        #[arg(long, value_enum)]
        pub speed: Option<Speed>,
        /// Token value
        #[arg(long, env = "PKG_TOKEN", default_value = "anon")]
        pub token: String,
        /// Source name
        #[arg(long, requires = "dest")]
        pub source: Option<String>,
        /// Dest name
        #[arg(long)]
        pub dest: Option<String>,
        /// Exclusive mode
        #[arg(long, exclusive = true)]
        pub solo: Option<String>,
        #[command(subcommand)]
        pub command: PkgCmd,
    }

    #[derive(Subcommand, Debug)]
    pub enum PkgCmd {
        /// Initialise
        Init {
            #[command(flatten)]
            common: Common,
            /// Template name
            #[arg(long, default_value = "basic")]
            template: String,
        },
        /// Clone a repo
        Clone {
            /// Repo URL
            url: String,
            /// Clone depth
            #[arg(long)]
            depth: Option<u64>,
            /// Extra args
            #[arg(last = true)]
            extra: Vec<String>,
        },
        /// Run a command
        Run {
            /// Command and args
            #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
            argv: Vec<String>,
        },
    }
}

fn tree(name: &str) -> Command {
    match name {
        "dyn2" => dyn2(),
        "ext2" => ext2(),
        "multi2" => multi2(),
        "d1" => derive_trees::Tool::command(),
        "d2" => derive_trees::Pkg::command(),
        _ => panic!("unknown tree {name}"),
    }
}

fn default_bin(name: &str) -> &'static str {
    match name {
        "multi2" => "busybox",
        "d1" => "tool",
        "d2" => "pkg",
        _ => "demo",
    }
}

fn main() {
    let tree_name = std::env::var("S13_TREE").unwrap_or_else(|_| "dyn2".into());
    let mode = std::env::var("S13_MODE").unwrap_or_else(|_| "dyn".into());
    let bin = std::env::var("S13_BIN").unwrap_or_else(|_| default_bin(&tree_name).into());
    let comp = std::env::var("S13_COMP").unwrap_or_else(|_| "/opt/demo-bin/demo".into());
    if mode == "dyn" {
        let tn = tree_name.clone();
        clap_complete::CompleteEnv::with_factory(move || tree(&tn))
            .bin(bin)
            .completer(comp)
            .complete();
        println!("NOTCOMPLETE");
        return;
    }
    let mut cmd = tree(&tree_name);
    if mode == "parse" {
        let argv: Vec<std::ffi::OsString> = std::env::args_os().collect();
        match cmd.try_get_matches_from_mut(argv) {
            Ok(m) => {
                let mut out = String::from("OK\n");
                dump(&m, 0, &mut out);
                print!("{out}");
            }
            Err(e) => {
                let _ = e.print();
                std::process::exit(e.exit_code());
            }
        }
        return;
    }
    // static: argv[1] = kind[:sub[:subsub]]
    let args: Vec<String> = std::env::args().collect();
    let kind = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let mut target = &mut cmd;
    for sub in args.iter().skip(2).filter(|s| !s.is_empty()) {
        target = target.find_subcommand_mut(sub).expect("subcommand");
    }
    let stdout = std::io::stdout();
    let mut w = stdout.lock();
    match kind {
        "help" => {
            target.write_help(&mut w).unwrap();
        }
        "longhelp" => {
            target.write_long_help(&mut w).unwrap();
        }
        "man" => {
            let man = clap_mangen::Man::new(target.clone());
            man.render(&mut w).unwrap();
        }
        "version" => {
            writeln!(w, "{}", target.render_version()).unwrap();
        }
        "longversion" => {
            writeln!(w, "{}", target.render_long_version()).unwrap();
        }
        shell => {
            use clap_complete::aot::{generate, Bash, Elvish, Fish, PowerShell, Zsh};
            let b = bin.as_str();
            match shell {
                "bash" => generate(Bash, target, b, &mut w),
                "zsh" => generate(Zsh, target, b, &mut w),
                "fish" => generate(Fish, target, b, &mut w),
                "elvish" => generate(Elvish, target, b, &mut w),
                "powershell" => generate(PowerShell, target, b, &mut w),
                _ => panic!("unknown kind {kind}"),
            }
        }
    }
}

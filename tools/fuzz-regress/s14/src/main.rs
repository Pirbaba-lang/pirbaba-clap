// Step 14 worker D differential fuzz reference: real clap 4.6.10.
// Tree selected by S14_TREE env; argv passed through verbatim
// (argv[0] included). Success: canonical matches dump.
// Error: clap error exactly as Error::exit would print.
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::{Arg, ArgAction, ArgMatches, ColorChoice, Command, CommandFactory};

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

// ---------- tmpl: rich help_template web ----------
fn tmpl() -> Command {
    Command::new("demo").version("1.2.3").author("Ada Lovelace")
        .about("Template app").long_about("Template app, long form here")
        .before_help("BEFORE").after_help("AFTER")
        .before_long_help("BEFORE-LONG").after_long_help("AFTER-LONG")
        .help_template("{before-help}\n== {bin} {version} by {author} ==\n{about-with-newline}{usage-heading} {usage}\n\n{all-args}{after-help}\n")
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .help("Verbose").long_help("Verbose, long form"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).help("Mode"))
        .arg(Arg::new("name").long("name").value_name("NAME")
            .help_heading("Naming").help("Name"))
        .arg(Arg::new("secret").long("secret").hide(true).help("Secret"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run it").long_about("Run it, long")
            .help_template("RUN-TMPL {bin} v{version}\n{about}\n{usage}\n{options}--pos--\n{positionals}ENDRUN\n")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
        .subcommand(Command::new("hidden").about("Hidden sub").hide(true)
            .arg(Arg::new("x").long("x").help("X")))
        .subcommand(Command::new("plain").about("Plain sub")
            .arg(Arg::new("y").long("y").value_name("Y").help("Y")))
}

// ---------- tmpl2: edge template, empty sections ----------
fn tmpl2() -> Command {
    Command::new("demo").version("9.9")
        .help_template("{tab}X{name}Y {version} [{author}][{about}]\n{positionals}--opts--\n{options}--subs--\n{subcommands}END {{bin}} {bin}\n")
        .arg(Arg::new("only").long("only").value_name("ONLY").help("Only"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("go").about("Go")
            .help_template("{usage}\n")
            .arg(Arg::new("z").long("z").action(ArgAction::SetTrue).help("Z")))
}

// ---------- styles: every style slot, colour error trees ----------
fn styles_tree(auto: bool) -> Command {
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
    let sub_styles = Styles::styled()
        .header(Style::new().fg_color(Some(AnsiColor::Yellow.into())).effects(Effects::BOLD))
        .error(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::BOLD));
    Command::new("demo").version("1.2.3").about("Styles app")
        .long_about("Styles app, long form")
        .color(if auto { ColorChoice::Auto } else { ColorChoice::Always })
        .styles(styles)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .help("Verbose").long_help("Verbose, long form"))
        .arg(Arg::new("name").long("name").value_name("NAME").required(true).help("Name"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow"]).help("Mode"))
        .arg(Arg::new("fast").long("fast").action(ArgAction::SetTrue)
            .conflicts_with("slow").help("Fast"))
        .arg(Arg::new("slow").long("slow").action(ArgAction::SetTrue).help("Slow"))
        .arg(Arg::new("level").long("level").visible_alias("lvl").value_name("N")
            .env("S14_LVL").default_value("3").help("Level"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run it")
            .color(ColorChoice::Never).styles(sub_styles)
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").required(true).help("File")))
        .subcommand(Command::new("plain").about("Plain sub")
            .arg(Arg::new("need").long("need").value_name("NEED").required(true).help("Need")))
}

// ---------- envinfer: env + infer + alias combined ----------
fn envinfer() -> Command {
    Command::new("demo").version("1.2.3").about("Env infer app")
        .infer_long_args(true).infer_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose").visible_alias("loud")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("output").short('o').long("output").visible_alias("out")
            .alias("ofile").value_name("FILE").env("S14_OUT")
            .default_value("defout").help("Output"))
        .arg(Arg::new("level").long("level").value_name("N").env("S14_LEVEL")
            .value_parser(clap::value_parser!(i64)).default_value("1").help("Level"))
        .arg(Arg::new("mode").long("mode").value_name("MODE").env("S14_MODE")
            .ignore_case(true)
            .value_parser([
                clap::builder::PossibleValue::new("fast"),
                clap::builder::PossibleValue::new("faster"),
                clap::builder::PossibleValue::new("slow").alias("sl"),
            ]).help("Mode"))
        .arg(Arg::new("color").long("color").value_name("WHEN").env("S14_COLOR")
            .ignore_case(true)
            .value_parser([
                clap::builder::PossibleValue::new("auto"),
                clap::builder::PossibleValue::new("always").alias("ansi"),
                clap::builder::PossibleValue::new("never"),
            ]).help("Colour"))
        .arg(Arg::new("tag").long("tag").value_name("TAG").env("S14_TAGS")
            .value_delimiter(',').action(ArgAction::Append).help("Tag"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run").visible_alias("r").alias("execute")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
        .subcommand(Command::new("runner").about("Runner")
            .arg(Arg::new("speed").long("speed").value_name("S").env("S14_SPEED")
                .default_value("med").help("Speed")))
        .subcommand(Command::new("remote").about("Remote")
            .subcommand(Command::new("add").about("Add").visible_alias("a")
                .arg(Arg::new("url").value_name("URL").env("S14_URL").help("Url"))))
        .subcommand(Command::new("render").about("Render")
            .arg(Arg::new("quality").long("quality").value_name("Q").help("Quality")))
}

// ---------- deepglobal: 3-level globals ----------
fn deepglobal() -> Command {
    Command::new("demo").version("1.2.3").about("Deep global app")
        .propagate_version(true)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE").env("S14_CFG")
            .default_value("cfg").global(true).help("Config"))
        .arg(Arg::new("debug").long("debug").action(ArgAction::SetTrue)
            .global(true).help("Debug"))
        .arg(Arg::new("tag").long("tag").value_name("TAG").action(ArgAction::Append)
            .global(true).help("Tag"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .subcommand(Command::new("remote").about("Remote").visible_alias("rem")
            .arg(Arg::new("token").long("token").value_name("TOK").env("S14_TOKEN")
                .global(true).help("Token"))
            .arg(Arg::new("midflag").long("midflag").action(ArgAction::SetTrue).help("Mid flag"))
            .subcommand(Command::new("add").about("Add")
                .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
                .arg(Arg::new("url").value_name("URL").help("Url")))
            .subcommand(Command::new("remove").about("Remove")
                .arg(Arg::new("recursive").short('r').long("recursive")
                    .action(ArgAction::SetTrue).help("Recursive"))
                .arg(Arg::new("path").value_name("PATH").help("Path"))))
        .subcommand(Command::new("local").about("Local")
            .arg(Arg::new("own").long("own").value_name("OWN").help("Own")))
}

// ---------- derive3: nested + flatten ----------
mod derive_trees {
    use clap::{Args, Parser, Subcommand, ValueEnum};

    #[derive(Clone, Debug, ValueEnum)]
    pub enum Mode {
        #[value(alias = "quick")]
        Fast,
        Slow,
    }

    #[derive(Args, Debug)]
    pub struct Common {
        /// Verbose output
        #[arg(short, long, action = clap::ArgAction::Count)]
        pub verbose: u8,
        /// Config file
        #[arg(long, value_name = "FILE", env = "NEST_CFG", default_value = "cfg")]
        pub config: String,
        /// Greeting mode
        #[arg(long, value_name = "MODE", value_enum, ignore_case = true,
              default_value_t = Mode::Fast)]
        pub mode: Mode,
    }

    impl std::fmt::Display for Mode {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Mode::Fast => write!(f, "fast"),
                Mode::Slow => write!(f, "slow"),
            }
        }
    }

    #[derive(Args, Debug)]
    pub struct Net {
        /// Host to bind
        #[arg(long, value_name = "HOST", env = "NEST_HOST", default_value = "localhost",
              help_heading = "Network")]
        pub host: String,
        /// Port to bind
        #[arg(long, value_name = "PORT", default_value_t = 80, help_heading = "Network")]
        pub port: i64,
        /// Enable TLS
        #[arg(long, help_heading = "Network")]
        pub tls: bool,
    }

    #[derive(Parser, Debug)]
    #[command(name = "nest", version = "3.1", about = "Nest app",
              long_about = "Nest app, long form", infer_long_args = true,
              propagate_version = true)]
    pub struct Nest {
        #[command(flatten)]
        pub common: Common,
        /// Owner name
        #[arg(long, value_name = "NAME")]
        pub name: Option<String>,
        #[command(subcommand)]
        pub command: Option<NestCmd>,
    }

    #[derive(Subcommand, Debug)]
    pub enum NestCmd {
        /// Serve files
        Serve {
            #[command(flatten)]
            net: Net,
            /// Root directory
            #[arg(long, value_name = "DIR", default_value = ".")]
            root_dir: String,
            #[command(subcommand)]
            sub: Option<ServeCmd>,
        },
        /// Build project
        Build {
            #[command(flatten)]
            common: Common,
            /// Parallel jobs
            #[arg(long, value_name = "JOBS")]
            jobs: Option<u64>,
            /// Build target
            target: Option<String>,
            #[command(subcommand)]
            sub: Option<BuildCmd>,
        },
    }

    #[derive(Subcommand, Debug)]
    pub enum ServeCmd {
        /// Check TLS setup
        Check {
            #[command(flatten)]
            net: Net,
            /// Strict checking
            #[arg(long)]
            strict: bool,
        },
    }

    #[derive(Subcommand, Debug)]
    pub enum BuildCmd {
        /// Clean artifacts
        Clean {
            #[command(flatten)]
            common: Common,
            /// Clean everything
            #[arg(long)]
            all: bool,
        },
    }
}

// probe tree (manual tag semantics)
fn tmpl3() -> Command {
    Command::new("demo").version("1.0").author("Au Thor")
        .about("About text").long_about("Long about text")
        .before_help("BH").after_help("AH")
        .before_long_help("BLH").after_long_help("ALH")
        .color(ColorChoice::Always)
        .styles(Styles::styled()
            .header(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD))
            .usage(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::UNDERLINE))
            .literal(Style::new().fg_color(Some(AnsiColor::Green.into())).effects(Effects::BOLD))
            .placeholder(Style::new().fg_color(Some(AnsiColor::Yellow.into())).effects(Effects::ITALIC)))
        .help_template("A[{author-with-newline}]B[{before-long-help}]C[{after-long-help}]D[{long-about}]E[{bogus}]F\n{usage-heading} {usage}\n{options}\n==ALL==\n{all-args}\n==END==\n")
        .arg(Arg::new("name").long("name").value_name("NAME").help_heading("Naming").help("Name"))
        .arg(Arg::new("plain").long("plain").help("Plain"))
        .arg(Arg::new("pos").value_name("POS").help("Pos"))
        .subcommand(Command::new("go").about("Go")
            .help_template("{name}|{bin}|{version}|{author}|{about}\n{usage-heading} {usage}\n{subcommands}~{positionals}~{options}\n")
            .arg(Arg::new("x").long("x").help("X")))
}
fn main() {
    let tree = std::env::var("S14_TREE").unwrap_or_else(|_| "tmpl".to_string());
    let mut cmd = match tree.as_str() {
        "tmpl2" => tmpl2(),
        "styles" => styles_tree(false),
        "stylesauto" => styles_tree(true),
        "envinfer" => envinfer(),
        "deepglobal" => deepglobal(),
        "tmpl3" => tmpl3(),
        "derive3" => derive_trees::Nest::command(),
        _ => tmpl(),
    };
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
}

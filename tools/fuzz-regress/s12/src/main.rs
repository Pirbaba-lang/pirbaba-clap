// Step 12 differential fuzz reference: real clap 4.6.10.
// Tree selected by S12_TREE env; argv passed through verbatim
// (argv[0] included). On success prints canonical matches dump;
// on error prints the clap error exactly as Error::exit would.
use clap::builder::styling::{AnsiColor, Effects, Style, Styles};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, ColorChoice, Command};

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

fn styled() -> Command {
    let styles = Styles::styled()
        .header(Style::new().fg_color(Some(AnsiColor::Cyan.into())).effects(Effects::BOLD))
        .error(Style::new().fg_color(Some(AnsiColor::Magenta.into())).effects(Effects::BOLD));
    Command::new("demo").version("1.2.3").about("Styled app")
        .color(ColorChoice::Always).styles(styles)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("mode").long("mode").value_name("MODE")
            .value_parser(["fast", "slow", "secret"])
            .hide_possible_values(true).help("Mode"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run it")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
}

fn envdefault() -> Command {
    Command::new("demo").version("1.2.3").about("Env app")
        .arg(Arg::new("mode").long("mode").value_name("MODE").env("S12_MODE")
            .value_parser(["fast", "slow"]).default_value("slow").help("Mode"))
        .arg(Arg::new("level").long("level").value_name("N").env("S12_LEVEL")
            .value_parser(clap::value_parser!(i64)).default_value("1")
            .default_value_if("mode", "fast", "9").help("Level"))
        .arg(Arg::new("tags").long("tags").value_name("TAG").env("S12_TAGS")
            .value_delimiter(',').action(ArgAction::Append)
            .default_values(["a", "b"]).help("Tags"))
        .arg(Arg::new("quiet").short('q').long("quiet").action(ArgAction::SetFalse).help("Quiet"))
        .arg(Arg::new("count").short('c').long("count").action(ArgAction::Count).help("Count"))
        .arg(Arg::new("opt").long("opt").value_name("OPT").num_args(0..=1)
            .default_missing_value("yes").help("Opt"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("go").about("Go")
            .arg(Arg::new("x").long("x").value_name("X").env("S12_X").default_value("dx").help("X"))
            .arg(Arg::new("y").long("y").value_name("Y").default_value("dy").help("Y"))
            .arg(Arg::new("pos").value_name("POS").help("Pos")))
}

fn inferalias() -> Command {
    Command::new("demo").version("1.2.3").about("Infer app")
        .infer_long_args(true).infer_subcommands(true).args_override_self(true)
        .arg(Arg::new("verbose").short('v').long("verbose").visible_alias("loud")
            .action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("output").short('o').long("output").visible_alias("out")
            .alias("ofile").value_name("FILE").help("Output"))
        .arg(Arg::new("color").long("color").value_name("WHEN").ignore_case(true)
            .value_parser([
                clap::builder::PossibleValue::new("auto"),
                clap::builder::PossibleValue::new("always").alias("ansi"),
                clap::builder::PossibleValue::new("never"),
            ]).help("Colour"))
        .arg(Arg::new("tag").long("tag").value_name("TAG").action(ArgAction::Append).help("Tag"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("run").about("Run").visible_alias("r").alias("execute")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
        .subcommand(Command::new("remote").about("Remote")
            .subcommand(Command::new("add").about("Add")
                .arg(Arg::new("url").value_name("URL").help("Url"))))
}

fn externalglobal() -> Command {
    Command::new("demo").version("1.2.3").about("External app")
        .allow_external_subcommands(true)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count)
            .global(true).help("Verbose"))
        .arg(Arg::new("config").long("config").value_name("FILE").env("S12_CFG")
            .default_value("cfg").global(true).help("Config"))
        .arg(Arg::new("debug").long("debug").action(ArgAction::SetTrue).global(true).help("Debug"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .subcommand(Command::new("run").about("Run")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("file").value_name("FILE").help("File")))
        .subcommand(Command::new("remote").about("Remote")
            .subcommand(Command::new("add").about("Add")
                .arg(Arg::new("url").value_name("URL").help("Url"))))
}

fn multicall() -> Command {
    Command::new("busybox").version("1.2.3").about("Multicall app").multicall(true)
        .subcommand(Command::new("ls").about("List")
            .arg(Arg::new("all").short('a').long("all").action(ArgAction::SetTrue).help("All"))
            .arg(Arg::new("path").value_name("PATH").action(ArgAction::Append).help("Path")))
        .subcommand(Command::new("cp").about("Copy")
            .arg(Arg::new("recursive").short('r').long("recursive").action(ArgAction::SetTrue).help("Recursive"))
            .arg(Arg::new("src").value_name("SRC").help("Src"))
            .arg(Arg::new("dst").value_name("DST").help("Dst")))
        .subcommand(Command::new("echo").about("Echo")
            .arg(Arg::new("args").value_name("ARGS").num_args(0..).help("Args")))
}

fn validators() -> Command {
    Command::new("demo").version("1.2.3").about("Validators app")
        .arg(Arg::new("code").long("code").value_name("CODE")
            .value_parser(|s: &str| -> Result<String, String> {
                if s.starts_with('x') { Ok(s.to_string()) } else { Err("must start with x".to_string()) }
            }).help("Code"))
        .arg(Arg::new("port").long("port").value_name("PORT")
            .value_parser(clap::value_parser!(i64).range(1..=10)).help("Port"))
        .arg(Arg::new("num").long("num").value_name("NUM")
            .value_parser(clap::value_parser!(u64)).help("Num"))
        .arg(Arg::new("ratio").long("ratio").value_name("RATIO")
            .value_parser(clap::value_parser!(f64)).help("Ratio"))
        .arg(Arg::new("flag").long("flag").value_name("FLAG")
            .value_parser(clap::value_parser!(bool)).help("Flag"))
        .arg(Arg::new("items").long("items").value_name("ITEM").value_delimiter(',')
            .action(ArgAction::Append).value_parser(clap::value_parser!(i64)).help("Items"))
        .arg(Arg::new("mode").long("mode").value_name("MODE").ignore_case(true)
            .value_parser(["fast", "slow"]).help("Mode"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
}

fn groups() -> Command {
    Command::new("demo").version("1.2.3").about("Groups app")
        .arg(Arg::new("fast").long("fast").action(ArgAction::SetTrue).help("Fast"))
        .arg(Arg::new("slow").short('s').long("slow").action(ArgAction::SetTrue).help("Slow"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .arg(Arg::new("req").long("req").value_name("REQ").help("Req"))
        .arg(Arg::new("src").value_name("SRC").help("Src"))
        .group(ArgGroup::new("mode").args(["fast", "slow"]).required(true).multiple(false))
        .group(ArgGroup::new("pair").args(["req", "src"]).required(true))
        .group(ArgGroup::new("extra").args(["name"]).conflicts_with("mode"))
        .subcommand(Command::new("go").about("Go")
            .arg(Arg::new("aa").long("aa").action(ArgAction::SetTrue).help("AA"))
            .arg(Arg::new("bb").long("bb").action(ArgAction::SetTrue).help("BB"))
            .group(ArgGroup::new("pick").args(["aa", "bb"]).required(true)))
}

fn simple1() -> Command {
    Command::new("demo").version("1.2.3").about("Demo app")
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("color").long("color").value_name("WHEN")
            .value_parser(["auto", "always", "never"]).help("Colour"))
        .arg(Arg::new("config").long("config").value_name("FILE").help("Config"))
        .arg(Arg::new("input").value_name("INPUT").help("Input"))
        .subcommand(Command::new("add").about("Add")
            .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
            .arg(Arg::new("name").value_name("NAME").help("Name")))
}

fn simple2() -> Command {
    // external subcommands with NO registered subcommands +
    // override-self ordering probes
    Command::new("demo").version("1.2.3").about("External nosub app")
        .allow_external_subcommands(true).args_override_self(true)
        .arg(Arg::new("verbose").short('v').long("verbose").action(ArgAction::Count).help("Verbose"))
        .arg(Arg::new("name").long("name").value_name("NAME").help("Name"))
        .arg(Arg::new("tag").long("tag").value_name("TAG").action(ArgAction::Append).help("Tag"))
        .arg(Arg::new("force").short('f').long("force").action(ArgAction::SetTrue).help("Force"))
}

fn main() {
    let tree = std::env::var("S12_TREE").unwrap_or_else(|_| "simple1".to_string());
    let mut cmd = match tree.as_str() {
        "styled" => styled(),
        "envdefault" => envdefault(),
        "inferalias" => inferalias(),
        "externalglobal" => externalglobal(),
        "multicall" => multicall(),
        "validators" => validators(),
        "groups" => groups(),
        "simple2" => simple2(),
        _ => simple1(),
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

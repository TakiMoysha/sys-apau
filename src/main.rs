use env_logger;

use clap::Command;
use log::debug;

fn cli() -> Command {
    let help_overlay = Command::new("overlay")
        .about("Shot [PAGE] as pinned window with opacity.")
        .arg_required_else_help(true);

    Command::new("apau")
        .arg_required_else_help(true)
        .version("0.1.0")
        .subcommand(help_overlay)
        .args([
            arg!(-c --config "Path to config file.").value_parser(clap::value_parser!(PathBuf)),
            arg!(--debug "Verbose logs and tracing.").action(clap::ArgAction::SetTrue),
        ])
}

fn main() {
    env_logger::init();

    let args = cli().get_matches();

    if args.contains_id("debug") {
        env_logger::builder().filter_level(log::LevelFilter::Trace).init();
    }

    if args.contains_id("config") {
        let config_path = args
            .get_one::<PathBuf>("config")
            .cloned()
            .expect("UB: can't get config path");
        debug!("Config path: {}", config_path);
    }

    debug!("{:?}", args);
}

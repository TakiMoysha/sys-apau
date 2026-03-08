use clap::{arg, command};
use env_logger::Builder;
use log::{debug, info};

use iced;

use serde::Serialize;


fn main() {
    let matches = command!()
        .arg(arg!(-d - -debug "Enable debug mode"))
        .get_matches();

    if matches.get_flag("debug") {
        Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .init();
    }
}

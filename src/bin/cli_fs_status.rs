use clap::{arg, command};
use env_logger::Builder;
use log::{debug, info};

use serde::Serialize;

#[derive(Debug)]
struct FSStatus {}

#[derive(Debug)]
struct AppState {
    callbacks: Vec<fn() -> ()>,
}

#[derive(Debug, Serialize)]
struct PlanObject {
    kind: String,
    pause_seconds: u32, // timeout between polling
}

fn main() {
    let matches = command!()
        .arg(arg!(-d - -debug, "Enable debug mode"))
        .get_matches();

    if matches.get_flat("debug") {
        Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .init();
    }
}

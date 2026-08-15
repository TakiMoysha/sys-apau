use std::{fmt::Display, path::PathBuf};

use apau::stubs::APP_NAME;
use clap::{Command, arg};
use log::{debug, info};

fn cli() -> Command {
    let comm_overlay = Command::new("overlay")
        .about("Shot [PAGE] as pinned window with opacity.")
        .arg(arg!(<PAGE> "Page to shot"))
        .arg_required_else_help(true);

    Command::new(APP_NAME)
        .version("0.1.0")
        .args([
            arg!(-c --config [CONFIG] "Path to config file.").value_parser(clap::value_parser!(PathBuf)),
            arg!(--debug "Verbose logs and tracing."),
        ])
        .subcommand(comm_overlay)
}

fn main() -> iced::Result {
    let args = cli().get_matches();

    if args.get_flag("debug") {
        env_logger::builder()
            .filter_module(APP_NAME, log::LevelFilter::Debug)
            .init();
    } else {
        env_logger::builder()
            .filter_module(APP_NAME, log::LevelFilter::Info)
            .filter_level(log::LevelFilter::Warn)
            .init();
    }

    if let Some(config_path) = args.get_one::<PathBuf>("config") {
        debug!("Config path: {:?}", config_path);
    }

    debug!("{:?}", args);

    match args.subcommand() {
        Some(("overlay", overlay)) => {
            let page = overlay.get_one::<String>("PAGE").expect("PAGE is required");
            info!("[overlay] Shot page: {}", page);
        }
        _ => return bootstrap(),
    }

    Ok(())
}

use iced::widget::{button, container, row, text};
use iced::{Element, Theme};

fn bootstrap() -> iced::Result {
    iced::application(AppState::default, on_update, index_view)
        .theme(Theme::SolarizedDark)
        .run()
}

#[derive(Debug, Default, Clone)]
struct AppState {
    count: u64,
}

impl AppState {
    pub fn increment(&mut self) {
        self.count += 1;
    }

    pub fn decrement(&mut self) {
        if self.count == 0 {
            return;
        }
        self.count -= 1;
    }
}

impl Display for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "COUNTER:{}", self.count)
    }
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn on_update(state: &mut AppState, msg: Message) {
    match msg {
        Message::Increment => state.increment(),
        Message::Decrement => state.decrement(),
    }
}
fn index_view(counter: &AppState) -> Element<'_, Message> {
    container(
        row![
            button(text("-")).on_press(Message::Decrement),
            text(counter.to_string()).size(20),
            button(text("+")).on_press(Message::Increment),
        ]
        .spacing(10),
    )
    .style(container::rounded_box)
    .padding(20)
    .center(800)
    .into()
}

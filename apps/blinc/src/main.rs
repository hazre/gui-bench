//! Blinc under gui-bench: one window per run that shows the scenario the command line names.

#![forbid(unsafe_code)]

#[path = "../../shared/cli.rs"]
mod cli;
mod dashboard;

use blinc_app::prelude::*;
use blinc_app::windowed::WindowedApp;
use blinc_platform::AnimationFps;

use crate::cli::Scenario;
use crate::dashboard::{AppModel, ListModel, spec};

const NAME: &str = "blinc-bench";

fn main() -> Result<()> {
    let scenario = cli::from_env(NAME);
    let config = WindowConfig {
        title: scenario.title().to_string(),
        width: spec::WINDOW.0 as u32,
        height: spec::WINDOW.1 as u32,
        decorations: false,
        resizable: true,
        animation_fps: AnimationFps::Refresh,
        ..Default::default()
    };
    match scenario {
        Scenario::App { count } => {
            let model = AppModel::new(count);
            WindowedApp::run(config, move |ctx| dashboard::app(ctx, &model))
        }
        Scenario::List { count } => {
            let model = ListModel::new(count);
            WindowedApp::run(config, move |ctx| dashboard::list_view(ctx, &model))
        }
    }
}

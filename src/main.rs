use dioxus::prelude::*;
use tracing::{info, Level};
use tracing_subscriber;

mod app;
mod livekit;
mod ui;
mod platform;

use app::App;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();
    
    info!("启动 LiveKit AI 助手应用");
    
    dioxus::launch(App);
}
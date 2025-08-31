use dioxus::prelude::*;
use crate::ui::{CallScreen, HomeScreen};
use crate::livekit::LiveKitClient;

#[derive(Clone, Debug, PartialEq)]
pub enum AppState {
    Home,
    Connecting,
    InCall,
}

pub fn App() -> Element {
    let mut app_state = use_signal(|| AppState::Home);
    let mut livekit_client = use_signal(|| None::<LiveKitClient>);
    let mut selected_agents = use_signal(|| vec![]);
    
    match app_state() {
        AppState::Home => rsx! {
            HomeScreen {
                on_connect: move |room_name: String, agents: Vec<String>| {
                    app_state.set(AppState::Connecting);
                    selected_agents.set(agents);
                    spawn(async move {
                        match LiveKitClient::connect(&room_name).await {
                            Ok(client) => {
                                livekit_client.set(Some(client));
                                app_state.set(AppState::InCall);
                            }
                            Err(e) => {
                                tracing::error!("连接失败: {}", e);
                                app_state.set(AppState::Home);
                            }
                        }
                    });
                }
            }
        },
        AppState::Connecting => rsx! {
            div {
                class: "flex-1 justify-center items-center",
                div {
                    class: "text-center",
                    h2 { class: "text-2xl mb-4", "正在连接..." }
                    div { class: "spinner" }
                }
            }
        },
        AppState::InCall => rsx! {
            CallScreen {
                client: livekit_client(),
                agents: selected_agents(),
                on_hangup: move |_| {
                    if let Some(client) = livekit_client() {
                        spawn(async move {
                            client.disconnect().await;
                        });
                    }
                    livekit_client.set(None);
                    app_state.set(AppState::Home);
                }
            }
        }
    }
}
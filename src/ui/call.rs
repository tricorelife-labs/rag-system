use dioxus::prelude::*;
use crate::livekit::LiveKitClient;

#[component]
pub fn CallScreen(
    client: Option<LiveKitClient>,
    agents: Vec<String>,
    on_hangup: EventHandler<()>
) -> Element {
    let mut is_muted = use_signal(|| false);
    let mut is_video_off = use_signal(|| false);
    let mut active_agent = use_signal(|| agents.first().cloned().unwrap_or_default());
    let mut messages = use_signal(|| vec![]);
    
    rsx! {
        div {
            class: "flex flex-col h-screen bg-gray-900",
            
            // Video Area
            div {
                class: "flex-1 relative bg-black",
                div {
                    class: "absolute inset-0 flex items-center justify-center",
                    
                    // Remote Video
                    div {
                        class: "w-full h-full bg-gray-800",
                        id: "remote-video",
                        
                        if client.is_none() {
                            div {
                                class: "flex items-center justify-center h-full",
                                div {
                                    class: "text-white text-center",
                                    div { class: "text-6xl mb-4", "📹" }
                                    p { "等待连接..." }
                                }
                            }
                        }
                    }
                    
                    // Local Video (PiP)
                    div {
                        class: "absolute top-4 right-4 w-32 h-24 bg-gray-700 rounded-lg shadow-lg",
                        id: "local-video",
                        
                        if is_video_off() {
                            div {
                                class: "flex items-center justify-center h-full",
                                div {
                                    class: "text-white text-2xl",
                                    "📷"
                                }
                            }
                        }
                    }
                }
                
                // Active Agents Overlay
                div {
                    class: "absolute top-4 left-4 bg-black bg-opacity-50 rounded-lg p-3",
                    h3 {
                        class: "text-white text-sm font-semibold mb-2",
                        "活跃助手"
                    }
                    div {
                        class: "flex space-x-2",
                        for agent in agents.iter() {
                            div {
                                class: if *agent == active_agent() {
                                    "px-3 py-1 bg-blue-500 text-white rounded-full text-xs"
                                } else {
                                    "px-3 py-1 bg-gray-600 text-gray-300 rounded-full text-xs cursor-pointer hover:bg-gray-500"
                                },
                                onclick: move |_| active_agent.set(agent.clone()),
                                {agent}
                            }
                        }
                    }
                }
                
                // Messages Overlay
                if !messages().is_empty() {
                    div {
                        class: "absolute bottom-20 left-4 right-4 max-h-48 overflow-y-auto",
                        div {
                            class: "bg-black bg-opacity-50 rounded-lg p-3 space-y-2",
                            for message in messages() {
                                MessageBubble { message: message }
                            }
                        }
                    }
                }
            }
            
            // Control Bar
            div {
                class: "bg-gray-800 px-4 py-6",
                div {
                    class: "flex justify-center items-center space-x-6",
                    
                    // Mute Button
                    ControlButton {
                        icon: if is_muted() { "🔇" } else { "🎤" },
                        active: !is_muted(),
                        onclick: move |_| {
                            is_muted.set(!is_muted());
                            if let Some(ref client) = client {
                                spawn(async move {
                                    // client.mute_audio(is_muted()).await;
                                });
                            }
                        }
                    }
                    
                    // Video Button
                    ControlButton {
                        icon: if is_video_off() { "📷" } else { "📹" },
                        active: !is_video_off(),
                        onclick: move |_| {
                            is_video_off.set(!is_video_off());
                            if let Some(ref client) = client {
                                spawn(async move {
                                    // client.mute_video(is_video_off()).await;
                                });
                            }
                        }
                    }
                    
                    // Switch Camera
                    ControlButton {
                        icon: "🔄",
                        active: true,
                        onclick: move |_| {
                            if let Some(ref client) = client {
                                spawn(async move {
                                    // client.switch_camera().await;
                                });
                            }
                        }
                    }
                    
                    // Chat Button
                    ControlButton {
                        icon: "💬",
                        active: true,
                        onclick: move |_| {
                            let new_message = format!("用户: 你好，{}", active_agent());
                            messages.write().push(new_message);
                        }
                    }
                    
                    // Hangup Button
                    button {
                        class: "w-16 h-16 bg-red-500 hover:bg-red-600 rounded-full flex items-center justify-center shadow-lg transform transition hover:scale-110",
                        onclick: move |_| on_hangup.call(()),
                        div {
                            class: "text-white text-2xl",
                            "📞"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ControlButton(
    icon: &'static str,
    active: bool,
    onclick: EventHandler<()>
) -> Element {
    rsx! {
        button {
            class: if active {
                "w-14 h-14 bg-gray-700 hover:bg-gray-600 rounded-full flex items-center justify-center shadow-md transform transition hover:scale-110"
            } else {
                "w-14 h-14 bg-gray-600 hover:bg-gray-500 rounded-full flex items-center justify-center shadow-md transform transition hover:scale-110"
            },
            onclick: move |_| onclick.call(()),
            div {
                class: "text-white text-xl",
                {icon}
            }
        }
    }
}

#[component]
fn MessageBubble(message: String) -> Element {
    let is_user = message.starts_with("用户:");
    
    rsx! {
        div {
            class: if is_user {
                "flex justify-end"
            } else {
                "flex justify-start"
            },
            div {
                class: if is_user {
                    "bg-blue-500 text-white px-3 py-2 rounded-lg max-w-xs"
                } else {
                    "bg-gray-600 text-white px-3 py-2 rounded-lg max-w-xs"
                },
                {message}
            }
        }
    }
}
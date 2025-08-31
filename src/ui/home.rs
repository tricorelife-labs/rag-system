use dioxus::prelude::*;
use crate::livekit::AgentType;

#[component]
pub fn HomeScreen(on_connect: EventHandler<(String, Vec<String>)>) -> Element {
    let mut room_name = use_signal(|| "ai-assistant-room".to_string());
    let mut selected_agents = use_signal(|| vec![]);
    
    let agent_types = vec![
        AgentType::Vision,
        AgentType::Voice,
        AgentType::Recognition,
        AgentType::Translation,
        AgentType::Assistant,
    ];
    
    rsx! {
        div {
            class: "flex flex-col h-screen bg-gradient-to-b from-blue-50 to-white",
            
            // Header
            div {
                class: "px-6 py-8",
                h1 {
                    class: "text-3xl font-bold text-center text-gray-800",
                    "AI 智能助手"
                }
                p {
                    class: "text-center text-gray-600 mt-2",
                    "像打电话一样简单，连接 AI 世界"
                }
            }
            
            // Room Input
            div {
                class: "px-6 mb-6",
                div {
                    class: "bg-white rounded-2xl shadow-lg p-6",
                    label {
                        class: "block text-sm font-medium text-gray-700 mb-2",
                        "房间名称"
                    }
                    input {
                        class: "w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent",
                        r#type: "text",
                        placeholder: "输入房间名称",
                        value: "{room_name}",
                        oninput: move |evt| room_name.set(evt.value())
                    }
                }
            }
            
            // Agent Selection
            div {
                class: "px-6 mb-6",
                div {
                    class: "bg-white rounded-2xl shadow-lg p-6",
                    h3 {
                        class: "text-lg font-semibold text-gray-800 mb-4",
                        "选择 AI 助手"
                    }
                    div {
                        class: "grid grid-cols-2 gap-3",
                        for agent_type in agent_types {
                            AgentCard {
                                agent_type: agent_type.clone(),
                                selected: selected_agents().contains(&agent_type.display_name().to_string()),
                                on_toggle: move |agent| {
                                    let mut agents = selected_agents();
                                    let agent_name = agent.display_name().to_string();
                                    if agents.contains(&agent_name) {
                                        agents.retain(|a| a != &agent_name);
                                    } else {
                                        agents.push(agent_name);
                                    }
                                    selected_agents.set(agents);
                                }
                            }
                        }
                    }
                }
            }
            
            // Connect Button
            div {
                class: "px-6 mt-auto mb-8",
                button {
                    class: "w-full bg-gradient-to-r from-blue-500 to-blue-600 text-white font-bold py-4 rounded-full shadow-lg hover:shadow-xl transform transition hover:scale-105",
                    disabled: selected_agents().is_empty(),
                    onclick: move |_| {
                        on_connect.call((room_name(), selected_agents()));
                    },
                    div {
                        class: "flex items-center justify-center",
                        svg {
                            class: "w-6 h-6 mr-2",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M3 5a2 2 0 012-2h3.28a1 1 0 01.948.684l1.498 4.493a1 1 0 01-.502 1.21l-2.257 1.13a11.042 11.042 0 005.516 5.516l1.13-2.257a1 1 0 011.21-.502l4.493 1.498a1 1 0 01.684.949V19a2 2 0 01-2 2h-1C9.716 21 3 14.284 3 6V5z"
                            }
                        }
                        "开始连接"
                    }
                }
            }
        }
    }
}

#[component]
fn AgentCard(
    agent_type: AgentType,
    selected: bool,
    on_toggle: EventHandler<AgentType>
) -> Element {
    rsx! {
        button {
            class: if selected {
                "p-4 rounded-xl border-2 border-blue-500 bg-blue-50 transition-all"
            } else {
                "p-4 rounded-xl border-2 border-gray-200 bg-white hover:border-blue-300 transition-all"
            },
            onclick: move |_| on_toggle.call(agent_type.clone()),
            
            div {
                class: "text-3xl mb-2",
                {agent_type.icon()}
            }
            div {
                class: "text-sm font-medium text-gray-800",
                {agent_type.display_name()}
            }
            if selected {
                div {
                    class: "mt-2",
                    svg {
                        class: "w-5 h-5 text-blue-500 mx-auto",
                        fill: "currentColor",
                        view_box: "0 0 20 20",
                        path {
                            fill_rule: "evenodd",
                            d: "M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z",
                            clip_rule: "evenodd"
                        }
                    }
                }
            }
        }
    }
}
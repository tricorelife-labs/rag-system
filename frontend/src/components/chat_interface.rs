use dioxus::prelude::*;
use crate::services::api_client::{ApiClient, ChatMessage};

#[component]
pub fn ChatInterface(api_client: Signal<ApiClient>) -> Element {
    let messages = use_signal(|| Vec::<ChatMessage>::new());
    let input_text = use_signal(|| String::new());
    let is_loading = use_signal(|| false);
    let use_context = use_signal(|| true);
    
    let send_message = move |_| {
        let text = input_text().clone();
        if text.is_empty() {
            return;
        }
        
        spawn(async move {
            is_loading.set(true);
            
            let user_msg = ChatMessage {
                role: "user".to_string(),
                content: text.clone(),
            };
            messages.write().push(user_msg);
            
            input_text.set(String::new());
            
            match api_client().send_chat(text, use_context()).await {
                Ok(response) => {
                    let ai_msg = ChatMessage {
                        role: "assistant".to_string(),
                        content: response,
                    };
                    messages.write().push(ai_msg);
                }
                Err(e) => {
                    let error_msg = ChatMessage {
                        role: "error".to_string(),
                        content: format!("Error: {}", e),
                    };
                    messages.write().push(error_msg);
                }
            }
            
            is_loading.set(false);
        });
    };
    
    rsx! {
        div {
            class: "bg-white shadow rounded-lg",
            div {
                class: "px-4 py-5 sm:p-6",
                div {
                    class: "flex justify-between items-center mb-4",
                    h3 {
                        class: "text-lg leading-6 font-medium text-gray-900",
                        "Chat Interface"
                    }
                    label {
                        class: "flex items-center",
                        input {
                            r#type: "checkbox",
                            class: "mr-2",
                            checked: use_context(),
                            onchange: move |evt| use_context.set(evt.checked())
                        }
                        span {
                            class: "text-sm text-gray-600",
                            "Use context"
                        }
                    }
                }
                
                div {
                    class: "border rounded-lg p-4 h-96 overflow-y-auto mb-4 bg-gray-50",
                    if messages().is_empty() {
                        div {
                            class: "text-center text-gray-500 mt-8",
                            "Start a conversation..."
                        }
                    } else {
                        for msg in messages() {
                            div {
                                class: match msg.role.as_str() {
                                    "user" => "mb-4 text-right",
                                    "assistant" => "mb-4 text-left",
                                    _ => "mb-4 text-center"
                                },
                                div {
                                    class: match msg.role.as_str() {
                                        "user" => "inline-block p-3 rounded-lg bg-blue-500 text-white",
                                        "assistant" => "inline-block p-3 rounded-lg bg-gray-200 text-gray-800",
                                        _ => "inline-block p-3 rounded-lg bg-red-100 text-red-800"
                                    },
                                    {msg.content}
                                }
                            }
                        }
                    }
                    
                    if is_loading() {
                        div {
                            class: "text-center",
                            div {
                                class: "inline-block animate-pulse",
                                "AI is thinking..."
                            }
                        }
                    }
                }
                
                div {
                    class: "flex space-x-2",
                    input {
                        class: "flex-1 rounded-md border-gray-300 shadow-sm focus:border-indigo-500 focus:ring-indigo-500",
                        r#type: "text",
                        placeholder: "Type your message...",
                        value: "{input_text}",
                        oninput: move |evt| input_text.set(evt.value()),
                        onkeypress: move |evt| {
                            if evt.key() == "Enter" {
                                send_message(evt);
                            }
                        },
                        disabled: is_loading()
                    }
                    button {
                        class: "inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md shadow-sm text-white bg-indigo-600 hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-indigo-500",
                        onclick: send_message,
                        disabled: is_loading(),
                        "Send"
                    }
                }
            }
        }
    }
}
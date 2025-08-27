use dioxus::prelude::*;

mod components;
mod services;

use components::{FileUpload, ChatInterface, DocumentList};
use services::api_client::ApiClient;

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let mut api_client = use_signal(|| ApiClient::new("http://localhost:8080".to_string()));
    let mut current_tab = use_signal(|| "chat");
    
    rsx! {
        div {
            class: "min-h-screen bg-gray-50",
            
            nav {
                class: "bg-white shadow-sm border-b",
                div {
                    class: "max-w-7xl mx-auto px-4 sm:px-6 lg:px-8",
                    div {
                        class: "flex justify-between h-16",
                        div {
                            class: "flex",
                            div {
                                class: "flex-shrink-0 flex items-center",
                                h1 {
                                    class: "text-xl font-bold text-gray-900",
                                    "RAG System"
                                }
                            }
                            div {
                                class: "hidden sm:ml-6 sm:flex sm:space-x-8",
                                button {
                                    class: if current_tab() == "chat" { 
                                        "border-indigo-500 text-gray-900 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    } else {
                                        "border-transparent text-gray-500 hover:border-gray-300 hover:text-gray-700 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    },
                                    onclick: move |_| current_tab.set("chat"),
                                    "Chat"
                                }
                                button {
                                    class: if current_tab() == "upload" {
                                        "border-indigo-500 text-gray-900 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    } else {
                                        "border-transparent text-gray-500 hover:border-gray-300 hover:text-gray-700 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    },
                                    onclick: move |_| current_tab.set("upload"),
                                    "Upload"
                                }
                                button {
                                    class: if current_tab() == "documents" {
                                        "border-indigo-500 text-gray-900 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    } else {
                                        "border-transparent text-gray-500 hover:border-gray-300 hover:text-gray-700 inline-flex items-center px-1 pt-1 border-b-2 text-sm font-medium"
                                    },
                                    onclick: move |_| current_tab.set("documents"),
                                    "Documents"
                                }
                            }
                        }
                    }
                }
            }
            
            main {
                class: "max-w-7xl mx-auto py-6 sm:px-6 lg:px-8",
                match current_tab().as_str() {
                    "chat" => rsx! { ChatInterface { api_client: api_client } },
                    "upload" => rsx! { FileUpload { api_client: api_client } },
                    "documents" => rsx! { DocumentList { api_client: api_client } },
                    _ => rsx! { div { "Unknown tab" } }
                }
            }
        }
    }
}
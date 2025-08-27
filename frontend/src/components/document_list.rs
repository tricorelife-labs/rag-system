use dioxus::prelude::*;
use crate::services::api_client::ApiClient;

#[component]
pub fn DocumentList(api_client: Signal<ApiClient>) -> Element {
    let documents = use_signal(|| Vec::<String>::new());
    let is_loading = use_signal(|| false);
    
    use_effect(move || {
        spawn(async move {
            is_loading.set(true);
            match api_client().get_documents().await {
                Ok(docs) => documents.set(docs),
                Err(e) => {
                    tracing::error!("Failed to load documents: {}", e);
                }
            }
            is_loading.set(false);
        });
    });
    
    rsx! {
        div {
            class: "bg-white shadow rounded-lg",
            div {
                class: "px-4 py-5 sm:p-6",
                h3 {
                    class: "text-lg leading-6 font-medium text-gray-900 mb-4",
                    "Document Collections"
                }
                
                if is_loading() {
                    div {
                        class: "text-center py-8",
                        div {
                            class: "inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-gray-900"
                        }
                    }
                } else if documents().is_empty() {
                    div {
                        class: "text-center py-8 text-gray-500",
                        "No documents uploaded yet"
                    }
                } else {
                    div {
                        class: "space-y-2",
                        for doc in documents() {
                            div {
                                class: "border rounded-lg p-3 hover:bg-gray-50",
                                div {
                                    class: "flex items-center justify-between",
                                    span {
                                        class: "font-medium text-gray-900",
                                        {doc.clone()}
                                    }
                                    button {
                                        class: "text-sm text-indigo-600 hover:text-indigo-500",
                                        "View"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
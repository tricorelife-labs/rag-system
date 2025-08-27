use dioxus::prelude::*;
use crate::services::api_client::ApiClient;

#[component]
pub fn FileUpload(api_client: Signal<ApiClient>) -> Element {
    let upload_status = use_signal(|| String::new());
    let is_uploading = use_signal(|| false);
    
    let handle_file_upload = move |evt: Event<FormData>| {
        spawn(async move {
            is_uploading.set(true);
            upload_status.set("Uploading...".to_string());
            
            if let Some(files) = evt.files() {
                for file_name in files.files() {
                    if let Some(file_data) = files.read_file(&file_name).await {
                        match api_client().upload_file(file_name.clone(), file_data).await {
                            Ok(_) => {
                                upload_status.set(format!("Successfully uploaded: {}", file_name));
                            }
                            Err(e) => {
                                upload_status.set(format!("Error uploading {}: {}", file_name, e));
                            }
                        }
                    }
                }
            }
            
            is_uploading.set(false);
        });
    };
    
    rsx! {
        div {
            class: "bg-white overflow-hidden shadow rounded-lg",
            div {
                class: "px-4 py-5 sm:p-6",
                h3 {
                    class: "text-lg leading-6 font-medium text-gray-900 mb-4",
                    "Upload Documents"
                }
                
                div {
                    class: "mt-1 flex justify-center px-6 pt-5 pb-6 border-2 border-gray-300 border-dashed rounded-md",
                    div {
                        class: "space-y-1 text-center",
                        svg {
                            class: "mx-auto h-12 w-12 text-gray-400",
                            stroke: "currentColor",
                            fill: "none",
                            view_box: "0 0 48 48",
                            path {
                                d: "M28 8H12a4 4 0 00-4 4v20m32-12v8m0 0v8a4 4 0 01-4 4H12a4 4 0 01-4-4v-4m32-4l-3.172-3.172a4 4 0 00-5.656 0L28 28M8 32l9.172-9.172a4 4 0 015.656 0L28 28m0 0l4 4m4-24h8m-4-4v8m-12 4h.02",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round"
                            }
                        }
                        div {
                            class: "flex text-sm text-gray-600",
                            label {
                                class: "relative cursor-pointer bg-white rounded-md font-medium text-indigo-600 hover:text-indigo-500 focus-within:outline-none focus-within:ring-2 focus-within:ring-offset-2 focus-within:ring-indigo-500",
                                input {
                                    r#type: "file",
                                    class: "sr-only",
                                    multiple: true,
                                    onchange: handle_file_upload,
                                    disabled: is_uploading()
                                }
                                span { "Upload files" }
                            }
                            p {
                                class: "pl-1",
                                "or drag and drop"
                            }
                        }
                        p {
                            class: "text-xs text-gray-500",
                            "PDF, TXT, MD up to 10MB"
                        }
                    }
                }
                
                if !upload_status().is_empty() {
                    div {
                        class: "mt-4 p-4 rounded-md",
                        class: if upload_status().contains("Error") {
                            "bg-red-50 text-red-800"
                        } else {
                            "bg-green-50 text-green-800"
                        },
                        {upload_status()}
                    }
                }
            }
        }
    }
}
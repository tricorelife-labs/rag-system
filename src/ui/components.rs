use dioxus::prelude::*;

#[component]
pub fn LoadingSpinner() -> Element {
    rsx! {
        div {
            class: "inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500"
        }
    }
}

#[component]
pub fn ErrorMessage(message: String) -> Element {
    rsx! {
        div {
            class: "bg-red-100 border border-red-400 text-red-700 px-4 py-3 rounded relative",
            role: "alert",
            strong { class: "font-bold", "错误! " }
            span { class: "block sm:inline", {message} }
        }
    }
}

#[component]
pub fn Badge(text: String, color: String) -> Element {
    let bg_class = match color.as_str() {
        "blue" => "bg-blue-100 text-blue-800",
        "green" => "bg-green-100 text-green-800",
        "red" => "bg-red-100 text-red-800",
        "yellow" => "bg-yellow-100 text-yellow-800",
        _ => "bg-gray-100 text-gray-800",
    };
    
    rsx! {
        span {
            class: format!("px-2 inline-flex text-xs leading-5 font-semibold rounded-full {}", bg_class),
            {text}
        }
    }
}

#[component]
pub fn ConnectionStatus(connected: bool) -> Element {
    rsx! {
        div {
            class: "flex items-center space-x-2",
            div {
                class: if connected {
                    "h-3 w-3 bg-green-500 rounded-full animate-pulse"
                } else {
                    "h-3 w-3 bg-red-500 rounded-full"
                }
            }
            span {
                class: "text-sm text-gray-600",
                if connected { "已连接" } else { "未连接" }
            }
        }
    }
}
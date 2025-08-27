use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    message: String,
    session_id: Option<String>,
    use_context: bool,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    response: String,
    session_id: String,
    context_used: Vec<String>,
}

impl ApiClient {
    pub fn new(base_url: String) -> Self {
        Self { base_url }
    }
    
    pub async fn upload_file(&self, filename: String, data: Vec<u8>) -> Result<(), String> {
        let form = web_sys::FormData::new().map_err(|e| format!("{:?}", e))?;
        
        let array = js_sys::Uint8Array::from(&data[..]);
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(
            &js_sys::Array::of1(&array),
            web_sys::BlobPropertyBag::new().type_("application/octet-stream"),
        ).map_err(|e| format!("{:?}", e))?;
        
        form.append_with_blob_and_filename("file", &blob, &filename)
            .map_err(|e| format!("{:?}", e))?;
        
        let client = reqwest::Client::new();
        let response = client
            .post(&format!("{}/api/upload", self.base_url))
            .body(reqwest::Body::from(data))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        if response.status().is_success() {
            Ok(())
        } else {
            Err(format!("Upload failed: {}", response.status()))
        }
    }
    
    pub async fn send_chat(&self, message: String, use_context: bool) -> Result<String, String> {
        let request = ChatRequest {
            message,
            session_id: None,
            use_context,
        };
        
        let client = reqwest::Client::new();
        let response = client
            .post(&format!("{}/api/chat", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        if response.status().is_success() {
            let chat_response: ChatResponse = response.json().await.map_err(|e| e.to_string())?;
            Ok(chat_response.response)
        } else {
            Err(format!("Chat failed: {}", response.status()))
        }
    }
    
    pub async fn get_documents(&self) -> Result<Vec<String>, String> {
        let client = reqwest::Client::new();
        let response = client
            .get(&format!("{}/api/documents", self.base_url))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        if response.status().is_success() {
            let docs: Vec<String> = response.json().await.map_err(|e| e.to_string())?;
            Ok(docs)
        } else {
            Err(format!("Failed to get documents: {}", response.status()))
        }
    }
}
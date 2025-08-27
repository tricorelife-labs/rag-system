use anyhow::Result;
use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::env;
use tracing::info;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatHistory {
    pub session_id: String,
    pub messages: Vec<HistoryMessage>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryMessage {
    pub role: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: Option<serde_json::Value>,
}

pub struct MemUService {
    client: Client,
    endpoint: String,
    api_key: Option<String>,
}

impl MemUService {
    pub async fn new() -> Result<Self> {
        let endpoint = env::var("MEMU_ENDPOINT")
            .unwrap_or_else(|_| "http://localhost:8081".to_string());
        
        let api_key = env::var("MEMU_API_KEY").ok();
        
        info!("Initializing memU service at {}", endpoint);
        
        Ok(Self {
            client: Client::new(),
            endpoint,
            api_key,
        })
    }
    
    pub async fn save_message(
        &self,
        session_id: &str,
        role: &str,
        content: &str,
        metadata: Option<serde_json::Value>,
    ) -> Result<()> {
        let message = HistoryMessage {
            role: role.to_string(),
            content: content.to_string(),
            timestamp: chrono::Utc::now(),
            metadata,
        };
        
        let mut request = self.client
            .post(format!("{}/api/sessions/{}/messages", self.endpoint, session_id))
            .json(&message);
        
        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", key));
        }
        
        let response = request.send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to save message to memU: {}", response.status());
        }
        
        Ok(())
    }
    
    pub async fn get_history(&self, session_id: &str, limit: usize) -> Result<Vec<HistoryMessage>> {
        let mut request = self.client
            .get(format!("{}/api/sessions/{}/messages?limit={}", 
                self.endpoint, session_id, limit));
        
        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", key));
        }
        
        let response = request.send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to get history from memU: {}", response.status());
        }
        
        let history: Vec<HistoryMessage> = response.json().await?;
        Ok(history)
    }
    
    pub async fn search_similar_sessions(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<String>> {
        let mut request = self.client
            .post(format!("{}/api/search", self.endpoint))
            .json(&serde_json::json!({
                "query": query,
                "limit": limit,
                "type": "session"
            }));
        
        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", key));
        }
        
        let response = request.send().await?;
        
        if !response.status().is_success() {
            // If memU is not available, return empty results
            return Ok(Vec::new());
        }
        
        let sessions: Vec<String> = response.json().await?;
        Ok(sessions)
    }
}
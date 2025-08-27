use anyhow::Result;
use tracing::info;

pub struct LLMService {
    use_api: bool,
    api_key: Option<String>,
}

impl LLMService {
    pub async fn new() -> Result<Self> {
        let use_api = std::env::var("USE_EXTERNAL_API")
            .unwrap_or_else(|_| "false".to_string())
            .parse::<bool>()
            .unwrap_or(false);
        
        let api_key = std::env::var("LLM_API_KEY").ok();
        
        if !use_api {
            info!("Initializing local Mistral.rs model");
            // Local model initialization will be done lazily
        } else {
            info!("Using external LLM API");
        }
        
        Ok(Self {
            use_api,
            api_key,
        })
    }
    
    pub async fn generate(&self, prompt: &str) -> Result<String> {
        if self.use_api {
            self.generate_via_api(prompt).await
        } else {
            self.generate_local(prompt).await
        }
    }
    
    async fn generate_local(&self, prompt: &str) -> Result<String> {
        // For now, return a placeholder response
        // Full mistral.rs implementation would require model download
        Ok(format!("Local model response to: {}", prompt))
    }
    
    async fn generate_via_api(&self, prompt: &str) -> Result<String> {
        let client = reqwest::Client::new();
        let api_key = self.api_key.as_ref()
            .ok_or_else(|| anyhow::anyhow!("API key not configured"))?;
        
        let response = client
            .post("https://api.mistral.ai/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&serde_json::json!({
                "model": "mistral-small-latest",
                "messages": [
                    {"role": "user", "content": prompt}
                ],
                "temperature": 0.7,
                "max_tokens": 1000
            }))
            .send()
            .await?;
        
        let json: serde_json::Value = response.json().await?;
        let content = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("No response")
            .to_string();
        
        Ok(content)
    }
}
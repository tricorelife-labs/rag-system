use anyhow::Result;
use fluvio::{Fluvio, RecordKey};
use tracing::info;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct FileProcessingMessage {
    pub file_id: String,
    pub action: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct QueueService {
    fluvio: Option<Fluvio>,
}

impl QueueService {
    pub async fn new() -> Result<Self> {
        if std::env::var("FLUVIO_ENABLED").unwrap_or_else(|_| "false".to_string()) == "true" {
            info!("Connecting to Fluvio");
            
            match Fluvio::connect().await {
                Ok(fluvio) => {
                    info!("Connected to Fluvio successfully");
                    
                    Ok(Self {
                        fluvio: Some(fluvio),
                    })
                }
                Err(e) => {
                    info!("Failed to connect to Fluvio, running without queue: {}", e);
                    Ok(Self {
                        fluvio: None,
                    })
                }
            }
        } else {
            info!("Fluvio disabled, running without queue");
            Ok(Self {
                fluvio: None,
            })
        }
    }
    
    pub async fn send_file_for_processing(&self, file_id: &str) -> Result<()> {
        let message = FileProcessingMessage {
            file_id: file_id.to_string(),
            action: "process".to_string(),
            timestamp: chrono::Utc::now(),
        };
        
        if let Some(fluvio) = &self.fluvio {
            let json = serde_json::to_string(&message)?;
            let producer = fluvio.topic_producer("document-processing").await?;
            producer.send(RecordKey::NULL, json).await?;
            info!("Sent file {} to processing queue", file_id);
        } else {
            info!("Queue disabled, processing file {} directly", file_id);
        }
        
        Ok(())
    }
}
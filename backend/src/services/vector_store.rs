use anyhow::Result;
use qdrant_client::prelude::*;
use qdrant_client::qdrant::vectors_config::Config;
use qdrant_client::qdrant::{CreateCollection, VectorParams, VectorsConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
pub struct Document {
    pub id: String,
    pub content: String,
    pub metadata: HashMap<String, String>,
}

pub struct VectorStore {
    client: QdrantClient,
}

impl VectorStore {
    pub async fn new() -> Result<Self> {
        let qdrant_url = std::env::var("QDRANT_URL")
            .unwrap_or_else(|_| "http://localhost:6333".to_string());
        
        info!("Connecting to Qdrant at {}", qdrant_url);
        
        let client = QdrantClient::from_url(&qdrant_url).build()?;
        
        Ok(Self { client })
    }
    
    pub async fn create_collection(&self, name: &str, vector_size: u64) -> Result<()> {
        let vectors_config = VectorsConfig {
            config: Some(Config::Params(VectorParams {
                size: vector_size,
                distance: Distance::Cosine as i32,
                hnsw_config: None,
                quantization_config: None,
                on_disk: None,
                datatype: None,
                multivector_config: None,
            })),
        };
        
        self.client
            .create_collection(&CreateCollection {
                collection_name: name.to_string(),
                vectors_config: Some(vectors_config),
                ..Default::default()
            })
            .await?;
        
        info!("Created collection: {}", name);
        Ok(())
    }
    
    pub async fn add_document(
        &self,
        collection: &str,
        content: &str,
        embedding: &[f32],
    ) -> Result<String> {
        let id = Uuid::new_v4();
        
        let payload: Payload = serde_json::json!({
            "content": content,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        })
        .as_object()
        .unwrap()
        .clone()
        .into();
        
        let points = vec![PointStruct::new(
            id.to_string(),
            embedding.to_vec(),
            payload,
        )];
        
        self.client
            .upsert_points(collection.to_string(), None, points, None)
            .await?;
        
        Ok(id.to_string())
    }
    
    pub async fn search(
        &self,
        _query: &str,
        _limit: u64,
    ) -> Result<Vec<Document>> {
        // This would typically use the embedding service to convert query to vector
        // For now, returning empty results
        Ok(Vec::new())
    }
    
    pub async fn list_collections(&self) -> Result<Vec<String>> {
        let collections = self.client.list_collections().await?;
        
        Ok(collections
            .collections
            .into_iter()
            .map(|c| c.name)
            .collect())
    }
}
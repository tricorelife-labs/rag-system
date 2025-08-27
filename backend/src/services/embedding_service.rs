use anyhow::Result;
use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};
use tracing::info;

pub struct EmbeddingService {
    model: TextEmbedding,
}

impl EmbeddingService {
    pub async fn new() -> Result<Self> {
        info!("Initializing embedding service with fast-embeddings");
        
        let model = TextEmbedding::try_new(
            InitOptions::new(EmbeddingModel::AllMiniLML6V2)
                .with_show_download_progress(true)
        )?;
        
        Ok(Self { model })
    }
    
    pub async fn embed_text(&self, text: &str) -> Result<Vec<f32>> {
        let embeddings = self.model
            .embed(vec![text], None)?;
        
        Ok(embeddings.into_iter().next().unwrap_or_default())
    }
    
    pub async fn embed_batch(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>> {
        let embeddings = self.model
            .embed(texts, None)?;
        
        Ok(embeddings)
    }
}
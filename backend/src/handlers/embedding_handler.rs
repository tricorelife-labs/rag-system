use actix_web::{web, HttpResponse, Result, error::ErrorInternalServerError};
use serde::{Deserialize, Serialize};

use crate::AppState;

#[derive(Deserialize)]
pub struct EmbeddingRequest {
    pub text: String,
    pub collection: Option<String>,
}

#[derive(Serialize)]
pub struct EmbeddingResponse {
    pub embedding: Vec<f32>,
    pub dimension: usize,
}

pub async fn create_embedding(
    req: web::Json<EmbeddingRequest>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let embedding = data.embedding_service
        .embed_text(&req.text)
        .await
        .map_err(ErrorInternalServerError)?;
    
    if let Some(collection) = &req.collection {
        data.vector_store
            .add_document(collection, &req.text, &embedding)
            .await
            .map_err(ErrorInternalServerError)?;
    }
    
    Ok(HttpResponse::Ok().json(EmbeddingResponse {
        dimension: embedding.len(),
        embedding,
    }))
}
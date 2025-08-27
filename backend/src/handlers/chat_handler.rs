use actix_web::{web, HttpResponse, Result, error::ErrorInternalServerError};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::AppState;

#[derive(Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub session_id: Option<String>,
    pub use_context: bool,
}

#[derive(Serialize)]
pub struct ChatResponse {
    pub response: String,
    pub session_id: String,
    pub context_used: Vec<String>,
}

pub async fn chat(
    req: web::Json<ChatRequest>,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let session_id = req.session_id.clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    
    info!("Chat request for session: {}", session_id);
    
    let mut context = Vec::new();
    
    if req.use_context {
        let relevant_docs = data.vector_store
            .search(&req.message, 5)
            .await
            .map_err(ErrorInternalServerError)?;
        
        for doc in relevant_docs {
            context.push(doc.content);
        }
    }
    
    let prompt = if context.is_empty() {
        req.message.clone()
    } else {
        format!(
            "Context:\n{}\n\nQuestion: {}",
            context.join("\n"),
            req.message
        )
    };
    
    let response = data.llm_service.generate(&prompt).await
        .map_err(ErrorInternalServerError)?;
    
    Ok(HttpResponse::Ok().json(ChatResponse {
        response,
        session_id,
        context_used: context,
    }))
}
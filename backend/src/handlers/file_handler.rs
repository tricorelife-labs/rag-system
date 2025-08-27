use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Result, error::ErrorInternalServerError};
use futures::TryStreamExt;
use serde::{Deserialize, Serialize};
use std::io::Write;
use uuid::Uuid;
use tracing::info;

use crate::AppState;

#[derive(Serialize, Deserialize)]
pub struct FileUploadResponse {
    pub id: String,
    pub filename: String,
    pub size: usize,
    pub status: String,
}

pub async fn upload_file(
    mut payload: Multipart,
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let mut files = Vec::new();
    
    while let Some(mut field) = payload.try_next().await? {
        let content_disposition = field.content_disposition();
        let filename = content_disposition
            .and_then(|cd| cd.get_filename())
            .map_or_else(|| Uuid::new_v4().to_string(), String::from);
        
        let file_id = Uuid::new_v4().to_string();
        let filepath = format!("./uploads/{}", file_id);
        
        std::fs::create_dir_all("./uploads")?;
        
        let mut f = web::block(move || std::fs::File::create(filepath))
            .await??;
        
        let mut size = 0;
        while let Some(chunk) = field.try_next().await? {
            size += chunk.len();
            f = web::block(move || f.write_all(&chunk).map(|_| f)).await??;
        }
        
        info!("File uploaded: {} ({})", filename, file_id);
        
        data.queue_service.send_file_for_processing(&file_id).await
            .map_err(ErrorInternalServerError)?;
        
        files.push(FileUploadResponse {
            id: file_id,
            filename,
            size,
            status: "processing".to_string(),
        });
    }
    
    Ok(HttpResponse::Ok().json(files))
}

pub async fn list_documents(
    data: web::Data<AppState>,
) -> Result<HttpResponse> {
    let documents = data.vector_store.list_collections().await
        .map_err(ErrorInternalServerError)?;
    Ok(HttpResponse::Ok().json(documents))
}
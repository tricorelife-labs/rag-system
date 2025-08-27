use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use anyhow::Result;
use dotenv::dotenv;
use std::env;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod handlers;
mod models;
mod services;
mod utils;

use handlers::{file_handler, chat_handler, embedding_handler};
use services::{embedding_service::EmbeddingService, llm_service::LLMService, queue_service::QueueService, vector_store::VectorStore, memu_service::MemUService};

pub struct AppState {
    pub embedding_service: EmbeddingService,
    pub llm_service: LLMService,
    pub queue_service: QueueService,
    pub vector_store: VectorStore,
    pub memu_service: MemUService,
}

#[actix_web::main]
async fn main() -> Result<()> {
    dotenv().ok();
    
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;
    
    info!("Starting RAG Backend Server");
    
    let embedding_service = EmbeddingService::new().await?;
    let llm_service = LLMService::new().await?;
    let queue_service = QueueService::new().await?;
    let vector_store = VectorStore::new().await?;
    let memu_service = MemUService::new().await?;
    
    let app_state = web::Data::new(AppState {
        embedding_service,
        llm_service,
        queue_service,
        vector_store,
        memu_service,
    });
    
    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    
    info!("Server listening on: {}", bind_addr);
    
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .app_data(web::PayloadConfig::new(100 * 1024 * 1024)) // 100MB max
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header()
                    .max_age(3600),
            )
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    .route("/upload", web::post().to(file_handler::upload_file))
                    .route("/chat", web::post().to(chat_handler::chat))
                    .route("/embeddings", web::post().to(embedding_handler::create_embedding))
                    .route("/documents", web::get().to(file_handler::list_documents))
                    .route("/health", web::get().to(handlers::health_check))
            )
    })
    .bind(&bind_addr)?
    .run()
    .await?;
    
    Ok(())
}
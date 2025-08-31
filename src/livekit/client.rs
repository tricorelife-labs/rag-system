use anyhow::Result;
use livekit::prelude::*;
use livekit::RoomOptions;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};

#[derive(Clone)]
pub struct LiveKitClient {
    room: Arc<RwLock<Room>>,
    url: String,
    token: String,
}

impl LiveKitClient {
    pub async fn connect(room_name: &str) -> Result<Self> {
        let url = std::env::var("LIVEKIT_URL")
            .unwrap_or_else(|_| "wss://your-livekit-server.com".to_string());
        
        let token = Self::generate_token(room_name).await?;
        
        let room = Room::connect(&url, &token, RoomOptions::default()).await?;
        
        info!("成功连接到 LiveKit 房间: {}", room_name);
        
        Ok(Self {
            room: Arc::new(RwLock::new(room)),
            url,
            token,
        })
    }
    
    async fn generate_token(room_name: &str) -> Result<String> {
        use livekit_api::access_token::{AccessToken, VideoGrants};
        
        let api_key = std::env::var("LIVEKIT_API_KEY")
            .unwrap_or_else(|_| "your_api_key".to_string());
        let api_secret = std::env::var("LIVEKIT_API_SECRET")
            .unwrap_or_else(|_| "your_api_secret".to_string());
        
        let grants = VideoGrants {
            room_join: true,
            room: room_name.to_string(),
            can_publish: true,
            can_subscribe: true,
            can_publish_data: true,
            ..Default::default()
        };
        
        let token = AccessToken::with_api_key(&api_key, &api_secret)
            .with_identity("mobile_user")
            .with_name("AI Assistant User")
            .with_grants(grants)
            .to_jwt()?;
        
        Ok(token)
    }
    
    pub async fn publish_audio(&self, track: LocalAudioTrack) -> Result<()> {
        let room = self.room.read().await;
        room.local_participant()
            .publish_audio_track(track)
            .await?;
        Ok(())
    }
    
    pub async fn publish_video(&self, track: LocalVideoTrack) -> Result<()> {
        let room = self.room.read().await;
        room.local_participant()
            .publish_video_track(track)
            .await?;
        Ok(())
    }
    
    pub async fn send_data(&self, data: Vec<u8>, reliable: bool) -> Result<()> {
        let room = self.room.read().await;
        let options = DataPacketOptions {
            reliable,
            ..Default::default()
        };
        room.local_participant()
            .publish_data(DataPacket {
                payload: data.into(),
                ..Default::default()
            }, options)
            .await?;
        Ok(())
    }
    
    pub async fn disconnect(&self) -> Result<()> {
        let room = self.room.write().await;
        room.close().await?;
        info!("已断开 LiveKit 连接");
        Ok(())
    }
    
    pub async fn get_participants(&self) -> Vec<String> {
        let room = self.room.read().await;
        room.remote_participants()
            .values()
            .map(|p| p.identity().to_string())
            .collect()
    }
}
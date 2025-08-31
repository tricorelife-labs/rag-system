use anyhow::Result;
use livekit::prelude::*;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug};

pub struct RoomManager {
    room: Arc<RwLock<Room>>,
    room_name: String,
    participants: Arc<RwLock<Vec<RemoteParticipant>>>,
}

impl RoomManager {
    pub fn new(room: Room, room_name: String) -> Self {
        Self {
            room: Arc::new(RwLock::new(room)),
            room_name,
            participants: Arc::new(RwLock::new(Vec::new())),
        }
    }
    
    pub async fn setup_event_handlers(&self) {
        let room = self.room.read().await;
        let participants = self.participants.clone();
        
        room.on_participant_connected(move |participant| {
            let participants = participants.clone();
            tokio::spawn(async move {
                info!("参与者已连接: {}", participant.identity());
                let mut parts = participants.write().await;
                parts.push(participant);
            });
        });
        
        room.on_participant_disconnected(|participant| {
            info!("参与者已断开: {}", participant.identity());
        });
        
        room.on_data_received(|data, participant, _| {
            debug!("收到数据来自 {}: {} bytes", 
                participant.map(|p| p.identity()).unwrap_or("unknown"),
                data.payload.len()
            );
        });
        
        room.on_track_subscribed(|track, publication, participant| {
            info!("订阅轨道 {} 来自 {}", 
                publication.sid(),
                participant.identity()
            );
        });
    }
    
    pub async fn get_room_info(&self) -> RoomInfo {
        let room = self.room.read().await;
        RoomInfo {
            name: self.room_name.clone(),
            sid: room.sid().map(|s| s.to_string()),
            local_participant: room.local_participant().identity().to_string(),
            participant_count: room.remote_participants().len(),
        }
    }
    
    pub async fn mute_audio(&self, muted: bool) -> Result<()> {
        let room = self.room.read().await;
        room.local_participant()
            .set_microphone_enabled(!muted)
            .await?;
        Ok(())
    }
    
    pub async fn mute_video(&self, muted: bool) -> Result<()> {
        let room = self.room.read().await;
        room.local_participant()
            .set_camera_enabled(!muted)
            .await?;
        Ok(())
    }
    
    pub async fn switch_camera(&self) -> Result<()> {
        info!("切换摄像头");
        Ok(())
    }
    
    pub async fn send_message(&self, message: String) -> Result<()> {
        let data = serde_json::json!({
            "type": "chat",
            "message": message,
            "timestamp": chrono::Utc::now().timestamp(),
        });
        
        let room = self.room.read().await;
        room.local_participant()
            .publish_data(DataPacket {
                payload: serde_json::to_vec(&data)?.into(),
                ..Default::default()
            }, DataPacketOptions::default())
            .await?;
        
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RoomInfo {
    pub name: String,
    pub sid: Option<String>,
    pub local_participant: String,
    pub participant_count: usize,
}
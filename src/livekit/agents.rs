use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentType {
    Vision,      // 视觉识别 Agent
    Voice,       // 语音交互 Agent
    Recognition, // 场景识别 Agent
    Translation, // 翻译 Agent
    Assistant,   // 通用助手 Agent
}

impl AgentType {
    pub fn display_name(&self) -> &str {
        match self {
            AgentType::Vision => "视觉助手",
            AgentType::Voice => "语音助手",
            AgentType::Recognition => "识别助手",
            AgentType::Translation => "翻译助手",
            AgentType::Assistant => "通用助手",
        }
    }
    
    pub fn icon(&self) -> &str {
        match self {
            AgentType::Vision => "👁",
            AgentType::Voice => "🎤",
            AgentType::Recognition => "🔍",
            AgentType::Translation => "🌐",
            AgentType::Assistant => "🤖",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Agent {
    pub agent_type: AgentType,
    pub participant_id: String,
    pub is_active: bool,
    pub capabilities: Vec<String>,
}

impl Agent {
    pub fn new(agent_type: AgentType, participant_id: String) -> Self {
        let capabilities = match &agent_type {
            AgentType::Vision => vec![
                "图像识别".to_string(),
                "物体检测".to_string(),
                "场景分析".to_string(),
            ],
            AgentType::Voice => vec![
                "语音识别".to_string(),
                "语音合成".to_string(),
                "对话管理".to_string(),
            ],
            AgentType::Recognition => vec![
                "文字识别".to_string(),
                "人脸识别".to_string(),
                "手势识别".to_string(),
            ],
            AgentType::Translation => vec![
                "实时翻译".to_string(),
                "多语言支持".to_string(),
                "文档翻译".to_string(),
            ],
            AgentType::Assistant => vec![
                "问答服务".to_string(),
                "任务执行".to_string(),
                "智能推荐".to_string(),
            ],
        };
        
        Self {
            agent_type,
            participant_id,
            is_active: false,
            capabilities,
        }
    }
    
    pub fn activate(&mut self) {
        self.is_active = true;
        info!("激活 {} Agent", self.agent_type.display_name());
    }
    
    pub fn deactivate(&mut self) {
        self.is_active = false;
        info!("停用 {} Agent", self.agent_type.display_name());
    }
}

pub struct AgentManager {
    agents: HashMap<String, Agent>,
    active_agents: Vec<String>,
}

impl AgentManager {
    pub fn new() -> Self {
        Self {
            agents: HashMap::new(),
            active_agents: Vec::new(),
        }
    }
    
    pub fn register_agent(&mut self, agent: Agent) -> Result<()> {
        let id = agent.participant_id.clone();
        info!("注册 {} Agent: {}", agent.agent_type.display_name(), id);
        self.agents.insert(id.clone(), agent);
        Ok(())
    }
    
    pub fn activate_agent(&mut self, agent_id: &str) -> Result<()> {
        if let Some(agent) = self.agents.get_mut(agent_id) {
            agent.activate();
            if !self.active_agents.contains(&agent_id.to_string()) {
                self.active_agents.push(agent_id.to_string());
            }
            Ok(())
        } else {
            Err(anyhow::anyhow!("Agent not found: {}", agent_id))
        }
    }
    
    pub fn deactivate_agent(&mut self, agent_id: &str) -> Result<()> {
        if let Some(agent) = self.agents.get_mut(agent_id) {
            agent.deactivate();
            self.active_agents.retain(|id| id != agent_id);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Agent not found: {}", agent_id))
        }
    }
    
    pub fn get_active_agents(&self) -> Vec<&Agent> {
        self.active_agents
            .iter()
            .filter_map(|id| self.agents.get(id))
            .collect()
    }
    
    pub fn get_agent(&self, agent_id: &str) -> Option<&Agent> {
        self.agents.get(agent_id)
    }
    
    pub fn discover_agents(&mut self, participants: Vec<String>) {
        for participant_id in participants {
            if participant_id.starts_with("agent_vision") {
                let agent = Agent::new(AgentType::Vision, participant_id);
                self.register_agent(agent).ok();
            } else if participant_id.starts_with("agent_voice") {
                let agent = Agent::new(AgentType::Voice, participant_id);
                self.register_agent(agent).ok();
            } else if participant_id.starts_with("agent_recognition") {
                let agent = Agent::new(AgentType::Recognition, participant_id);
                self.register_agent(agent).ok();
            } else if participant_id.starts_with("agent_translation") {
                let agent = Agent::new(AgentType::Translation, participant_id);
                self.register_agent(agent).ok();
            } else if participant_id.starts_with("agent_assistant") {
                let agent = Agent::new(AgentType::Assistant, participant_id);
                self.register_agent(agent).ok();
            }
        }
    }
}
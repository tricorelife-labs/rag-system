# RAG System - 基于Rust的全栈检索增强生成系统

## 系统概述

这是一个完全使用Rust构建的现代化RAG（Retrieval-Augmented Generation）系统，集成了以下核心技术：

- **前端**: Dioxus框架 - 纯Rust的React-like Web框架
- **后端**: Actix-web - 高性能异步Web服务器
- **向量化**: Fast-embeddings - 快速文本向量化
- **向量数据库**: Qdrant - 高性能向量搜索引擎
- **消息队列**: Fluvio - 分布式流处理平台
- **LLM服务**: Mistral.rs - 本地LLM推理
- **聊天历史**: memU - 会话管理服务

## 功能特性

### 已实现功能

1. **文件上传和处理**
   - 支持PDF、TXT、Markdown等格式
   - 自动文本提取和分块
   - 异步处理队列

2. **文档向量化**
   - 使用fast-embeddings进行高效向量化
   - 存储到Qdrant向量数据库
   - 支持语义搜索

3. **智能聊天**
   - 基于上下文的对话
   - 支持本地和API模式
   - 流式响应

4. **现代化前端**
   - 响应式设计
   - 实时更新
   - 文件拖放上传

5. **可扩展架构**
   - 微服务设计
   - Docker容器化
   - 环境配置分离

## 快速开始

### 前置要求

- Rust 1.75+
- Docker & Docker Compose
- Node.js (用于Tailwind CSS)

### 安装步骤

1. **克隆项目并进入目录**
```bash
cd rag-system
```

2. **安装开发依赖**
```bash
make install-deps
```

3. **配置环境变量**
```bash
cp .env.example .env
# 编辑 .env 文件，配置必要的参数
```

4. **启动Docker服务**
```bash
make docker-up
```

5. **运行应用**

开发模式：
```bash
# 终端1 - 启动后端
make run-backend

# 终端2 - 启动前端
make run-frontend
```

生产模式：
```bash
make docker-build
docker-compose up
```

### 访问应用

- 前端界面: http://localhost:3000
- 后端API: http://localhost:8080
- Qdrant UI: http://localhost:6333/dashboard

## 项目结构

```
rag-system/
├── backend/                # 后端服务
│   ├── src/
│   │   ├── handlers/      # HTTP请求处理器
│   │   ├── services/      # 业务逻辑服务
│   │   ├── models/        # 数据模型
│   │   └── utils/         # 工具函数
│   └── tests/             # 测试文件
├── frontend/              # 前端应用
│   ├── src/
│   │   ├── components/    # UI组件
│   │   └── services/      # API客户端
│   └── public/            # 静态资源
├── docker-compose.yml     # Docker编排配置
├── Makefile              # 构建和运行命令
└── README.md             # 项目文档
```

## API接口

### 文件上传
```http
POST /api/upload
Content-Type: multipart/form-data
```

### 聊天接口
```http
POST /api/chat
Content-Type: application/json

{
  "message": "用户消息",
  "session_id": "可选会话ID",
  "use_context": true
}
```

### 创建嵌入向量
```http
POST /api/embeddings
Content-Type: application/json

{
  "text": "要向量化的文本",
  "collection": "可选集合名称"
}
```

### 获取文档列表
```http
GET /api/documents
```

### 健康检查
```http
GET /api/health
```

## 配置说明

### 环境变量

```env
# 服务器配置
BIND_ADDR=127.0.0.1:8080

# Qdrant配置
QDRANT_URL=http://localhost:6333

# Fluvio配置
FLUVIO_ENABLED=true
FLUVIO_ENDPOINT=localhost:9003

# LLM配置
USE_EXTERNAL_API=false
LLM_API_KEY=your-api-key
LLM_API_URL=https://api.mistral.ai/v1/chat/completions

# memU配置
MEMU_ENDPOINT=http://localhost:8081
MEMU_API_KEY=your-memu-key

# 模型路径
MISTRAL_MODEL_PATH=./models/mistral-7b.gguf
EMBEDDING_MODEL=all-MiniLM-L6-v2
```

## 测试

运行所有测试：
```bash
make test
```

单独测试后端：
```bash
cd backend && cargo test
```

单独测试前端：
```bash
cd frontend && cargo test
```

## 性能优化

1. **向量化优化**
   - 批量处理文档
   - 缓存常用嵌入
   - 并行处理

2. **查询优化**
   - 使用向量索引
   - 实现结果缓存
   - 优化相似度计算

3. **前端优化**
   - 虚拟滚动
   - 懒加载组件
   - WebAssembly性能

## 部署

### Docker部署

```bash
# 构建镜像
make docker-build

# 启动服务
docker-compose up -d

# 查看日志
docker-compose logs -f
```

### Kubernetes部署

参见 `k8s/` 目录中的配置文件（待实现）

## 故障排查

### 常见问题

1. **Qdrant连接失败**
   - 检查Qdrant服务是否运行
   - 验证QDRANT_URL配置

2. **文件上传失败**
   - 检查uploads目录权限
   - 验证文件大小限制

3. **LLM响应超时**
   - 检查模型加载状态
   - 调整超时配置

## 贡献指南

欢迎提交Issue和Pull Request！

## 许可证

MIT License

## 技术支持

如有问题，请提交Issue或联系维护团队。

## 更新日志

### v0.1.0 (2024-01)
- 初始版本发布
- 实现基础RAG功能
- Docker容器化支持

## 下一步计划

- [ ] 添加更多文档格式支持
- [ ] 实现用户认证系统
- [ ] 优化向量搜索算法
- [ ] 添加多语言支持
- [ ] 实现分布式部署
- [ ] 添加监控和日志系统
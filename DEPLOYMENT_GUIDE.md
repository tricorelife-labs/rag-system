# 部署指南 - RAG System

## 目录
1. [Docker镜像构建与发布](#docker镜像构建与发布)
2. [GitHub Actions CI/CD](#github-actions-cicd)
3. [本地部署](#本地部署)
4. [生产环境部署](#生产环境部署)
5. [镜像管理](#镜像管理)

## Docker镜像构建与发布

### 本地构建

```bash
# 构建后端镜像
docker build -t rag-backend:latest ./backend

# 构建前端镜像
docker build -t rag-frontend:latest ./frontend

# 使用docker-compose构建
docker-compose build
```

### 多架构构建

```bash
# 设置buildx
docker buildx create --use

# 构建多架构镜像
docker buildx build --platform linux/amd64,linux/arm64 \
  -t ghcr.io/your-username/rag-backend:latest \
  --push ./backend
```

## GitHub Actions CI/CD

### 配置步骤

1. **启用GitHub Packages**
   - 进入仓库Settings → Actions → General
   - 启用"Read and write permissions"

2. **配置Secrets**
   在仓库Settings → Secrets and variables → Actions中添加：
   
   ```yaml
   # 必需的Secrets
   STAGING_HOST: your-staging-server.com
   STAGING_USER: deploy-user
   STAGING_DEPLOY_KEY: <SSH私钥内容>
   
   # 生产环境（可选）
   PRODUCTION_HOST: your-production-server.com
   PRODUCTION_USER: deploy-user
   PRODUCTION_DEPLOY_KEY: <SSH私钥内容>
   ```

3. **触发构建**
   
   ```bash
   # 推送到main分支自动构建
   git push origin main
   
   # 创建版本标签触发release
   git tag v1.0.0
   git push origin v1.0.0
   
   # 手动触发
   # 在GitHub仓库页面: Actions → Build and Publish → Run workflow
   ```

### 工作流说明

#### 自动触发
- **Push to main**: 构建并发布`latest`标签
- **Push to develop**: 构建并发布`develop`标签
- **版本标签 (v*.*.*)**: 构建并发布版本标签，创建Release

#### 手动触发
在Actions页面可以手动触发构建，并指定自定义标签。

## 本地部署

### 使用Docker Compose

```bash
# 1. 克隆仓库
git clone https://github.com/your-username/rag-system.git
cd rag-system

# 2. 配置环境变量
cp .env.example .env
# 编辑.env文件

# 3. 启动所有服务
docker-compose up -d

# 4. 查看日志
docker-compose logs -f

# 5. 停止服务
docker-compose down
```

### 使用部署脚本

```bash
# 部署到staging环境
./deploy.sh staging

# 部署到生产环境
./deploy.sh production v1.0.0
```

## 生产环境部署

### 1. 服务器准备

```bash
# 安装Docker和Docker Compose
curl -fsSL https://get.docker.com | sh
sudo usermod -aG docker $USER

# 安装docker-compose
sudo curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" \
  -o /usr/local/bin/docker-compose
sudo chmod +x /usr/local/bin/docker-compose
```

### 2. 配置SSL证书

```bash
# 使用Let's Encrypt
sudo apt install certbot
sudo certbot certonly --standalone -d rag-system.example.com
```

### 3. 生产环境配置

```bash
# 创建必要的目录
sudo mkdir -p /mnt/storage/{uploads,models,qdrant,postgres}
sudo chown -R 1001:1001 /mnt/storage

# 复制生产配置
cp .env.production .env
# 编辑.env，设置生产环境变量

# 使用生产配置启动
docker-compose -f docker-compose.yml -f docker-compose.prod.yml up -d
```

### 4. 配置反向代理

创建nginx配置文件 `/etc/nginx/sites-available/rag-system`:

```nginx
server {
    listen 80;
    server_name rag-system.example.com;
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name rag-system.example.com;
    
    ssl_certificate /etc/letsencrypt/live/rag-system.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/rag-system.example.com/privkey.pem;
    
    location / {
        proxy_pass http://localhost:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
    
    location /api {
        proxy_pass http://localhost:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

## 镜像管理

### 查看GitHub Packages中的镜像

1. 访问: `https://github.com/your-username?tab=packages`
2. 或通过命令行:
   ```bash
   # 登录GitHub Container Registry
   echo $GITHUB_TOKEN | docker login ghcr.io -u your-username --password-stdin
   
   # 拉取镜像
   docker pull ghcr.io/your-username/rag-backend:latest
   docker pull ghcr.io/your-username/rag-frontend:latest
   ```

### 镜像标签策略

- `latest`: 最新的main分支构建
- `develop`: 开发分支的最新构建
- `v1.0.0`: 特定版本
- `sha-abc123`: 特定commit的构建
- `pr-123`: Pull Request的构建

### 清理旧镜像

```bash
# 本地清理
docker image prune -a

# GitHub Packages清理
# 在仓库Settings → Packages → 选择包 → Settings → Manage versions
```

## 监控和日志

### 查看容器状态

```bash
# 查看运行状态
docker-compose ps

# 查看资源使用
docker stats

# 查看日志
docker-compose logs -f backend
docker-compose logs -f frontend
```

### 健康检查

```bash
# 检查后端健康
curl http://localhost:8080/api/health

# 检查前端
curl http://localhost:3000

# 检查Qdrant
curl http://localhost:6333/health
```

## 故障排除

### 常见问题

1. **权限错误**
   ```bash
   # 修复权限
   sudo chown -R 1001:1001 ./uploads ./models
   ```

2. **端口占用**
   ```bash
   # 检查端口
   sudo lsof -i :8080
   # 修改.env中的端口配置
   ```

3. **镜像拉取失败**
   ```bash
   # 重新登录
   docker logout ghcr.io
   echo $GITHUB_TOKEN | docker login ghcr.io -u USERNAME --password-stdin
   ```

4. **构建缓存问题**
   ```bash
   # 清理构建缓存
   docker builder prune -a
   ```

## 安全建议

1. **使用Secrets管理敏感信息**
   - 不要在代码中硬编码密钥
   - 使用GitHub Secrets或环境变量

2. **定期更新依赖**
   ```bash
   # 扫描漏洞
   docker scan ghcr.io/your-username/rag-backend:latest
   ```

3. **限制资源使用**
   - 在docker-compose.prod.yml中设置资源限制
   - 监控资源使用情况

4. **备份数据**
   ```bash
   # 备份数据卷
   docker run --rm -v qdrant_storage:/data -v $(pwd):/backup \
     alpine tar czf /backup/qdrant-backup.tar.gz -C /data .
   ```

## 支持

如有问题，请：
1. 查看[GitHub Issues](https://github.com/your-username/rag-system/issues)
2. 查看Actions日志了解构建错误
3. 提交新的Issue寻求帮助
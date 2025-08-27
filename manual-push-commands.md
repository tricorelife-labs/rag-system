# 手动提交到GitHub的命令

## 1. 首先创建GitHub仓库
在GitHub网页上创建新仓库：
- 仓库名称：rag-system
- 设为Public（这样GitHub Packages免费）
- 不要初始化README（我们已有代码）

## 2. 在本地执行以下命令

```bash
# 进入项目目录
cd rag-system

# 初始化Git仓库
git init

# 添加所有文件
git add .

# 创建初始提交
git commit -m "Initial commit: Complete RAG system with Rust, Docker, and CI/CD"

# 连接到GitHub仓库（替换YOUR_USERNAME）
git remote add origin https://github.com/YOUR_USERNAME/rag-system.git

# 推送到main分支
git branch -M main
git push -u origin main

# 创建初始版本标签（可选，会触发release）
git tag -a v0.1.0 -m "Initial release"
git push origin v0.1.0
```

## 3. 配置GitHub仓库设置

### 启用GitHub Packages:
1. Settings → Actions → General
2. Workflow permissions → 选择 "Read and write permissions"
3. 勾选 "Allow GitHub Actions to create and approve pull requests"

### 配置Secrets（如需自动部署）:
Settings → Secrets and variables → Actions → New repository secret

添加以下secrets：
- `STAGING_HOST`: 您的staging服务器地址
- `STAGING_USER`: 部署用户名
- `STAGING_DEPLOY_KEY`: SSH私钥内容

## 4. 验证CI/CD

推送后，访问以下链接查看状态：
- Actions: https://github.com/YOUR_USERNAME/rag-system/actions
- Packages: https://github.com/YOUR_USERNAME/rag-system/packages

## 5. 后续更新

```bash
# 做了修改后
git add .
git commit -m "Update: description of changes"
git push

# 发布新版本
git tag -a v0.2.0 -m "Release v0.2.0: New features"
git push origin v0.2.0
```
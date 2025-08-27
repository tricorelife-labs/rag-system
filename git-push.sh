#!/bin/bash

# GitHub提交脚本
# 使用方法: ./git-push.sh <github-token> <github-username> <repo-name>

GITHUB_TOKEN=$1
GITHUB_USERNAME=$2
REPO_NAME=$3

if [ -z "$GITHUB_TOKEN" ] || [ -z "$GITHUB_USERNAME" ] || [ -z "$REPO_NAME" ]; then
    echo "Usage: ./git-push.sh <github-token> <github-username> <repo-name>"
    echo "Example: ./git-push.sh ghp_xxxx username rag-system"
    exit 1
fi

# 配置git
git config --global user.name "$GITHUB_USERNAME"
git config --global user.email "$GITHUB_USERNAME@users.noreply.github.com"

# 初始化仓库（如果还没有）
if [ ! -d .git ]; then
    git init
    git remote add origin https://$GITHUB_TOKEN@github.com/$GITHUB_USERNAME/$REPO_NAME.git
fi

# 添加所有文件
git add .

# 提交
git commit -m "Add complete RAG system with Docker and CI/CD configuration

- Full-stack Rust implementation (Actix-web + Dioxus)
- Docker multi-stage builds for optimized images
- GitHub Actions CI/CD pipeline
- Automatic publishing to GitHub Container Registry
- Support for multi-arch builds (amd64/arm64)
- Production-ready docker-compose configuration
- Integrated services: Qdrant, Fluvio, Redis, PostgreSQL
- Security scanning with Trivy
- Comprehensive deployment documentation"

# 推送到main分支
git branch -M main
git push -u origin main --force

echo "✅ Code pushed successfully!"
echo "📦 Check GitHub Actions for build status: https://github.com/$GITHUB_USERNAME/$REPO_NAME/actions"
echo "📘 View packages at: https://github.com/$GITHUB_USERNAME/$REPO_NAME/packages"
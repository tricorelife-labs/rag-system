#!/bin/bash

# RAG System Deployment Script
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
ENVIRONMENT=${1:-staging}
VERSION=${2:-latest}
COMPOSE_FILE="docker-compose.yml"
GITHUB_REPO=${GITHUB_REPOSITORY:-"your-org/rag-system"}

echo -e "${GREEN}==================================="
echo "RAG System Deployment"
echo "===================================${NC}"
echo "Environment: $ENVIRONMENT"
echo "Version: $VERSION"
echo ""

# Check prerequisites
check_requirements() {
    echo -e "${YELLOW}Checking requirements...${NC}"
    
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}Docker is not installed${NC}"
        exit 1
    fi
    
    if ! command -v docker-compose &> /dev/null; then
        echo -e "${RED}Docker Compose is not installed${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}✓ All requirements met${NC}"
}

# Pull latest images
pull_images() {
    echo -e "${YELLOW}Pulling Docker images...${NC}"
    
    export GITHUB_REPOSITORY=$GITHUB_REPO
    export VERSION=$VERSION
    
    docker-compose pull
    
    echo -e "${GREEN}✓ Images pulled successfully${NC}"
}

# Deploy staging environment
deploy_staging() {
    echo -e "${YELLOW}Deploying to staging...${NC}"
    
    # Use default docker-compose.yml
    docker-compose up -d
    
    echo -e "${GREEN}✓ Staging deployed${NC}"
}

# Deploy production environment
deploy_production() {
    echo -e "${YELLOW}Deploying to production...${NC}"
    
    # Check for production env file
    if [ ! -f ".env" ]; then
        echo -e "${RED}Production .env file not found${NC}"
        echo "Please create .env from .env.production template"
        exit 1
    fi
    
    # Use production override
    docker-compose -f docker-compose.yml -f docker-compose.prod.yml up -d
    
    echo -e "${GREEN}✓ Production deployed${NC}"
}

# Health check
health_check() {
    echo -e "${YELLOW}Running health checks...${NC}"
    
    # Wait for services to start
    sleep 10
    
    # Check backend health
    if curl -f http://localhost:8080/api/health &> /dev/null; then
        echo -e "${GREEN}✓ Backend is healthy${NC}"
    else
        echo -e "${RED}✗ Backend health check failed${NC}"
        exit 1
    fi
    
    # Check frontend
    if curl -f http://localhost:3000 &> /dev/null; then
        echo -e "${GREEN}✓ Frontend is accessible${NC}"
    else
        echo -e "${RED}✗ Frontend not accessible${NC}"
        exit 1
    fi
    
    # Check Qdrant
    if curl -f http://localhost:6333/health &> /dev/null; then
        echo -e "${GREEN}✓ Qdrant is healthy${NC}"
    else
        echo -e "${YELLOW}⚠ Qdrant health check failed (may still be starting)${NC}"
    fi
}

# Show logs
show_logs() {
    echo -e "${YELLOW}Showing recent logs...${NC}"
    docker-compose logs --tail=50
}

# Main deployment flow
main() {
    check_requirements
    pull_images
    
    case $ENVIRONMENT in
        staging)
            deploy_staging
            ;;
        production|prod)
            deploy_production
            ;;
        *)
            echo -e "${RED}Unknown environment: $ENVIRONMENT${NC}"
            echo "Usage: $0 [staging|production] [version]"
            exit 1
            ;;
    esac
    
    health_check
    
    echo ""
    echo -e "${GREEN}==================================="
    echo "Deployment completed successfully!"
    echo "===================================${NC}"
    echo ""
    echo "Access points:"
    echo "  Frontend: http://localhost:3000"
    echo "  Backend API: http://localhost:8080"
    echo "  Qdrant Dashboard: http://localhost:6333/dashboard"
    echo ""
    echo "To view logs: docker-compose logs -f [service]"
    echo "To stop: docker-compose down"
}

# Run main function
main
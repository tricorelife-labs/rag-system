#!/bin/bash

echo "==================================="
echo "RAG System Build Script"
echo "==================================="

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Check Rust installation
echo -e "${GREEN}Checking Rust installation...${NC}"
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Cargo not found. Please install Rust.${NC}"
    exit 1
fi

# Build backend
echo -e "${GREEN}Building backend...${NC}"
cd backend
cargo build --release
if [ $? -eq 0 ]; then
    echo -e "${GREEN}Backend built successfully!${NC}"
else
    echo -e "${RED}Backend build failed!${NC}"
    exit 1
fi
cd ..

# Check if trunk is installed
if ! command -v trunk &> /dev/null; then
    echo -e "${GREEN}Installing trunk...${NC}"
    cargo install trunk
fi

# Build frontend
echo -e "${GREEN}Building frontend...${NC}"
cd frontend
trunk build --release
if [ $? -eq 0 ]; then
    echo -e "${GREEN}Frontend built successfully!${NC}"
else
    echo -e "${RED}Frontend build failed!${NC}"
    exit 1
fi
cd ..

echo -e "${GREEN}==================================="
echo "Build completed successfully!"
echo "===================================${NC}"

echo ""
echo "To run the application:"
echo "1. Start backend: cd backend && cargo run"
echo "2. Start frontend: cd frontend && trunk serve"
echo ""
echo "Or use Docker:"
echo "docker-compose up"
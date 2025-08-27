.PHONY: build test run clean docker-build docker-up docker-down install-deps

# Build commands
build: build-backend build-frontend

build-backend:
	cd backend && cargo build --release

build-frontend:
	cd frontend && trunk build --release

# Test commands
test: test-backend test-frontend

test-backend:
	cd backend && cargo test

test-frontend:
	cd frontend && cargo test

# Run commands
run-backend:
	cd backend && cargo run

run-frontend:
	cd frontend && trunk serve

# Docker commands
docker-build:
	docker-compose build

docker-up:
	docker-compose up -d

docker-down:
	docker-compose down

docker-logs:
	docker-compose logs -f

# Install dependencies
install-deps:
	cargo install trunk
	cargo install wasm-bindgen-cli
	rustup target add wasm32-unknown-unknown

# Clean build artifacts
clean:
	cd backend && cargo clean
	cd frontend && cargo clean
	rm -rf frontend/dist
	rm -rf uploads/*

# Development setup
dev-setup: install-deps
	cp .env.example .env
	mkdir -p uploads models
	@echo "Development environment ready!"
	@echo "Edit .env file with your configuration"
	@echo "Run 'make docker-up' to start services"
	@echo "Run 'make run-backend' and 'make run-frontend' to start development servers"
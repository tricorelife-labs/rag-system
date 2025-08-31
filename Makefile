.PHONY: help install android android-release android-install ios clean

help:
	@echo "LiveKit AI Assistant 构建命令:"
	@echo "  make install        - 安装所有依赖"
	@echo "  make android        - 构建 Android Debug APK"
	@echo "  make android-release - 构建 Android Release APK"
	@echo "  make android-install - 安装 APK 到设备"
	@echo "  make ios            - 构建 iOS 应用 (仅 macOS)"
	@echo "  make clean          - 清理构建文件"

install:
	# 安装 Dioxus CLI
	cargo install dioxus-cli
	# 安装 Android 工具
	cargo install cargo-ndk cargo-apk
	# 安装 Rust targets
	rustup target add aarch64-linux-android armv7-linux-androideabi
	rustup target add aarch64-apple-ios aarch64-apple-ios-sim

android:
	./build-android.sh debug

android-release:
	./build-android.sh release

android-install:
	adb install -r ./dist/livekit-ai-assistant-debug.apk

ios:
	@echo "构建 iOS 应用..."
	cargo build --target aarch64-apple-ios --release
	@echo "请使用 Xcode 打开生成的项目"

clean:
	cargo clean
	rm -rf dist/ target/

run:
	dx serve

test:
	cargo test
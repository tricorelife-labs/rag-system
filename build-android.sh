#!/bin/bash

# Android APK 构建脚本
set -e

echo "🚀 开始构建 Android APK..."

# 检查环境变量
if [ -z "$ANDROID_HOME" ]; then
    echo "⚠️  ANDROID_HOME 未设置，尝试常见路径..."
    if [ -d "$HOME/Android/Sdk" ]; then
        export ANDROID_HOME="$HOME/Android/Sdk"
    elif [ -d "/usr/local/android-sdk" ]; then
        export ANDROID_HOME="/usr/local/android-sdk"
    else
        echo "❌ 请设置 ANDROID_HOME 环境变量"
        echo "export ANDROID_HOME=/path/to/android-sdk"
        exit 1
    fi
fi

if [ -z "$ANDROID_NDK_HOME" ]; then
    echo "⚠️  ANDROID_NDK_HOME 未设置，尝试查找..."
    if [ -d "$ANDROID_HOME/ndk" ]; then
        # 找到最新版本的 NDK
        NDK_VERSION=$(ls -1 $ANDROID_HOME/ndk | sort -V | tail -1)
        export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/$NDK_VERSION"
    else
        echo "❌ 请设置 ANDROID_NDK_HOME 环境变量"
        echo "export ANDROID_NDK_HOME=/path/to/android-ndk"
        exit 1
    fi
fi

echo "✅ Android SDK: $ANDROID_HOME"
echo "✅ Android NDK: $ANDROID_NDK_HOME"

# 设置 NDK 工具链路径
export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"

# 安装 Rust Android 目标
echo "📦 安装 Rust Android 目标..."
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android

# 安装 cargo-ndk (如果未安装)
if ! command -v cargo-ndk &> /dev/null; then
    echo "📦 安装 cargo-ndk..."
    cargo install cargo-ndk
fi

# 安装 cargo-apk (如果未安装)
if ! command -v cargo-apk &> /dev/null; then
    echo "📦 安装 cargo-apk..."
    cargo install cargo-apk
fi

# 创建 Android 项目配置
echo "📝 创建 Android 配置..."
cat > android-config.toml << 'EOF'
[package.metadata.android]
package = "com.livekit.assistant"
label = "AI Assistant"
version_code = 1
version_name = "1.0.0"
target_sdk_version = 34
min_sdk_version = 24

[package.metadata.android.application]
icon = "@mipmap/ic_launcher"
theme = "@android:style/Theme.Material.Light.NoActionBar"

[package.metadata.android.permission]
"android.permission.INTERNET" = []
"android.permission.CAMERA" = []
"android.permission.RECORD_AUDIO" = []
"android.permission.MODIFY_AUDIO_SETTINGS" = []
"android.permission.ACCESS_NETWORK_STATE" = []
"android.permission.BLUETOOTH" = []
"android.permission.BLUETOOTH_CONNECT" = []
EOF

# 构建模式选择
BUILD_MODE=${1:-debug}

if [ "$BUILD_MODE" = "release" ]; then
    echo "🔨 构建 Release 版本..."
    cargo ndk -t aarch64-linux-android -t armv7-linux-androideabi -o ./target/android/jniLibs build --release
    BUILD_FLAG="--release"
    APK_PATH="target/release/apk"
else
    echo "🔨 构建 Debug 版本..."
    cargo ndk -t aarch64-linux-android -t armv7-linux-androideabi -o ./target/android/jniLibs build
    BUILD_FLAG=""
    APK_PATH="target/debug/apk"
fi

# 使用 cargo-apk 生成 APK
echo "📱 生成 APK..."
cargo apk build $BUILD_FLAG

# 查找生成的 APK
APK_FILE=$(find $APK_PATH -name "*.apk" | head -1)

if [ -f "$APK_FILE" ]; then
    # 复制到输出目录
    mkdir -p ./dist
    cp "$APK_FILE" "./dist/livekit-ai-assistant-${BUILD_MODE}.apk"
    echo "✅ APK 构建成功: ./dist/livekit-ai-assistant-${BUILD_MODE}.apk"
    
    # 显示 APK 信息
    echo ""
    echo "📊 APK 信息:"
    ls -lh "./dist/livekit-ai-assistant-${BUILD_MODE}.apk"
    
    echo ""
    echo "📲 安装到设备:"
    echo "adb install ./dist/livekit-ai-assistant-${BUILD_MODE}.apk"
else
    echo "❌ APK 构建失败"
    exit 1
fi
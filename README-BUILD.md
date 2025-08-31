# Android APK 构建指南

## 快速开始

### 1. 环境准备

#### 安装 Android SDK 和 NDK

**Ubuntu/Debian:**
```bash
# 安装 Android Studio 或 命令行工具
wget https://dl.google.com/android/repository/commandlinetools-linux-9477386_latest.zip
unzip commandlinetools-linux-*.zip
mkdir -p ~/Android/Sdk/cmdline-tools/latest
mv cmdline-tools/* ~/Android/Sdk/cmdline-tools/latest/

# 设置环境变量
export ANDROID_HOME=$HOME/Android/Sdk
export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$PATH
export PATH=$ANDROID_HOME/platform-tools:$PATH

# 安装必要组件
sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" "ndk;25.2.9519653"
```

**macOS:**
```bash
# 使用 Homebrew
brew install --cask android-studio
# 或者安装命令行工具
brew install android-commandlinetools
```

#### 配置环境变量

添加到 `~/.bashrc` 或 `~/.zshrc`:
```bash
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/25.2.9519653
export PATH=$ANDROID_HOME/platform-tools:$PATH
export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$PATH
```

### 2. 安装 Rust 工具链

```bash
# 安装 Rust Android targets
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add i686-linux-android
rustup target add x86_64-linux-android

# 安装构建工具
cargo install cargo-ndk
cargo install cargo-apk
cargo install dioxus-cli
```

### 3. 构建 APK

#### 方法一：使用 Make 命令（推荐）

```bash
# 首次安装所有依赖
make install

# 构建 Debug APK
make android

# 构建 Release APK（优化后，体积更小）
make android-release

# 安装到连接的设备
make android-install
```

#### 方法二：使用构建脚本

```bash
# Debug 版本
./build-android.sh debug

# Release 版本
./build-android.sh release
```

#### 方法三：手动构建

```bash
# 设置环境变量
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/25.2.9519653

# 构建
cargo ndk -t aarch64-linux-android -t armv7-linux-androideabi build --release
cargo apk build --release

# APK 位置: target/release/apk/*.apk
```

### 4. 安装和测试

```bash
# 连接 Android 设备或启动模拟器
adb devices

# 安装 APK
adb install -r dist/livekit-ai-assistant-debug.apk

# 查看日志
adb logcat | grep -i rust
```

## 常见问题

### Q: 找不到 Android SDK/NDK
A: 确保正确设置环境变量：
```bash
echo $ANDROID_HOME
echo $ANDROID_NDK_HOME
```

### Q: 编译失败：找不到 clang
A: 检查 NDK 工具链：
```bash
ls $ANDROID_NDK_HOME/toolchains/llvm/prebuilt/*/bin/
```

### Q: APK 安装失败
A: 检查设备是否启用开发者选项和 USB 调试：
```bash
adb devices  # 应该显示设备
```

### Q: 如何减小 APK 体积？
A: 使用 Release 模式构建：
```bash
make android-release
```

## APK 签名（发布版）

创建签名密钥：
```bash
keytool -genkey -v -keystore my-release-key.jks -keyalg RSA -keysize 2048 -validity 10000 -alias my-alias
```

签名 APK：
```bash
jarsigner -verbose -sigalg SHA256withRSA -digestalg SHA-256 -keystore my-release-key.jks app-release-unsigned.apk my-alias
```

优化 APK：
```bash
zipalign -v 4 app-release-unsigned.apk app-release.apk
```

## 调试技巧

1. **查看 Rust 日志**：
```bash
adb logcat | grep -E "rust|livekit"
```

2. **远程调试**：
```bash
# 启动 gdbserver
adb shell gdbserver :5039 /data/local/tmp/livekit-ai-assistant
```

3. **性能分析**：
```bash
# 使用 simpleperf
adb shell simpleperf record -p $(adb shell pidof com.livekit.assistant)
```

## 优化建议

1. **启用 LTO**（已配置）
2. **使用 strip** 移除符号（已配置）
3. **启用 ProGuard/R8**（Java 代码混淆）
4. **使用 AAB 格式**（Google Play 发布）

## 支持的架构

- ✅ ARM64 (aarch64-linux-android) - 现代手机
- ✅ ARMv7 (armv7-linux-androideabi) - 旧设备
- ✅ x86_64 (x86_64-linux-android) - 模拟器
- ✅ x86 (i686-linux-android) - 旧模拟器
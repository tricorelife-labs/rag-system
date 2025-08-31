# LiveKit AI Assistant - 跨平台智能助手应用

基于 Dioxus 和 Rust 生态开发的跨平台 AI 助手应用，支持 Android 和 iOS 平台。

## 特性

- 🚀 **纯 Rust 开发** - 充分利用 Rust 的性能和安全性
- 📱 **跨平台支持** - 同时支持 Android 和 iOS
- 🎥 **LiveKit 集成** - 实时音视频通信
- 🤖 **多 Agent 架构** - 支持多种 AI 助手同时工作
- 🎯 **极简设计** - 像打电话一样简单的交互体验
- 📦 **最小化依赖** - 优化包体积，快速启动

## 多 Agent 支持

一个 LiveKit 房间可以同时运行多个专门的 AI Agent：

- **视觉助手** - 图像识别、物体检测、场景分析
- **语音助手** - 语音识别、语音合成、对话管理
- **识别助手** - 文字识别、人脸识别、手势识别
- **翻译助手** - 实时翻译、多语言支持
- **通用助手** - 问答服务、任务执行、智能推荐

## 项目结构

```
src/
├── main.rs          # 应用入口
├── app.rs           # 主应用组件
├── livekit/         # LiveKit 集成
│   ├── client.rs    # 客户端实现
│   ├── agents.rs    # Agent 管理
│   └── room.rs      # 房间管理
├── ui/              # UI 组件
│   ├── home.rs      # 主界面
│   ├── call.rs      # 通话界面
│   └── components.rs # 通用组件
└── platform/        # 平台特定代码
    ├── android.rs   # Android 适配
    ├── ios.rs       # iOS 适配
    └── permissions.rs # 权限管理
```

## 环境准备

### 基础要求

- Rust 1.75+
- Dioxus CLI: `cargo install dioxus-cli`

### Android 开发

1. 安装 Android SDK 和 NDK
2. 设置环境变量：
```bash
export ANDROID_HOME=/path/to/android-sdk
export ANDROID_NDK_HOME=/path/to/android-ndk
```

3. 安装目标架构：
```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add i686-linux-android
rustup target add x86_64-linux-android
```

### iOS 开发

1. 安装 Xcode (macOS only)
2. 安装目标架构：
```bash
rustup target add aarch64-apple-ios
rustup target add aarch64-apple-ios-sim
rustup target add x86_64-apple-ios
```

## 构建和运行

### 开发模式

```bash
# 运行开发服务器
dx serve

# 运行 Android 模拟器
dx serve --platform android

# 运行 iOS 模拟器 (macOS only)
dx serve --platform ios
```

### 发布构建

```bash
# Android APK
dx build --release --platform android

# iOS IPA
dx build --release --platform ios
```

## LiveKit 配置

设置环境变量连接到你的 LiveKit 服务器：

```bash
export LIVEKIT_URL="wss://your-livekit-server.com"
export LIVEKIT_API_KEY="your_api_key"
export LIVEKIT_API_SECRET="your_api_secret"
```

## 使用说明

1. **启动应用** - 打开应用后进入主界面
2. **输入房间名** - 输入要加入的房间名称
3. **选择 AI 助手** - 选择需要的 AI 助手类型
4. **开始连接** - 点击连接按钮加入房间
5. **交互体验** - 在通话界面与 AI 助手互动

## 技术栈

- **Dioxus** - Rust 原生 UI 框架
- **LiveKit** - WebRTC 实时通信
- **Tokio** - 异步运行时
- **Serde** - 序列化框架

## 优化策略

- 使用 `opt-level = "z"` 优化二进制大小
- 启用 LTO (链接时优化)
- 条件编译减少平台特定代码
- 按需加载资源

## 许可证

MIT
#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::{JClass, JString};
#[cfg(target_os = "android")]
use jni::sys::jstring;

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_com_livekit_assistant_MainActivity_initRustApp(
    env: JNIEnv,
    _class: JClass,
) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info),
    );
    
    tracing::info!("Android Rust 应用初始化");
}

#[cfg(target_os = "android")]
pub fn request_camera_permission() -> bool {
    true
}

#[cfg(target_os = "android")]
pub fn request_microphone_permission() -> bool {
    true
}

#[cfg(not(target_os = "android"))]
pub fn request_camera_permission() -> bool {
    true
}

#[cfg(not(target_os = "android"))]
pub fn request_microphone_permission() -> bool {
    true
}
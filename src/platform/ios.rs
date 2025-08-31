#[cfg(target_os = "ios")]
use objc::{msg_send, sel, sel_impl};
#[cfg(target_os = "ios")]
use objc::runtime::{Object, Class};

#[cfg(target_os = "ios")]
pub fn request_camera_permission() -> bool {
    unsafe {
        let av_capture_device_class = Class::get("AVCaptureDevice").unwrap();
        let authorization_status: i32 = msg_send![av_capture_device_class, authorizationStatusForMediaType:"vide"];
        
        match authorization_status {
            0 => {
                let _: () = msg_send![av_capture_device_class, requestAccessForMediaType:"vide" completionHandler:^(bool granted) {
                    tracing::info!("Camera permission: {}", granted);
                }];
                false
            },
            3 => true,
            _ => false,
        }
    }
}

#[cfg(target_os = "ios")]
pub fn request_microphone_permission() -> bool {
    unsafe {
        let av_audio_session_class = Class::get("AVAudioSession").unwrap();
        let shared_instance: *mut Object = msg_send![av_audio_session_class, sharedInstance];
        let _: () = msg_send![shared_instance, requestRecordPermission:^(bool granted) {
            tracing::info!("Microphone permission: {}", granted);
        }];
        true
    }
}

#[cfg(not(target_os = "ios"))]
pub fn request_camera_permission() -> bool {
    true
}

#[cfg(not(target_os = "ios"))]
pub fn request_microphone_permission() -> bool {
    true
}
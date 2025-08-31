use anyhow::Result;

pub struct PermissionManager;

impl PermissionManager {
    pub async fn request_all_permissions() -> Result<bool> {
        let camera = Self::request_camera().await?;
        let microphone = Self::request_microphone().await?;
        
        Ok(camera && microphone)
    }
    
    pub async fn request_camera() -> Result<bool> {
        #[cfg(target_os = "android")]
        {
            Ok(crate::platform::android::request_camera_permission())
        }
        
        #[cfg(target_os = "ios")]
        {
            Ok(crate::platform::ios::request_camera_permission())
        }
        
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            Ok(true)
        }
    }
    
    pub async fn request_microphone() -> Result<bool> {
        #[cfg(target_os = "android")]
        {
            Ok(crate::platform::android::request_microphone_permission())
        }
        
        #[cfg(target_os = "ios")]
        {
            Ok(crate::platform::ios::request_microphone_permission())
        }
        
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            Ok(true)
        }
    }
    
    pub fn check_camera_permission() -> bool {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            true
        }
        
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            true
        }
    }
    
    pub fn check_microphone_permission() -> bool {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            true
        }
        
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            true
        }
    }
}
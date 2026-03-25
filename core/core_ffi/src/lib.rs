use core_engine::{layout_directory, layout_directory_with_config, DirectorySnapshot, LayoutConfig};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn layout_snapshot_json(
    snapshot_json: *const c_char,
    center_radius: f32,
) -> *mut c_char {
    layout_snapshot_json_with_config(snapshot_json, std::ptr::null(), center_radius)
}

#[no_mangle]
pub extern "C" fn layout_snapshot_json_with_config(
    snapshot_json: *const c_char,
    config_json: *const c_char,
    center_radius: f32,
) -> *mut c_char {
    if snapshot_json.is_null() {
        return std::ptr::null_mut();
    }

    let c_str = unsafe { CStr::from_ptr(snapshot_json) };
    let Ok(json_str) = c_str.to_str() else {
        return std::ptr::null_mut();
    };

    let Ok(snapshot) = serde_json::from_str::<DirectorySnapshot>(json_str) else {
        return std::ptr::null_mut();
    };

    let config = if config_json.is_null() {
        LayoutConfig::default()
    } else {
        let config_str = unsafe { CStr::from_ptr(config_json) };
        let Ok(config_json_str) = config_str.to_str() else {
            return std::ptr::null_mut();
        };
        let Ok(config) = serde_json::from_str::<LayoutConfig>(config_json_str) else {
            return std::ptr::null_mut();
        };
        config
    };

    let model = match layout_directory_with_config(&snapshot, center_radius, &config) {
        Ok(model) => model,
        Err(_) => return std::ptr::null_mut(),
    };

    let Ok(model_json) = serde_json::to_string(&model) else {
        return std::ptr::null_mut();
    };

    let Ok(c_string) = CString::new(model_json) else {
        return std::ptr::null_mut();
    };

    c_string.into_raw()
}

#[no_mangle]
pub extern "C" fn free_c_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(ptr);
    }
}

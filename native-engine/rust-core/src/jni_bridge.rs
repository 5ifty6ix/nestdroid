use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::jstring;
use std::ffi::CString;

use crate::probe;

fn log_to_logcat(msg: &str) {
    extern "C" {
        fn __android_log_write(prio: i32, tag: *const std::os::raw::c_char, text: *const std::os::raw::c_char) -> i32;
    }
    let tag = CString::new("NestDroidNative").unwrap_or_default();
    let text = CString::new(msg).unwrap_or_default();
    unsafe {
        __android_log_write(4 /* ANDROID_LOG_INFO */, tag.as_ptr(), text.as_ptr());
    }
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runCapabilityProbe(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let result = probe::run_capability_probe();
    let json = serde_json::to_string(&result)
        .unwrap_or_else(|_| "{\"overall_verdict\":\"FAIL - result serialization error\"}".to_string());

    log_to_logcat(&format!("Probe result: {}", json));

    let output = env
        .new_string(json)
        .expect("Couldn't allocate Java string for probe result");
    output.into_raw()
}

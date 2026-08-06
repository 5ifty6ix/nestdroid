use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::ffi::CString;

use crate::elf_probe;
use crate::probe;
use crate::supervisor;

fn log_to_logcat(msg: &str) {
    extern "C" {
        fn __android_log_write(
            prio: i32,
            tag: *const std::os::raw::c_char,
            text: *const std::os::raw::c_char,
        ) -> i32;
    }
    let tag = CString::new("NestDroidNative").unwrap_or_default();
    let text = CString::new(msg).unwrap_or_default();
    unsafe {
        __android_log_write(4, tag.as_ptr(), text.as_ptr());
    }
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runCapabilityProbe(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let result = probe::run_capability_probe();
    let json = serde_json::to_string(&result)
        .unwrap_or_else(|_| "{\"overall_verdict\":\"FAIL - serialization error\"}".to_string());
    log_to_logcat(&format!("Probe result: {}", json));
    let output = env.new_string(json).expect("Couldn't allocate Java string");
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runSupervisorTest(
    mut env: JNIEnv,
    _class: JClass,
    private_dir: JString,
) -> jstring {
    let dir: String = match env.get_string(&private_dir) {
        Ok(s) => s.into(),
        Err(_) => "/data/local/tmp".to_string(),
    };
    let result = supervisor::run_supervisor_test(&dir);
    let json = serde_json::to_string(&result)
        .unwrap_or_else(|_| "{\"overall_verdict\":\"FAIL - serialization error\"}".to_string());
    log_to_logcat(&format!("Supervisor test result: {}", json));
    let output = env.new_string(json).expect("Couldn't allocate Java string");
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runElfExecutionProbe(
    mut env: JNIEnv,
    _class: JClass,
    native_lib_dir: JString,
    files_dir: JString,
) -> jstring {
    let lib_dir: String = match env.get_string(&native_lib_dir) {
        Ok(s) => s.into(),
        Err(_) => String::new(),
    };
    let f_dir: String = match env.get_string(&files_dir) {
        Ok(s) => s.into(),
        Err(_) => String::new(),
    };

    let result = elf_probe::run_elf_execution_probe(&lib_dir, &f_dir);
    let json = serde_json::to_string(&result)
        .unwrap_or_else(|_| "{\"overall_verdict\":\"FAIL - serialization error\"}".to_string());
    log_to_logcat(&format!("ELF exec probe result: {}", json));

    let output = env.new_string(json).expect("Couldn't allocate Java string");
    output.into_raw()
}

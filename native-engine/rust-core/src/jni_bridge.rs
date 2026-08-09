use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::ffi::CString;

use crate::elf_probe;
use crate::phase4b_test;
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
    unsafe { __android_log_write(4, tag.as_ptr(), text.as_ptr()); }
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runCapabilityProbe(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let result = probe::run_capability_probe();
    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("Probe result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runSupervisorTest(
    mut env: JNIEnv, _class: JClass, private_dir: JString,
) -> jstring {
    let dir: String = env.get_string(&private_dir).map(|s| s.into()).unwrap_or_default();
    let result = supervisor::run_supervisor_test(&dir);
    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("Supervisor result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runElfExecutionProbe(
    mut env: JNIEnv, _class: JClass, native_lib_dir: JString, files_dir: JString,
) -> jstring {
    let lib_dir: String = env.get_string(&native_lib_dir).map(|s| s.into()).unwrap_or_default();
    let f_dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let result = elf_probe::run_elf_execution_probe(&lib_dir, &f_dir);
    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("ELF exec probe result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runRewriteEngineTest(
    mut env: JNIEnv, _class: JClass, native_lib_dir: JString, files_dir: JString,
) -> jstring {
    let lib_dir: String = env.get_string(&native_lib_dir).map(|s| s.into()).unwrap_or_default();
    let f_dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let result = phase4b_test::run_rewrite_engine_test(&lib_dir, &f_dir);
    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("Rewrite engine test result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runUidSpoofTest(
    mut env: JNIEnv, _class: JClass, native_lib_dir: JString, files_dir: JString,
) -> jstring {
    let lib_dir: String = env.get_string(&native_lib_dir).map(|s| s.into()).unwrap_or_default();
    let f_dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    let result = crate::phase4c_test::run_uid_spoof_test(&lib_dir, &f_dir);
    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("UID Spoof test result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

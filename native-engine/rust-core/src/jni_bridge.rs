use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::panic;

fn log_to_logcat(msg: &str) {
    let tag = std::ffi::CString::new("NestDroidEngine").unwrap();
    let text = std::ffi::CString::new(msg).unwrap();
    unsafe {
        #[link(name = "log")]
        extern "C" {
            fn __android_log_print(prio: i32, tag: *const libc::c_char, fmt: *const libc::c_char, ...) -> i32;
        }
        __android_log_print(3, tag.as_ptr() as *const libc::c_char, text.as_ptr() as *const libc::c_char);
    }
}

#[no_mangle]
pub extern "system" fn Java_io_nestdroid_engine_NativeBridge_runBionicShimsTest(
    mut env: JNIEnv, _class: JClass, native_lib_dir: JString, files_dir: JString,
) -> jstring {
    let lib_dir: String = env.get_string(&native_lib_dir).map(|s| s.into()).unwrap_or_default();
    let f_dir: String = env.get_string(&files_dir).map(|s| s.into()).unwrap_or_default();
    
    let result = panic::catch_unwind(|| {
        crate::phase4d_test::run_bionic_shims_test(&lib_dir, &f_dir)
    }).unwrap_or_else(|_| {
        crate::phase4d_test::BionicShimsTestResult {
            child_exit_code: -99,
            statx_rewritten: false,
            faccessat_rewritten: false,
            epoll_shimmed: false,
            memfd_shimmed: false,
            overall_verdict: "FAIL - Caught panic during test execution".to_string(),
            notes: vec!["Rust panic occurred in run_bionic_shims_test".to_string()],
        }
    });

    let json = serde_json::to_string(&result).unwrap_or_default();
    log_to_logcat(&format!("Bionic Shims test result: {}", json));
    env.new_string(json).expect("alloc failed").into_raw()
}

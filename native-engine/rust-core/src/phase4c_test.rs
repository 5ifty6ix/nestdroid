use libc::{c_int, c_void, pid_t};
use serde::Serialize;
use std::ffi::CString;
use std::fs;
use std::ptr;

use crate::ptrace_defs::*;
use crate::uid_spoof::*;

extern "C" {
    fn fork() -> pid_t;
    fn execve(
        path: *const std::os::raw::c_char,
        argv: *const *const std::os::raw::c_char,
        envp: *const *const std::os::raw::c_char,
    ) -> c_int;
    fn waitpid(pid: pid_t, status: *mut c_int, options: c_int) -> pid_t;
    fn _exit(status: c_int) -> !;
    fn nestdroid_install_trace_filter() -> c_int;
}

#[derive(Serialize)]
pub struct UidSpoofTestResult {
    pub child_exit_code: i32,
    pub uid_spoofed: bool,
    pub resuid_spoofed: bool,
    pub groups_spoofed: bool,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

pub fn run_uid_spoof_test(native_lib_dir: &str, files_dir: &str) -> UidSpoofTestResult {
    let mut notes: Vec<String> = Vec::new();
    let result_file = format!("{}/test_target_4c_output.txt", files_dir);
    let _ = fs::remove_file(&result_file);

    let binary_path = format!("{}/libnestdroid_testtarget4c.so", native_lib_dir);
    if !std::path::Path::new(&binary_path).exists() {
        return UidSpoofTestResult {
            child_exit_code: -1, uid_spoofed: false, resuid_spoofed: false, groups_spoofed: false,
            overall_verdict: "FAIL - test_target_4c binary not found.".to_string(),
            notes: vec![format!("Missing: {}", binary_path)],
        };
    }

    let binary_cpath = CString::new(binary_path).unwrap();
    let arg_cpath = CString::new(result_file.clone()).unwrap();
    let mut child_exit_code: i32 = -1;

    unsafe {
        let pid = fork();
        if pid == 0 {
            ptrace(PTRACE_TRACEME, 0, ptr::null_mut(), ptr::null_mut());
            nestdroid_install_trace_filter();
            let argv: [*const std::os::raw::c_char; 3] = [binary_cpath.as_ptr(), arg_cpath.as_ptr(), ptr::null()];
            let envp: [*const std::os::raw::c_char; 1] = [ptr::null()];
            execve(binary_cpath.as_ptr(), argv.as_ptr(), envp.as_ptr());
            _exit(199);
        }

        let mut status: c_int = 0;
        waitpid(pid, &mut status, 0);

        if !(wifstopped(status) && wstopsig(status) == SIGTRAP) {
            notes.push("Child did not reach initial exec-trap.".to_string());
        } else {
            ptrace(PTRACE_SETOPTIONS, pid, ptr::null_mut(), PTRACE_O_TRACESECCOMP as *mut c_void);
            ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());

            loop {
                let wret = waitpid(pid, &mut status, 0);
                if wret != pid { break; }
                if wifexited(status) {
                    child_exit_code = wexitstatus(status);
                    break;
                }
                if !wifstopped(status) { break; }

                if is_seccomp_event(status) {
                    let mut regs = UserPtRegs::default();
                    if get_regs(pid, &mut regs) {
                        let nr = regs.regs[8];
                        match nr {
                            148 | 150 | 158 | 174 | 175 | 176 | 177 => {
                                handle_identity_syscall(pid, &regs, &mut notes);
                            }
                            _ => {}
                        }
                    }
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                } else {
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                }
            }
        }
    }

    let output = fs::read_to_string(&result_file).unwrap_or_default();
    let uid_ok = output.contains("UID=0") && output.contains("EUID=0") && output.contains("GID=0") && output.contains("EGID=0");
    let resuid_ok = output.contains("RESUID=0,0,0") && output.contains("RESGID=0,0,0");
    let groups_ok = output.contains("GROUPS=0");

    let verdict = if uid_ok && resuid_ok && groups_ok {
        "PASS - All identity syscalls successfully spoofed to 0 (root)."
    } else {
        "FAIL - Some identity syscalls were not spoofed correctly. Check notes and output."
    };

    UidSpoofTestResult {
        child_exit_code, uid_spoofed: uid_ok, resuid_spoofed: resuid_ok, groups_spoofed: groups_ok,
        overall_verdict: verdict.to_string(), notes,
    }
}

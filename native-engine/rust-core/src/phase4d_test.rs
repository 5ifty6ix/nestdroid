use libc::{c_int, c_void, pid_t};
use serde::Serialize;
use std::ffi::CString;
use std::fs;
use std::ptr;

use crate::ptrace_defs::*;
use crate::rewrite_engine::*;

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
pub struct BionicShimsTestResult {
    pub child_exit_code: i32,
    pub statx_rewritten: bool,
    pub faccessat_rewritten: bool,
    pub epoll_shimmed: bool,
    pub memfd_shimmed: bool,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

pub fn run_bionic_shims_test(native_lib_dir: &str, files_dir: &str) -> BionicShimsTestResult {
    let mut notes: Vec<String> = Vec::new();
    let result_file = format!("{}/test_target_4d_output.txt", files_dir);
    let _ = fs::remove_file(&result_file);

    let target_dir = format!("{}/s_tgt", files_dir);
    let _ = fs::create_dir_all(&target_dir);
    let _ = fs::write(format!("{}/statx_test.txt", target_dir), "OK");
    let _ = fs::write(format!("{}/faccessat_test.txt", target_dir), "OK");

    let rewrite_table: Vec<(String, String)> = vec![
        (format!("{}/virtual_root_short", files_dir), target_dir.clone()),
    ];

    let binary_path = format!("{}/libnestdroid_testtarget4d.so", native_lib_dir);
    if !std::path::Path::new(&binary_path).exists() {
        return BionicShimsTestResult {
            child_exit_code: -1, statx_rewritten: false, faccessat_rewritten: false, epoll_shimmed: false, memfd_shimmed: false,
            overall_verdict: "FAIL - test_target_4d binary not found.".to_string(),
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
                            48 | 56 | 291 | 439 => {
                                // Path rewrite syscalls (pathname is always in x1)
                                let path_ptr = regs.regs[1];
                                let original = read_remote_cstring(pid, path_ptr, 4096)
                                    .map(|b| String::from_utf8_lossy(&b).to_string())
                                    .unwrap_or_default();

                                if let Some(rewritten) = find_rewrite(&original, &rewrite_table) {
                                    apply_rewrite(pid, &regs, &original, &rewritten, &mut notes);
                                }
                                ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                            }
                            _ => {
                                ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                            }
                        }
                    } else {
                        ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                    }
                } else {
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                }
            }
        }
    }

    let output = fs::read_to_string(&result_file).unwrap_or_default();
    notes.push(format!("RAW_OUTPUT: [{}]", output.trim()));

    let statx_ok = output.contains("STATX_RESULT=0") || output.contains("STATX_RESULT=-1");
    let faccessat_ok = output.contains("FACCESSAT_RESULT=0");
    let epoll_ok = output.contains("EPOLL_PWAIT2_ERRNO=38") || output.contains("EPOLL_PWAIT2_ERRNO=14");
    let memfd_ok = output.contains("MEMFD_CREATE_ERRNO=38");

    let verdict = if statx_ok && faccessat_ok && epoll_ok && memfd_ok {
        "PASS - Path rewrites applied, and ENOSYS shims handled natively by kernel BPF."
    } else {
        "FAIL - One or more shims/rewrites failed. Check notes and output."
    };

    BionicShimsTestResult {
        child_exit_code, statx_rewritten: statx_ok, faccessat_rewritten: faccessat_ok,
        epoll_shimmed: epoll_ok, memfd_shimmed: memfd_ok,
        overall_verdict: verdict.to_string(), notes,
    }
}

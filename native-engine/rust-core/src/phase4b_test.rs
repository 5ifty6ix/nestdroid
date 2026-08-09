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
pub struct RewriteEngineTestResult {
    pub child_exit_code: i32,
    pub short_rewrite_applied: bool,
    pub long_rewrite_applied: bool,
    pub control_passthrough_correct: bool,
    pub child_short_content: String,
    pub child_long_content: String,
    pub child_control_content: String,
    pub scratch_memory_allocated_at: String,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

pub fn run_rewrite_engine_test(native_lib_dir: &str, files_dir: &str) -> RewriteEngineTestResult {
    let mut notes: Vec<String> = Vec::new();

    let short_target_dir = format!("{}/s_tgt", files_dir);
    let long_target_dir = format!("{}/l_target_directory_intentionally_long_for_scratch_test", files_dir);
    let _ = fs::create_dir_all(&short_target_dir);
    let _ = fs::create_dir_all(&long_target_dir);
    let _ = fs::write(format!("{}/short_original.txt", short_target_dir), "SHORT_PROOF_OK");
    let _ = fs::write(format!("{}/long_original.txt", long_target_dir), "LONG_PROOF_OK");

    let result_file = format!("{}/test_target_4b_output.txt", files_dir);
    let _ = fs::remove_file(&result_file);

    let rewrite_table: Vec<(String, String)> = vec![
        (format!("{}/virtual_root_short", files_dir), short_target_dir.clone()),
        (format!("{}/virtual_root_long", files_dir), long_target_dir.clone()),
    ];

    let binary_path = format!("{}/libnestdroid_testtarget4b.so", native_lib_dir);
    if !std::path::Path::new(&binary_path).exists() {
        return RewriteEngineTestResult {
            child_exit_code: -1,
            short_rewrite_applied: false,
            long_rewrite_applied: false,
            control_passthrough_correct: false,
            child_short_content: String::new(),
            child_long_content: String::new(),
            child_control_content: String::new(),
            scratch_memory_allocated_at: String::new(),
            overall_verdict: "FAIL - test_target_4b binary not found in nativeLibraryDir.".to_string(),
            notes: vec![format!("Missing: {}", binary_path)],
        };
    }

    let binary_cpath = CString::new(binary_path).unwrap();
    let arg_cpath = CString::new(files_dir).unwrap();

    let mut short_applied = false;
    let mut long_applied = false;
    let mut control_seen_unmatched = false;
    let mut child_exit_code: i32 = -1;

    unsafe {
        let pid = fork();
        if pid == 0 {
            ptrace(PTRACE_TRACEME, 0, ptr::null_mut(), ptr::null_mut());
            nestdroid_install_trace_filter();
            let argv: [*const std::os::raw::c_char; 3] =
                [binary_cpath.as_ptr(), arg_cpath.as_ptr(), ptr::null()];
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
                if wret != pid {
                    notes.push("Unexpected waitpid return pid; ending loop.".to_string());
                    break;
                }
                if wifexited(status) {
                    child_exit_code = wexitstatus(status);
                    notes.push(format!("Child exited with code {}.", child_exit_code));
                    break;
                }
                if !wifstopped(status) {
                    notes.push(format!("Unexpected non-stop status: {}", status));
                    break;
                }

                if is_seccomp_event(status) {
                    let mut regs = UserPtRegs::default();
                    if !get_regs(pid, &mut regs) {
                        notes.push("GETREGSET failed on seccomp event.".to_string());
                        ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                        continue;
                    }
                    let nr = regs.regs[8];

                    if nr == 56 {
                        let path_ptr = regs.regs[1];
                        let original = read_remote_cstring(pid, path_ptr, 4096)
                            .map(|b| String::from_utf8_lossy(&b).to_string())
                            .unwrap_or_default();

                        match find_rewrite(&original, &rewrite_table) {
                            Some(rewritten) => {
                                let applied = apply_rewrite(
                                    pid, &regs, &original, &rewritten,
                                    &mut notes,
                                );
                                if original.contains("virtual_root_short") { short_applied = applied; }
                                if original.contains("virtual_root_long") { long_applied = applied; }
                            }
                            None => {
                                notes.push(format!("Passthrough (no rule matched): {}", original));
                                if original.contains("virtual_root_control") {
                                    control_seen_unmatched = true;
                                }
                            }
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
    let short_content = extract_line(&output, "SHORT_CONTENT=");
    let long_content = extract_line(&output, "LONG_CONTENT=");
    let control_content = extract_line(&output, "CONTROL_CONTENT=");

    let short_ok = short_content == "SHORT_PROOF_OK";
    let long_ok = long_content == "LONG_PROOF_OK";
    let control_ok = control_content.starts_with("OPEN_FAILED_ERRNO_2") && control_seen_unmatched;

    let verdict = if short_ok && long_ok && control_ok {
        "PASS - in-place rewrite, stack-allocation rewrite, and correct passthrough for unmatched paths all confirmed via independent child-side verification."
    } else if short_ok || long_ok {
        "PARTIAL - at least one rewrite mode worked but not all three cases passed. Check individual content fields and notes."
    } else {
        "FAIL - no rewrite reached the child correctly. Check notes for interception details."
    };

    RewriteEngineTestResult {
        child_exit_code,
        short_rewrite_applied: short_applied,
        long_rewrite_applied: long_applied,
        control_passthrough_correct: control_ok,
        child_short_content: short_content,
        child_long_content: long_content,
        child_control_content: control_content,
        scratch_memory_allocated_at: "Stack Allocation Method".to_string(),
        overall_verdict: verdict.to_string(),
        notes,
    }
}

fn extract_line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|l| l.starts_with(prefix))
        .map(|l| l.trim_start_matches(prefix).to_string())
        .unwrap_or_else(|| "(not found)".to_string())
}

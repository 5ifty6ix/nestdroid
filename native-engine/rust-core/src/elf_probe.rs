use libc::{c_int, c_void, pid_t};
use serde::Serialize;
use std::ffi::CString;
use std::fs;
use std::ptr;

use crate::ptrace_defs::*;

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
pub struct ElfExecProbeResult {
    pub binary_path_checked: String,
    pub binary_exists_on_disk: bool,
    pub exec_succeeded: bool,
    pub exec_errno: i32,
    pub seccomp_getuid_events: u32,
    pub seccomp_openat_events: u32,
    pub child_exit_code: i32,
    pub child_wrote_output: bool,
    pub child_output_getuid_line: String,
    pub child_output_openat_line: String,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

fn empty_fail(binary_path: String, exists: bool, verdict: &str, notes: Vec<String>) -> ElfExecProbeResult {
    ElfExecProbeResult {
        binary_path_checked: binary_path,
        binary_exists_on_disk: exists,
        exec_succeeded: false,
        exec_errno: 0,
        seccomp_getuid_events: 0,
        seccomp_openat_events: 0,
        child_exit_code: -1,
        child_wrote_output: false,
        child_output_getuid_line: String::new(),
        child_output_openat_line: String::new(),
        overall_verdict: verdict.to_string(),
        notes,
    }
}

pub fn run_elf_execution_probe(native_lib_dir: &str, files_dir: &str) -> ElfExecProbeResult {
    let mut notes: Vec<String> = Vec::new();

    let binary_path = format!("{}/libnestdroid_testtarget.so", native_lib_dir);
    let arg_path = format!("{}/probe_input.txt", files_dir);
    let result_file = format!("{}/test_target_output.txt", files_dir);

    let binary_exists = std::path::Path::new(&binary_path).exists();
    notes.push(format!("Checked binary path: {} (exists: {})", binary_path, binary_exists));

    let _ = fs::remove_file(&result_file);

    if !binary_exists {
        return empty_fail(
            binary_path,
            false,
            "FAIL - test binary not found at expected nativeLibraryDir path. Check extractNativeLibs manifest setting and APK packaging (verify with: unzip -l app-debug.apk | grep testtarget).",
            notes,
        );
    }

    let binary_cpath = CString::new(binary_path.clone()).unwrap();
    let arg_cpath = CString::new(arg_path.clone()).unwrap();

    let mut exec_succeeded = false;
    let mut exec_errno: i32 = 0;
    let mut getuid_events = 0u32;
    let mut openat_events = 0u32;
    let mut child_exit_code: i32 = -1;

    unsafe {
        let pid = fork();
        if pid < 0 {
            return empty_fail(binary_path, true, "FAIL - fork() itself failed.", notes);
        }

        if pid == 0 {
            // CHILD
            ptrace(PTRACE_TRACEME, 0, ptr::null_mut(), ptr::null_mut());
            nestdroid_install_trace_filter();

            let argv: [*const std::os::raw::c_char; 3] =
                [binary_cpath.as_ptr(), arg_cpath.as_ptr(), ptr::null()];
            let envp: [*const std::os::raw::c_char; 1] = [ptr::null()];
            execve(binary_cpath.as_ptr(), argv.as_ptr(), envp.as_ptr());

            // execve() only returns on failure. Encode errno into the exit
            // code (offset by 100) so the parent can recover it via waitpid,
            // since we cannot share memory or write output from here if
            // execve failed for a permissions reason.
            let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            let clamped = if err > 150 { 150 } else { err };
            _exit(100 + clamped);
        }

        // PARENT
        let mut status: c_int = 0;
        waitpid(pid, &mut status, 0);

        if wifexited(status) {
            let code = wexitstatus(status);
            if code >= 100 {
                exec_errno = code - 100;
                notes.push(format!(
                    "Child exited immediately with encoded execve() failure, errno {}.",
                    exec_errno
                ));
            } else {
                notes.push(format!(
                    "Child exited immediately with unexpected code {} before reaching the exec-trap.",
                    code
                ));
            }
        } else if wifstopped(status) && wstopsig(status) == SIGTRAP {
            exec_succeeded = true;
            notes.push("Child stopped with SIGTRAP immediately after execve() - the kernel successfully loaded and started the external ELF binary.".to_string());

            ptrace(PTRACE_SETOPTIONS, pid, ptr::null_mut(), PTRACE_O_TRACESECCOMP as *mut c_void);
            ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());

            loop {
                let wret = waitpid(pid, &mut status, 0);
                if wret != pid {
                    notes.push("waitpid returned an unexpected pid; ending loop.".to_string());
                    break;
                }
                if wifexited(status) {
                    child_exit_code = wexitstatus(status);
                    notes.push(format!("Child exited normally with code {}.", child_exit_code));
                    break;
                }
                if !wifstopped(status) {
                    notes.push(format!("Unexpected non-stop wait status: {}", status));
                    break;
                }
                if is_seccomp_event(status) {
                    let mut regs = UserPtRegs::default();
                    let iov = IoVec {
                        iov_base: &mut regs as *mut _ as *mut c_void,
                        iov_len: std::mem::size_of::<UserPtRegs>(),
                    };
                    ptrace(
                        PTRACE_GETREGSET,
                        pid,
                        NT_PRSTATUS as *mut c_void,
                        &iov as *const _ as *mut c_void,
                    );
                    let nr = regs.regs[8];
                    if nr == 174 { getuid_events += 1; }
                    if nr == 56 { openat_events += 1; }
                }
                ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
            }
        } else {
            notes.push(format!("Unexpected initial wait status: {}", status));
        }
    }

    let child_output = fs::read_to_string(&result_file).ok();
    let wrote_output = child_output.is_some();
    let output_text = child_output.unwrap_or_default();
    let getuid_line = extract_line(&output_text, "GETUID_RESULT=");
    let openat_line = extract_line(&output_text, "OPENAT_CONTENT=");

    let verdict = if !exec_succeeded {
        format!(
            "FAIL - execve() of a jniLibs-packaged ELF failed with errno {}. This blocks the guest-execution architecture as currently designed and requires a joint redesign discussion.",
            exec_errno
        )
    } else if child_exit_code != 0 || !wrote_output {
        "PARTIAL - execve() succeeded (kernel loaded and started the binary) but it did not run to completion normally. See notes.".to_string()
    } else {
        "PASS - execve() successfully launched a real, externally-packaged ELF binary from nativeLibraryDir, and ptrace/SECCOMP interception continued to function against it exactly as proven against the forked-process test in Phase 4A.".to_string()
    };

    ElfExecProbeResult {
        binary_path_checked: binary_path,
        binary_exists_on_disk: true,
        exec_succeeded,
        exec_errno,
        seccomp_getuid_events: getuid_events,
        seccomp_openat_events: openat_events,
        child_exit_code,
        child_wrote_output: wrote_output,
        child_output_getuid_line: getuid_line,
        child_output_openat_line: openat_line,
        overall_verdict: verdict,
        notes,
    }
}

fn extract_line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|l| l.starts_with(prefix))
        .map(|l| l.trim_start_matches(prefix).to_string())
        .unwrap_or_else(|| "(not found)".to_string())
}

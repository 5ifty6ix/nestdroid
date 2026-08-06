use libc::{c_int, c_void, pid_t};
use serde::Serialize;
use std::ffi::CString;
use std::fs;
use std::ptr;

use crate::ptrace_defs::*;

extern "C" {
    fn fork() -> pid_t;
    fn waitpid(pid: pid_t, status: *mut c_int, options: c_int) -> pid_t;
    fn _exit(status: c_int) -> !;
    fn nestdroid_install_trace_filter() -> c_int;
}

const SPOOFED_UID: i64 = 1337;

#[derive(Serialize)]
pub struct SupervisorResult {
    pub spawn_ok: bool,
    pub getuid_intercepted: bool,
    pub getuid_real_value: i64,
    pub getuid_spoofed_to: i64,
    pub getuid_child_observed: String,
    pub openat_intercepted: bool,
    pub openat_path_rewritten: bool,
    pub openat_child_read_content: String,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

fn read_remote_memory(pid: pid_t, addr: *mut c_void, buf: &mut [u8]) {
    let mut i = 0;
    while i < buf.len() {
        let word = unsafe { ptrace(PTRACE_PEEKDATA, pid, (addr as usize + i) as *mut c_void, ptr::null_mut()) };
        let word_bytes = word.to_ne_bytes();
        let copy_len = std::cmp::min(8, buf.len() - i);
        buf[i..i+copy_len].copy_from_slice(&word_bytes[..copy_len]);
        i += 8;
    }
}

fn write_remote_memory(pid: pid_t, addr: *mut c_void, data: &[u8]) -> bool {
    let mut i = 0;
    while i < data.len() {
        let mut word_bytes = [0u8; 8];
        let copy_len = std::cmp::min(8, data.len() - i);
        
        if copy_len < 8 {
            let existing = unsafe { ptrace(PTRACE_PEEKDATA, pid, (addr as usize + i) as *mut c_void, ptr::null_mut()) };
            word_bytes = existing.to_ne_bytes();
        }
        
        word_bytes[..copy_len].copy_from_slice(&data[i..i+copy_len]);
        let word = i64::from_ne_bytes(word_bytes);
        
        let ret = unsafe { ptrace(PTRACE_POKEDATA, pid, (addr as usize + i) as *mut c_void, word as usize as *mut c_void) };
        if ret < 0 { return false; }
        i += 8;
    }
    true
}

pub fn run_supervisor_test(private_dir: &str) -> SupervisorResult {
    let mut notes: Vec<String> = Vec::new();

    let original_marker = format!("{}/original.txt", private_dir);
    let redirected_marker = format!("{}/redirected.txt", private_dir);
    let result_file = format!("{}/test_target_output.txt", private_dir);

    let _ = fs::remove_file(&original_marker);
    let _ = fs::remove_file(&result_file);
    if fs::write(&redirected_marker, b"NESTDROID_REDIRECT_PROOF_12345").is_err() {
        return fail_result(vec!["Could not write redirected.txt marker file.".to_string()]);
    }

    let original_arg = match CString::new(original_marker.clone()) {
        Ok(c) => c,
        Err(_) => return fail_result(vec!["Path contained a null byte.".to_string()]),
    };
    let result_cpath = match CString::new(result_file.clone()) {
        Ok(c) => c,
        Err(_) => return fail_result(vec!["Path contained a null byte.".to_string()]),
    };

    let mut getuid_intercepted = false;
    let mut getuid_real: i64 = -1;
    let mut openat_intercepted = false;
    let mut openat_rewritten = false;

    unsafe {
        let pid = fork();
        if pid < 0 {
            return fail_result(vec!["fork() failed.".to_string()]);
        }

        if pid == 0 {
            // CHILD PROCESS
            ptrace(PTRACE_TRACEME, 0, ptr::null_mut(), ptr::null_mut());
            libc::raise(libc::SIGSTOP); // Stop so parent can attach options

            if nestdroid_install_trace_filter() != 0 {
                _exit(120);
            }

            // 1. Trigger getuid (intercepted)
            let uid = libc::getuid();

            // 2. Trigger openat (intercepted and rewritten)
            let fd = libc::open(original_arg.as_ptr(), libc::O_RDONLY);
            let mut buf = [0u8; 128];
            let mut read_len = 0;
            if fd >= 0 {
                read_len = libc::read(fd, buf.as_mut_ptr() as *mut libc::c_void, 127);
                if read_len < 0 { read_len = 0; }
                libc::close(fd);
            }

            // 3. Write results to file natively
            let out_fd = libc::open(result_cpath.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC, 0o644);
            if out_fd >= 0 {
                let uid_str = format!("GETUID_RESULT={}\n", uid);
                libc::write(out_fd, uid_str.as_ptr() as *const libc::c_void, uid_str.len());

                if fd >= 0 {
                    let prefix = b"OPENAT_CONTENT=";
                    libc::write(out_fd, prefix.as_ptr() as *const libc::c_void, prefix.len());
                    libc::write(out_fd, buf.as_ptr() as *const libc::c_void, read_len as usize);
                    libc::write(out_fd, b"\n".as_ptr() as *const libc::c_void, 1);
                } else {
                    let err_str = b"OPENAT_CONTENT=OPEN_FAILED\n";
                    libc::write(out_fd, err_str.as_ptr() as *const libc::c_void, err_str.len());
                }
                libc::close(out_fd);
            }

            _exit(0);
        }

        // PARENT PROCESS
        let mut status: c_int = 0;
        waitpid(pid, &mut status, 0);

        if !(wifstopped(status) && wstopsig(status) == libc::SIGSTOP) {
            notes.push(format!("Child did not stop with SIGSTOP as expected. Status: {}", status));
            return fail_result(notes);
        }

        ptrace(PTRACE_SETOPTIONS, pid, ptr::null_mut(), PTRACE_O_TRACESECCOMP as *mut c_void);
        ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());

        loop {
            let wret = waitpid(pid, &mut status, 0);
            if wret != pid {
                notes.push("waitpid returned an unexpected pid; ending loop.".to_string());
                break;
            }

            if wifexited(status) {
                notes.push(format!("Test target exited with code {}.", wexitstatus(status)));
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
                ptrace(PTRACE_GETREGSET, pid, NT_PRSTATUS as *mut c_void, &iov as *const _ as *mut c_void);

                let syscall_nr = regs.regs[8];

                if syscall_nr == 174 {
                    getuid_intercepted = true;
                    ptrace(PTRACE_SYSCALL, pid, ptr::null_mut(), ptr::null_mut());
                    waitpid(pid, &mut status, 0);

                    if wifstopped(status) {
                        let mut exit_regs = UserPtRegs::default();
                        let exit_iov = IoVec {
                            iov_base: &mut exit_regs as *mut _ as *mut c_void,
                            iov_len: std::mem::size_of::<UserPtRegs>(),
                        };
                        ptrace(PTRACE_GETREGSET, pid, NT_PRSTATUS as *mut c_void, &exit_iov as *const _ as *mut c_void);
                        getuid_real = exit_regs.regs[0] as i64;
                        exit_regs.regs[0] = SPOOFED_UID as u64;
                        ptrace(PTRACE_SETREGSET, pid, NT_PRSTATUS as *mut c_void, &exit_iov as *const _ as *mut c_void);
                        notes.push(format!("getuid(): real value was {}, overwritten to {} before returning to child.", getuid_real, SPOOFED_UID));
                    }
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                } else if syscall_nr == 56 {
                    openat_intercepted = true;
                    let remote_ptr = regs.regs[1] as *mut c_void;

                    let mut buf = [0u8; 256];
                    read_remote_memory(pid, remote_ptr, &mut buf);

                    let read_path = std::ffi::CStr::from_bytes_until_nul(&buf)
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    notes.push(format!("openat() original path argument observed: {}", read_path));

                    if read_path == original_marker {
                        if let Ok(new_path) = CString::new(redirected_marker.clone()) {
                            let new_bytes = new_path.as_bytes_with_nul();
                            if new_bytes.len() <= buf.len() {
                                if write_remote_memory(pid, remote_ptr, new_bytes) {
                                    openat_rewritten = true;
                                    notes.push(format!("Rewrote openat() path in-place to: {}", redirected_marker));
                                } else {
                                    notes.push("PTRACE_POKEDATA failed to write.".to_string());
                                }
                            } else {
                                notes.push("Redirected path longer than original buffer space.".to_string());
                            }
                        }
                    }

                    ptrace(PTRACE_SYSCALL, pid, ptr::null_mut(), ptr::null_mut());
                    waitpid(pid, &mut status, 0);
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                } else {
                    ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                }
            } else {
                ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
            }
        }
    }

    let child_output = fs::read_to_string(&result_file)
        .unwrap_or_else(|_| "(no output file found — child may not have run to completion)".to_string());
    let getuid_child_observed = extract_line(&child_output, "GETUID_RESULT=");
    let openat_child_read = extract_line(&child_output, "OPENAT_CONTENT=");

    let verdict = if getuid_intercepted
        && getuid_child_observed.trim() == SPOOFED_UID.to_string()
        && openat_intercepted
        && openat_rewritten
        && openat_child_read.contains("NESTDROID_REDIRECT_PROOF")
    {
        "PASS - full syscall interception + register/memory rewrite loop confirmed end-to-end. The child process itself observed both spoofed values."
    } else if getuid_intercepted || openat_intercepted {
        "PARTIAL - interception occurred but the child did not observe the expected rewritten value(s). See notes and child output fields."
    } else {
        "FAIL - no syscalls were intercepted at all. SECCOMP_RET_TRACE is not reaching the ptrace supervisor as expected."
    };

    SupervisorResult {
        spawn_ok: true,
        getuid_intercepted,
        getuid_real_value: getuid_real,
        getuid_spoofed_to: SPOOFED_UID,
        getuid_child_observed,
        openat_intercepted,
        openat_path_rewritten: openat_rewritten,
        openat_child_read_content: openat_child_read,
        overall_verdict: verdict.to_string(),
        notes,
    }
}

fn extract_line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|l| l.starts_with(prefix))
        .map(|l| l.trim_start_matches(prefix).to_string())
        .unwrap_or_else(|| "(not found in child output)".to_string())
}

fn fail_result(notes: Vec<String>) -> SupervisorResult {
    SupervisorResult {
        spawn_ok: false,
        getuid_intercepted: false,
        getuid_real_value: -1,
        getuid_spoofed_to: SPOOFED_UID,
        getuid_child_observed: String::new(),
        openat_intercepted: false,
        openat_path_rewritten: false,
        openat_child_read_content: String::new(),
        overall_verdict: "FAIL - supervisor could not complete the test sequence.".to_string(),
        notes,
    }
}

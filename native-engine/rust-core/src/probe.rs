use libc::{c_char, c_int, c_long, c_void, pid_t};
use std::ffi::CString;
use std::ptr;
use serde::Serialize;

extern "C" {
    fn fork() -> pid_t;
    fn ptrace(request: c_int, pid: pid_t, addr: *mut c_void, data: *mut c_void) -> c_long;
    fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> c_int;
    fn waitpid(pid: pid_t, status: *mut c_int, options: c_int) -> pid_t;
    fn _exit(status: c_int) -> !;
    fn nestdroid_install_probe_seccomp_filter() -> c_int;
}

const PTRACE_TRACEME: c_int = 0;
const PTRACE_CONT: c_int = 7;
const SIGTRAP: c_int = 5;

fn wifstopped(status: c_int) -> bool { (status & 0xff) == 0x7f }
fn wstopsig(status: c_int) -> c_int { (status >> 8) & 0xff }
fn wifexited(status: c_int) -> bool { (status & 0x7f) == 0 }
fn wexitstatus(status: c_int) -> c_int { (status >> 8) & 0xff }

#[derive(Serialize)]
pub struct ProbeResult {
    pub fork_ok: bool,
    pub ptrace_execve_trap_detected: bool,
    pub seccomp_install_errno: i32,
    pub overall_verdict: String,
    pub notes: Vec<String>,
}

pub fn run_capability_probe() -> ProbeResult {
    let mut notes: Vec<String> = Vec::new();

    unsafe {
        // ---------- PTRACE TEST ----------
        let pid = fork();

        if pid < 0 {
            return ProbeResult {
                fork_ok: false,
                ptrace_execve_trap_detected: false,
                seccomp_install_errno: 0,
                overall_verdict: "FAIL - fork() itself failed. Something is very wrong at a basic process-creation level.".to_string(),
                notes: vec!["fork() returned a negative pid".to_string()],
            };
        }

        if pid == 0 {
            // CHILD: request tracing, then exec a trivial binary.
            // A successful PTRACE_TRACEME + execve sequence causes the
            // kernel to deliver SIGTRAP to this child at the moment
            // execve completes, with the parent observing it via waitpid.
            let traceme_ret = ptrace(PTRACE_TRACEME, 0, ptr::null_mut(), ptr::null_mut());
            if traceme_ret != 0 {
                _exit(101);
            }

            let path = CString::new("/system/bin/true").unwrap();
            let argv: [*const c_char; 2] = [path.as_ptr(), ptr::null()];
            let envp: [*const c_char; 1] = [ptr::null()];
            execve(path.as_ptr(), argv.as_ptr(), envp.as_ptr());

            // execve only returns on failure
            _exit(102);
        }

        // PARENT
        let mut status: c_int = 0;
        let wret = waitpid(pid, &mut status, 0);

        let mut execve_trap_detected = false;

        if wret == pid {
            if wifstopped(status) && wstopsig(status) == SIGTRAP {
                execve_trap_detected = true;
                notes.push("Child stopped with SIGTRAP at execve as expected — ptrace() is functional on this device.".to_string());
                // let it finish naturally
                ptrace(PTRACE_CONT, pid, ptr::null_mut(), ptr::null_mut());
                waitpid(pid, &mut status, 0);
            } else if wifexited(status) {
                let code = wexitstatus(status);
                notes.push(format!(
                    "Child exited early with code {} instead of trapping at execve — ptrace() appears blocked (code 101 = PTRACE_TRACEME failed, 102 = execve failed).",
                    code
                ));
            } else {
                notes.push(format!("Unexpected wait status value: {}", status));
            }
        } else {
            notes.push("waitpid() did not return the expected child pid.".to_string());
        }

        // ---------- SECCOMP TEST ----------
        // Run in a fresh, throwaway child so a catastrophic failure here
        // (e.g. a broken OEM kernel seccomp implementation) cannot take
        // down the main app process.
        let seccomp_pid = fork();
        let mut seccomp_errno: i32 = -999; // sentinel: fork itself failed

        if seccomp_pid == 0 {
            let ret = nestdroid_install_probe_seccomp_filter();
            _exit(if ret == 0 { 0 } else { (-ret) as c_int });
        } else if seccomp_pid > 0 {
            let mut sstatus: c_int = 0;
            waitpid(seccomp_pid, &mut sstatus, 0);
            if wifexited(sstatus) {
                seccomp_errno = wexitstatus(sstatus);
            }
        }

        if seccomp_errno == 0 {
            notes.push("SECCOMP_SET_MODE_FILTER succeeded — seccomp-bpf is functional on this device.".to_string());
        } else {
            notes.push(format!("SECCOMP_SET_MODE_FILTER failed with errno {}.", seccomp_errno));
        }

        let seccomp_ok = seccomp_errno == 0;

        let verdict = if execve_trap_detected && seccomp_ok {
            "PASS - ptrace() and SECCOMP-BPF are both functional. NestDroid's core architecture is viable on this device."
        } else if execve_trap_detected && !seccomp_ok {
            "PARTIAL - ptrace() works but SECCOMP install failed. A SECCOMP-free fast-path design will be needed."
        } else if !execve_trap_detected && seccomp_ok {
            "PARTIAL - SECCOMP works but ptrace() appears blocked. This is more serious - ptrace is core to the VFS redirection design."
        } else {
            "FAIL - Both ptrace() and SECCOMP appear blocked by OEM/SELinux policy on this device. Architecture requires fundamental rework."
        };

        ProbeResult {
            fork_ok: true,
            ptrace_execve_trap_detected: execve_trap_detected,
            seccomp_install_errno: seccomp_errno,
            overall_verdict: verdict.to_string(),
            notes,
        }
    }
}

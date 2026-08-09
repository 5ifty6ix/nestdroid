#![allow(dead_code)]

use libc::{c_int, c_long, c_void, pid_t};

pub const PTRACE_TRACEME: c_int = 0;
pub const PTRACE_PEEKDATA: c_int = 2;
pub const PTRACE_POKEDATA: c_int = 5;
pub const PTRACE_CONT: c_int = 7;
pub const PTRACE_SYSCALL: c_int = 24;
pub const PTRACE_SETOPTIONS: c_int = 0x4200;
pub const PTRACE_GETEVENTMSG: c_int = 0x4201;
pub const PTRACE_GETREGSET: c_int = 0x4204;
pub const PTRACE_SETREGSET: c_int = 0x4205;

pub const PTRACE_O_TRACESECCOMP: c_long = 0x00000080;
pub const PTRACE_EVENT_SECCOMP: c_int = 7;

pub const NT_PRSTATUS: c_int = 1;
pub const SIGTRAP: c_int = 5;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserPtRegs {
    pub regs: [u64; 31],
    pub sp: u64,
    pub pc: u64,
    pub pstate: u64,
}

impl Default for UserPtRegs {
    fn default() -> Self {
        UserPtRegs { regs: [0u64; 31], sp: 0, pc: 0, pstate: 0 }
    }
}

#[repr(C)]
pub struct IoVec {
    pub iov_base: *mut c_void,
    pub iov_len: usize,
}

extern "C" {
    pub fn ptrace(request: c_int, pid: pid_t, addr: *mut c_void, data: *mut c_void) -> c_long;
    pub fn waitpid(pid: pid_t, status: *mut c_int, options: c_int) -> pid_t;
}

pub fn wifstopped(status: c_int) -> bool { (status & 0xff) == 0x7f }
pub fn wstopsig(status: c_int) -> c_int { (status >> 8) & 0xff }
pub fn wifexited(status: c_int) -> bool { (status & 0x7f) == 0 }
pub fn wexitstatus(status: c_int) -> c_int { (status >> 8) & 0xff }

pub fn is_seccomp_event(status: c_int) -> bool {
    (status >> 8) == (SIGTRAP | (PTRACE_EVENT_SECCOMP << 8))
}

pub unsafe fn get_regs(pid: pid_t, regs: &mut UserPtRegs) -> bool {
    let iov = IoVec {
        iov_base: regs as *mut _ as *mut c_void,
        iov_len: std::mem::size_of::<UserPtRegs>(),
    };
    ptrace(PTRACE_GETREGSET, pid, NT_PRSTATUS as *mut c_void, &iov as *const _ as *mut c_void) != -1
}

pub unsafe fn set_regs(pid: pid_t, regs: &UserPtRegs) -> bool {
    let iov = IoVec {
        iov_base: regs as *const _ as *mut c_void,
        iov_len: std::mem::size_of::<UserPtRegs>(),
    };
    ptrace(PTRACE_SETREGSET, pid, NT_PRSTATUS as *mut c_void, &iov as *const _ as *mut c_void) != -1
}

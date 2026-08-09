use libc::{c_int, pid_t};
use std::ptr;
use crate::ptrace_defs::*;

unsafe fn write_u32(pid: pid_t, addr: u64, val: u32) -> bool {
    if let Some(existing) = crate::rewrite_engine::peek_word(pid, addr) {
        let mut bytes = existing.to_ne_bytes();
        let val_bytes = val.to_ne_bytes();
        bytes[0..4].copy_from_slice(&val_bytes);
        let new_word = u64::from_ne_bytes(bytes);
        crate::rewrite_engine::poke_word(pid, addr, new_word)
    } else {
        false
    }
}

pub unsafe fn handle_identity_syscall(
    pid: pid_t,
    entry_regs: &UserPtRegs,
    notes: &mut Vec<String>,
) -> bool {
    let nr = entry_regs.regs[8];

    // Let the syscall execute normally first
    crate::ptrace_defs::ptrace(PTRACE_SYSCALL, pid, ptr::null_mut(), ptr::null_mut());
    let mut status: c_int = 0;
    crate::ptrace_defs::waitpid(pid, &mut status, 0);

    if !wifstopped(status) {
        notes.push(format!("handle_identity_syscall: child did not stop at exit for nr {}", nr));
        return false;
    }

    let mut exit_regs = UserPtRegs::default();
    if !crate::ptrace_defs::get_regs(pid, &mut exit_regs) {
        notes.push("handle_identity_syscall: get_regs failed".to_string());
        return false;
    }

    match nr {
        174 | 175 | 176 | 177 => {
            exit_regs.regs[0] = 0; // Spoof to root (0)
            crate::ptrace_defs::set_regs(pid, &exit_regs);
            notes.push(format!("Spoofed syscall {} to return 0", nr));
        }
        148 | 150 => {
            let r_ptr = entry_regs.regs[0];
            let e_ptr = entry_regs.regs[1];
            let s_ptr = entry_regs.regs[2];

            // Write 0 to the provided memory pointers (uid_t/gid_t is 32-bit)
            if r_ptr != 0 { write_u32(pid, r_ptr, 0); }
            if e_ptr != 0 { write_u32(pid, e_ptr, 0); }
            if s_ptr != 0 { write_u32(pid, s_ptr, 0); }

            exit_regs.regs[0] = 0; // Success
            crate::ptrace_defs::set_regs(pid, &exit_regs);
            notes.push(format!("Spoofed getresuid/gid (nr {}) pointers to 0", nr));
        }
        158 => {
            exit_regs.regs[0] = 0; // 0 supplementary groups
            crate::ptrace_defs::set_regs(pid, &exit_regs);
            notes.push("Spoofed getgroups to return 0".to_string());
        }
        _ => {}
    }
    true
}

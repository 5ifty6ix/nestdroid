use libc::{c_int, c_void, pid_t};
use std::ptr;

use crate::ptrace_defs::*;

pub unsafe fn peek_word(pid: pid_t, addr: u64) -> Option<u64> {
    *libc::__errno() = 0;
    let ret = crate::ptrace_defs::ptrace(
        PTRACE_PEEKDATA,
        pid,
        addr as *mut c_void,
        ptr::null_mut(),
    );
    if ret == -1 && *libc::__errno() != 0 {
        None
    } else {
        Some(ret as u64)
    }
}

pub unsafe fn poke_word(pid: pid_t, addr: u64, value: u64) -> bool {
    let ret = crate::ptrace_defs::ptrace(
        PTRACE_POKEDATA,
        pid,
        addr as *mut c_void,
        value as *mut c_void,
    );
    ret != -1
}

pub unsafe fn read_remote_cstring(pid: pid_t, addr: u64, max_len: usize) -> Option<Vec<u8>> {
    let mut result = Vec::new();
    let mut cur_addr = addr;
    while result.len() < max_len {
        let word = peek_word(pid, cur_addr)?;
        let bytes = word.to_ne_bytes();
        for b in bytes.iter() {
            if *b == 0 {
                return Some(result);
            }
            result.push(*b);
            if result.len() >= max_len {
                break;
            }
        }
        cur_addr += 8;
    }
    Some(result)
}

pub unsafe fn write_remote_bytes(pid: pid_t, addr: u64, data: &[u8]) -> bool {
    let mut full = data.to_vec();
    full.push(0);

    let mut offset = 0usize;
    while offset < full.len() {
        let remaining = full.len() - offset;
        let word_addr = addr + offset as u64;

        if remaining >= 8 {
            let mut word_bytes = [0u8; 8];
            word_bytes.copy_from_slice(&full[offset..offset + 8]);
            let word = u64::from_ne_bytes(word_bytes);
            if !poke_word(pid, word_addr, word) {
                return false;
            }
            offset += 8;
        } else {
            let existing = match peek_word(pid, word_addr) {
                Some(w) => w,
                None => return false,
            };
            let mut word_bytes = existing.to_ne_bytes();
            word_bytes[..remaining].copy_from_slice(&full[offset..]);
            let word = u64::from_ne_bytes(word_bytes);
            if !poke_word(pid, word_addr, word) {
                return false;
            }
            offset += remaining;
        }
    }
    true
}

pub fn find_rewrite(original: &str, table: &[(String, String)]) -> Option<String> {
    for (from_prefix, to_prefix) in table {
        if let Some(suffix) = original.strip_prefix(from_prefix.as_str()) {
            return Some(format!("{}{}", to_prefix, suffix));
        }
    }
    None
}

pub unsafe fn apply_rewrite(
    pid: pid_t,
    regs: &UserPtRegs,
    original: &str,
    rewritten: &str,
    notes: &mut Vec<String>,
) -> bool {
    let path_ptr = regs.regs[1];
    let original_len_with_nul = original.as_bytes().len() + 1;
    let rewritten_len_with_nul = rewritten.as_bytes().len() + 1;

    if rewritten_len_with_nul <= original_len_with_nul {
        if write_remote_bytes(pid, path_ptr, rewritten.as_bytes()) {
            notes.push(format!("In-place rewrite: {} -> {}", original, rewritten));
            // Step to exit stop to maintain state machine consistency with the stack method
            crate::ptrace_defs::ptrace(PTRACE_SYSCALL, pid, ptr::null_mut(), ptr::null_mut());
            let mut status: c_int = 0;
            crate::ptrace_defs::waitpid(pid, &mut status, 0);
            true
        } else {
            notes.push("In-place write_remote_bytes failed.".to_string());
            false
        }
    } else {
        // Stack Allocation Method (Plan C)
        let alloc_size = ((rewritten_len_with_nul as u64) + 15) & !15; // 16-byte align
        let new_sp = regs.sp - alloc_size;

        if !write_remote_bytes(pid, new_sp, rewritten.as_bytes()) {
            notes.push("Failed writing rewritten path to stack memory.".to_string());
            return false;
        }

        let mut injected_regs = *regs;
        injected_regs.regs[1] = new_sp;
        injected_regs.sp = new_sp; // Protect the string from async signals
        if !crate::ptrace_defs::set_regs(pid, &injected_regs) {
            notes.push("Failed to repoint registers to stack memory.".to_string());
            return false;
        }

        // Step to syscall exit
        crate::ptrace_defs::ptrace(PTRACE_SYSCALL, pid, ptr::null_mut(), ptr::null_mut());
        let mut status: c_int = 0;
        crate::ptrace_defs::waitpid(pid, &mut status, 0);

        // Restore original SP and path pointer, preserving x0 (return value)
        let mut exit_regs = UserPtRegs::default();
        if crate::ptrace_defs::get_regs(pid, &mut exit_regs) {
            exit_regs.sp = regs.sp;
            exit_regs.regs[1] = regs.regs[1];
            crate::ptrace_defs::set_regs(pid, &exit_regs);
        }

        notes.push(format!(
            "Stack rewrite: {} -> {} (via sp 0x{:x})",
            original, rewritten, new_sp
        ));
        true
    }
}

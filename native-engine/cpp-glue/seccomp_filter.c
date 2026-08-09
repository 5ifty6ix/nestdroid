#include "seccomp_filter.h"

#include <linux/seccomp.h>
#include <linux/filter.h>
#include <linux/audit.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>
#include <errno.h>
#include <stddef.h>

#define SECCOMP_DATA_NR_OFFSET 0
#define SECCOMP_DATA_ARCH_OFFSET 4

int nestdroid_install_probe_seccomp_filter(void) {
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) {
        return -errno;
    }
    struct sock_filter filter[] = {
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW)
    };
    struct sock_fprog prog;
    prog.len = (unsigned short)(sizeof(filter) / sizeof(filter[0]));
    prog.filter = filter;
    if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &prog) != 0) {
        return -errno;
    }
    return 0;
}

int nestdroid_install_trace_filter(void) {
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) {
        return -errno;
    }

    struct sock_filter filter[] = {
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, SECCOMP_DATA_ARCH_OFFSET),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_AARCH64, 1, 0),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_KILL_PROCESS),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, SECCOMP_DATA_NR_OFFSET),

        /* Jump to TRACE (offset 8) if syscall matches, else continue (offset 0) */
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 56, 8, 0),  // openat
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 148, 7, 0), // getresuid (ARM64: 148)
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 150, 6, 0), // getresgid (ARM64: 150)
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 158, 5, 0), // getgroups
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 174, 4, 0), // getuid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 175, 3, 0), // geteuid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 176, 2, 0), // getgid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 177, 1, 0), // getegid

        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW), // Fallthrough
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRACE), // Target for jumps
    };

    struct sock_fprog prog;
    prog.len = (unsigned short)(sizeof(filter) / sizeof(filter[0]));
    prog.filter = filter;

    if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &prog) != 0) {
        return -errno;
    }
    return 0;
}

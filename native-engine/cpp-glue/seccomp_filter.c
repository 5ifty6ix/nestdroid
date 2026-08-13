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

        /* ENOSYS Shims - Return -38 directly from the kernel! */
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 22,  15, 0), // epoll_pwait
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 279, 14, 0), // memfd_create
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 441, 13, 0), // epoll_pwait2

        /* TRACE Shims - Wake up the ptrace supervisor */
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 48,  10, 0),  // faccessat
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 56,  9, 0),   // openat
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 291, 8, 0),   // statx
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 439, 7, 0),   // faccessat2
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 148, 6, 0),   // getresuid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 150, 5, 0),   // getresgid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 158, 4, 0),   // getgroups
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 174, 3, 0),   // getuid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 175, 2, 0),   // geteuid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 176, 1, 0),   // getgid
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, 177, 0, 1),   // getegid

        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRACE),      // Target for TRACE
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),      // Target for Fallthrough
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | 38), // Target for ENOSYS
    };

    struct sock_fprog prog;
    prog.len = (unsigned short)(sizeof(filter) / sizeof(filter[0]));
    prog.filter = filter;

    if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &prog) != 0) {
        return -errno;
    }
    return 0;
}

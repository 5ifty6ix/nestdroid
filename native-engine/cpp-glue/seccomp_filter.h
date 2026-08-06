#ifndef NESTDROID_SECCOMP_FILTER_H
#define NESTDROID_SECCOMP_FILTER_H

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Installs a minimal, always-allow SECCOMP-BPF filter on the CALLING
 * process/thread. This does not restrict anything (the single BPF
 * instruction unconditionally returns SECCOMP_RET_ALLOW) — its only
 * purpose is to prove that the SECCOMP_SET_MODE_FILTER syscall itself
 * is not blocked by OEM/SELinux policy for this app's domain.
 *
 * Returns 0 on success, or -errno on failure.
 */
int nestdroid_install_probe_seccomp_filter(void);

#ifdef __cplusplus
}
#endif

#endif

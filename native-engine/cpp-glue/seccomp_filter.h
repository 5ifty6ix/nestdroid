#ifndef NESTDROID_SECCOMP_FILTER_H
#define NESTDROID_SECCOMP_FILTER_H

#ifdef __cplusplus
extern "C" {
#endif

int nestdroid_install_probe_seccomp_filter(void);
int nestdroid_install_trace_filter(void);

#ifdef __cplusplus
}
#endif

#endif

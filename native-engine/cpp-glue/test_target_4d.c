#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/epoll.h>
#include <sys/mman.h>
#include <errno.h>
#include <sys/syscall.h>

int main(int argc, char **argv) {
    if (argc < 2) return 1;
    FILE *out = fopen(argv[1], "w");
    if (!out) return 2;

    char base[400];
    strncpy(base, argv[1], sizeof(base) - 1);
    base[sizeof(base) - 1] = 0;
    
    // Strip the filename to get the files_dir
    char *last_slash = strrchr(base, '/');
    if (last_slash != NULL) {
        *last_slash = '\0';
    }

    char p[512];

    // 1. Test statx (syscall 291)
    snprintf(p, sizeof(p), "%s/virtual_root_short/statx_test.txt", base);
    int ret = syscall(291, AT_FDCWD, p, 0, 0, NULL);
    fprintf(out, "STATX_RESULT=%d\n", ret);

    // 2. Test faccessat (syscall 48)
    snprintf(p, sizeof(p), "%s/virtual_root_short/faccessat_test.txt", base);
    ret = syscall(48, AT_FDCWD, p, F_OK, 0);
    fprintf(out, "FACCESSAT_RESULT=%d\n", ret);

    // 3. Test epoll_pwait2 (syscall 441)
    ret = syscall(441, -1, NULL, 0, NULL, NULL);
    fprintf(out, "EPOLL_PWAIT2_ERRNO=%d\n", errno);

    // 4. Test memfd_create (syscall 279)
    ret = syscall(279, "test", 0);
    fprintf(out, "MEMFD_CREATE_ERRNO=%d\n", errno);

    fclose(out);
    return 0;
}

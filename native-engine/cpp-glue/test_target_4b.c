#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <string.h>
#include <errno.h>

static void try_open(const char *path, FILE *out, const char *label) {
    int fd = open(path, O_RDONLY);
    if (fd >= 0) {
        char buf[256];
        memset(buf, 0, sizeof(buf));
        ssize_t n = read(fd, buf, sizeof(buf) - 1);
        (void)n;
        close(fd);
        fprintf(out, "%s_CONTENT=%s\n", label, buf);
    } else {
        fprintf(out, "%s_CONTENT=OPEN_FAILED_ERRNO_%d\n", label, errno);
    }
}

int main(int argc, char **argv) {
    if (argc < 2) return 1;

    char base[400];
    strncpy(base, argv[1], sizeof(base) - 1);
    base[sizeof(base) - 1] = 0;

    char result_path[512];
    snprintf(result_path, sizeof(result_path), "%s/test_target_4b_output.txt", base);
    FILE *out = fopen(result_path, "w");
    if (!out) return 2;

    char p[512];

    snprintf(p, sizeof(p), "%s/virtual_root_short/short_original.txt", base);
    try_open(p, out, "SHORT");

    snprintf(p, sizeof(p), "%s/virtual_root_long/long_original.txt", base);
    try_open(p, out, "LONG");

    snprintf(p, sizeof(p), "%s/virtual_root_control/control_unmatched.txt", base);
    try_open(p, out, "CONTROL");

    fclose(out);
    return 0;
}

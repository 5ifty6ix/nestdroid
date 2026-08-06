#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <string.h>
#include <errno.h>

int main(int argc, char **argv) {
    if (argc < 2) return 1;

    char result_path[512];
    strncpy(result_path, argv[1], sizeof(result_path) - 1);
    result_path[sizeof(result_path) - 1] = '\0';

    char *last_slash = strrchr(result_path, '/');
    if (last_slash != NULL) *last_slash = '\0';
    strncat(result_path, "/test_target_output.txt", sizeof(result_path) - strlen(result_path) - 1);

    FILE *out = fopen(result_path, "w");
    if (out == NULL) return 2;

    long uid_result = (long)getuid();
    fprintf(out, "GETUID_RESULT=%ld\n", uid_result);
    fflush(out);

    int fd = open(argv[1], O_RDONLY);
    if (fd >= 0) {
        char buf[128];
        memset(buf, 0, sizeof(buf));
        ssize_t n = read(fd, buf, sizeof(buf) - 1);
        (void)n;
        close(fd);
        fprintf(out, "OPENAT_CONTENT=%s\n", buf);
    } else {
        fprintf(out, "OPENAT_CONTENT=OPEN_FAILED_ERRNO_%d\n", errno);
    }

    fclose(out);
    return 0;
}

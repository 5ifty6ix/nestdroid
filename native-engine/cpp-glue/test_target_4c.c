#include <stdio.h>
#include <unistd.h>
#include <sys/types.h>

int main(int argc, char **argv) {
    if (argc < 2) return 1;
    FILE *out = fopen(argv[1], "w");
    if (!out) return 2;

    fprintf(out, "UID=%d\n", getuid());
    fprintf(out, "EUID=%d\n", geteuid());
    fprintf(out, "GID=%d\n", getgid());
    fprintf(out, "EGID=%d\n", getegid());

    uid_t ruid = -1, euid = -1, suid = -1;
    getresuid(&ruid, &euid, &suid);
    fprintf(out, "RESUID=%d,%d,%d\n", ruid, euid, suid);

    gid_t rgid = -1, egid = -1, sgid = -1;
    getresgid(&rgid, &egid, &sgid);
    fprintf(out, "RESGID=%d,%d,%d\n", rgid, egid, sgid);

    int groups = getgroups(0, NULL);
    fprintf(out, "GROUPS=%d\n", groups);

    fclose(out);
    return 0;
}

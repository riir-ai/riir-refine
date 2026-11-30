/* Plan 429 T1.2a Step-0 privilege-leg probe.
 * Runs INSIDE an apple/container (kata-kernel) guest. Four legs:
 *   1. CAP_BPF(39)/CAP_SYS_ADMIN(21)/CAP_MAC_ADMIN(33) via CapEff/CapBnd
 *   2. bpffs mount attempt
 *   3. /sys/kernel/btf/vmlinux readable + BTF magic
 *   4. bpf(BPF_PROG_LOAD) of a trivial socket-filter program (decisive)
 * plus a secondary bpf(BPF_MAP_CREATE) evidence row.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mount.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/utsname.h>
#include <unistd.h>
#include <linux/bpf.h>

static unsigned long long cap_read(const char *key) {
    FILE *f = fopen("/proc/self/status", "r");
    char line[256];
    unsigned long long v = 0;
    if (!f) return 0;
    size_t klen = strlen(key);
    while (fgets(line, sizeof line, f)) {
        if (strncmp(line, key, klen) == 0) {
            const char *hex = strchr(line, ':');
            if (hex) v = strtoull(hex + 1, NULL, 16);
            break;
        }
    }
    fclose(f);
    return v;
}

int main(void) {
    struct utsname u;
    uname(&u);
    printf("== identity ==\n");
    printf("uid=%d euid=%d gid=%d\n", getuid(), geteuid(), getgid());
    printf("kernel: %s %s %s\n", u.sysname, u.release, u.machine);

    printf("== caps ==\n");
    unsigned long long eff = cap_read("CapEff");
    unsigned long long bnd = cap_read("CapBnd");
    printf("CapEff=0x%llx CapBnd=0x%llx\n", eff, bnd);
    const char *names[3] = {"CAP_SYS_ADMIN(21)", "CAP_MAC_ADMIN(33)", "CAP_BPF(39)"};
    const int bits[3] = {21, 33, 39};
    for (int i = 0; i < 3; i++) {
        printf("%-20s eff=%s bnd=%s\n", names[i],
               (eff >> bits[i]) & 1ULL ? "YES" : "no",
               (bnd >> bits[i]) & 1ULL ? "YES" : "no");
    }

    printf("== bpffs mount ==\n");
    mkdir("/tmp/bpft", 0755);
    errno = 0;
    int rc = mount("bpf", "/tmp/bpft", "bpf", 0, NULL);
    printf("mount -t bpf: %s (rc=%d errno=%d %s)\n",
           rc == 0 ? "OK" : "FAIL", rc, errno, strerror(errno));
    if (rc == 0) umount("/tmp/bpft");

    printf("== BTF ==\n");
    errno = 0;
    int fd = open("/sys/kernel/btf/vmlinux", O_RDONLY);
    if (fd < 0) {
        printf("/sys/kernel/btf/vmlinux: FAIL (errno=%d %s)\n", errno, strerror(errno));
    } else {
        unsigned char magic[2] = {0, 0};
        ssize_t n = read(fd, magic, 2);
        printf("/sys/kernel/btf/vmlinux: readable bytes=%zd magic=0x%02x%02x (BTF magic little-endian = 9f eb)\n",
               n, magic[0], magic[1]);
        close(fd);
    }

    printf("== bpf(BPF_PROG_LOAD) trivial socket filter ==\n");
    struct bpf_insn insns[2] = {
        { .code = 0xb7, .dst_reg = 0, .src_reg = 0, .off = 0, .imm = 0 }, /* r0 = 0 */
        { .code = 0x95, .dst_reg = 0, .src_reg = 0, .off = 0, .imm = 0 }, /* exit   */
    };
    static char log_buf[64 * 1024];
    memset(log_buf, 0, sizeof log_buf);
    union bpf_attr attr;
    memset(&attr, 0, sizeof attr);
    attr.prog_type = BPF_PROG_TYPE_SOCKET_FILTER;
    attr.insn_cnt = 2;
    attr.insns = (unsigned long long)(uintptr_t)insns;
    attr.license = (unsigned long long)(uintptr_t)"GPL";
    attr.log_level = 1;
    attr.log_size = sizeof log_buf;
    attr.log_buf = (unsigned long long)(uintptr_t)log_buf;
    errno = 0;
    int pfd = (int)syscall(SYS_bpf, BPF_PROG_LOAD, &attr, sizeof(attr));
    if (pfd >= 0) {
        printf("BPF_PROG_LOAD: OK fd=%d -> privilege + verifier leg PROVEN\n", pfd);
        close(pfd);
    } else {
        printf("BPF_PROG_LOAD: FAIL errno=%d (%s)\n", errno, strerror(errno));
        size_t len = strlen(log_buf);
        if (len > 0) {
            printf("verifier log tail:\n");
            fputs(log_buf + (len > 800 ? len - 800 : 0), stdout);
            printf("[end log]\n");
        }
    }

    printf("== bpf(BPF_MAP_CREATE) array map (secondary) ==\n");
    union bpf_attr mattr;
    memset(&mattr, 0, sizeof mattr);
    mattr.map_type = BPF_MAP_TYPE_ARRAY;
    mattr.key_size = 4;
    mattr.value_size = 8;
    mattr.max_entries = 1;
    errno = 0;
    int mfd = (int)syscall(SYS_bpf, BPF_MAP_CREATE, &mattr, sizeof(mattr));
    if (mfd >= 0) {
        printf("BPF_MAP_CREATE: OK fd=%d\n", mfd);
        close(mfd);
    } else {
        printf("BPF_MAP_CREATE: FAIL errno=%d (%s)\n", errno, strerror(errno));
    }

    /* Evidence row: BPF_PROG_TYPE_LSM registration probe. attach_btf_id=0 is
     * always refused; WHAT it is refused with adjudicates registration:
     *   EINVAL "invalid prog type" -> BPF_PROG_TYPE_LSM not registered
     *     (CONFIG_BPF_LSM=n; the custom-kernel port is the unblock)
     *   anything verifier-shaped (E2BIG/EINVAL about attach_btf_id) -> the
     *     prog type IS registered and the LSM hook is live on this kernel.
     */
    printf("== bpf(BPF_PROG_LOAD) LSM-type registration probe ==\n");
    union bpf_attr lattr;
    memset(&lattr, 0, sizeof lattr);
    lattr.prog_type = BPF_PROG_TYPE_LSM;
    lattr.insn_cnt = 2;
    lattr.insns = (unsigned long long)(uintptr_t)insns;
    lattr.license = (unsigned long long)(uintptr_t)"GPL";
    /* attach_btf_id deliberately 0 */
    errno = 0;
    int lfd = (int)syscall(SYS_bpf, BPF_PROG_LOAD, &lattr, sizeof(lattr));
    if (lfd >= 0) {
        printf("BPF_PROG_TYPE_LSM load: OK fd=%d (unexpected without attach_btf_id!)\n", lfd);
        close(lfd);
    } else {
        printf("BPF_PROG_TYPE_LSM load: FAIL errno=%d (%s)%s\n", errno, strerror(errno),
               errno == EINVAL ? "  [consistent with prog type NOT registered: CONFIG_BPF_LSM=n]"
               : errno == EPERM ? "  [registered but privilege refused]"
               : "  [registered: verifier/attach-stage refusal]");
    }

    return 0;
}

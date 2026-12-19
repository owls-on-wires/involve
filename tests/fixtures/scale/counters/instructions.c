/* instructions: the user-space instructions a command retires, counted
 * natively by the CPU's own counter (Linux perf_event_open), for the
 * scale ladder's stress test (rung AL.4, crates/involve/tests/scale.rs),
 * whose runs callgrind would take hours to days to count.
 *
 *   instructions OUT [--preload SO] COMMAND [ARG...]
 *
 * runs COMMAND in this environment (with LD_PRELOAD=SO added for COMMAND
 * alone, given --preload: the stress test's heap counter, peakheap.c,
 * which so counts COMMAND's heap and not this program's) and writes
 * "instructions N" to OUT
 * when it has exited, N summed over every thread it started (the counter
 * is inherited and read after the last has exited).  COMMAND's exit
 * status is this program's.  The counter is opened stopped on the child
 * before it executes COMMAND and enabled by the exec itself, so the count
 * starts at COMMAND's first instruction (the dynamic loader's included,
 * as callgrind's does) and holds none of this program's.
 *
 * On a hybrid CPU (Intel's P- and E-cores, /sys/devices/cpu_core) the
 * generic instructions event counts on the P-cores alone, so a thread
 * that ran on an E-core would be lost: the child is pinned to the P-cores
 * (cpu_core/cpus) and counted by that PMU's own type.  Elsewhere every
 * core is one PMU and nothing is pinned.  A count the kernel scaled
 * (the counter shared, time_running below time_enabled) or a counter the
 * kernel refuses (perf_event_paranoid above 2, a container's seccomp) is
 * an error by name and exit 70, never a number. */
#define _GNU_SOURCE
#include <errno.h>
#include <linux/perf_event.h>
#include <sched.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static int fail(const char *what) {
    fprintf(stderr, "instructions: %s: %s\n", what, strerror(errno));
    return 70;
}

/* "0-15" or "0-7,16,18-19" into a set; 0 if the file is absent */
static int cpu_list(const char *path, cpu_set_t *set) {
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    char b[512];
    size_t n = fread(b, 1, sizeof b - 1, f);
    fclose(f);
    b[n] = 0;
    CPU_ZERO(set);
    int any = 0;
    for (char *p = b; *p && *p != '\n';) {
        char *e;
        long lo = strtol(p, &e, 10), hi = lo;
        if (e == p) return 0;
        if (*e == '-') { p = e + 1; hi = strtol(p, &e, 10); }
        for (long c = lo; c <= hi && c < CPU_SETSIZE; c++) { CPU_SET((int)c, set); any = 1; }
        p = (*e == ',') ? e + 1 : e;
    }
    return any;
}

static long pmu_type(void) {
    FILE *f = fopen("/sys/devices/cpu_core/type", "r");
    if (!f) return PERF_TYPE_HARDWARE;
    long t = -1;
    if (fscanf(f, "%ld", &t) != 1) t = -1;
    fclose(f);
    return t;
}

int main(int argc, char **argv) {
    int cmd = 2;
    const char *preload = NULL;
    if (argc > 3 && strcmp(argv[2], "--preload") == 0) {
        preload = argv[3];
        cmd = 4;
    }
    if (argc <= cmd) {
        fprintf(stderr, "usage: instructions OUT [--preload SO] COMMAND [ARG...]\n");
        return 64;
    }
    cpu_set_t pcores;
    int hybrid = cpu_list("/sys/devices/cpu_core/cpus", &pcores);
    long type = pmu_type();
    if (type < 0) { errno = EINVAL; return fail("/sys/devices/cpu_core/type"); }
    pid_t child = fork();
    if (child < 0) return fail("fork");
    if (child == 0) {
        if (hybrid && sched_setaffinity(0, sizeof pcores, &pcores) != 0) _exit(fail("sched_setaffinity"));
        if (preload && setenv("LD_PRELOAD", preload, 1) != 0) _exit(fail("setenv"));
        raise(SIGSTOP);
        execvp(argv[cmd], argv + cmd);
        _exit(fail(argv[cmd]));
    }
    int st;
    if (waitpid(child, &st, WUNTRACED) != child || !WIFSTOPPED(st)) return fail("the child did not stop");
    struct perf_event_attr a;
    memset(&a, 0, sizeof a);
    a.size = sizeof a;
    a.type = (uint32_t)type;
    a.config = type == PERF_TYPE_HARDWARE ? PERF_COUNT_HW_INSTRUCTIONS : 0xc0; /* INST_RETIRED.ANY_P */
    a.disabled = 1;
    a.enable_on_exec = 1;
    a.inherit = 1;
    a.exclude_kernel = 1;
    a.exclude_hv = 1;
    a.read_format = PERF_FORMAT_TOTAL_TIME_ENABLED | PERF_FORMAT_TOTAL_TIME_RUNNING;
    int fd = (int)syscall(SYS_perf_event_open, &a, child, -1, -1, 0);
    if (fd < 0) {
        kill(child, SIGKILL);
        return fail("perf_event_open (kernel.perf_event_paranoid at most 2 is needed)");
    }
    kill(child, SIGCONT);
    if (waitpid(child, &st, 0) != child) return fail("waitpid");
    uint64_t v[3];
    if (read(fd, v, sizeof v) != (ssize_t)sizeof v) return fail("read the counter");
    if (v[1] == 0 || v[2] != v[1]) {
        fprintf(stderr, "instructions: the counter ran %llu of %llu ns: shared, not counted whole\n",
                (unsigned long long)v[2], (unsigned long long)v[1]);
        return 70;
    }
    FILE *o = fopen(argv[1], "w");
    if (!o) return fail(argv[1]);
    fprintf(o, "instructions %llu\n", (unsigned long long)v[0]);
    if (fclose(o) != 0) return fail(argv[1]);
    if (WIFEXITED(st)) return WEXITSTATUS(st);
    return 128 + WTERMSIG(st);
}

/* peakheap.so: the live heap's peak in requested bytes, the quantity
 * DHAT reports as t-gmax, counted natively (AL.3 attempt 2, rule D5'';
 * committed at AL.4 for the scale ladder's stress test,
 * crates/involve/tests/scale.rs, which preloads it).  AL.3 found it equal
 * to DHAT's t-gmax to the byte, and its allocations to DHAT's blocks, on
 * seven runs across the four families (tests/fixtures/scale/at4gb.csv's pairs).
 * Every allocation carries a 16-byte header (its size, and its offset
 * from the block glibc returned, for the aligned ones); the live total
 * is updated on each malloc/calloc/realloc/aligned alloc/free and its
 * maximum is printed to stderr at exit. */
#define _GNU_SOURCE
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>
#include <stdio.h>

extern void *__libc_malloc(size_t);
extern void __libc_free(void *);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);
extern void *__libc_memalign(size_t, size_t);

static _Atomic long long live, peak, nallocs;
#define H 16

static void add(long long d) {
    long long now = __atomic_add_fetch(&live, d, __ATOMIC_RELAXED);
    if (d > 0) {
        __atomic_add_fetch(&nallocs, 1, __ATOMIC_RELAXED);
        long long p = __atomic_load_n(&peak, __ATOMIC_RELAXED);
        while (now > p && !__atomic_compare_exchange_n(&peak, &p, now, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {}
    }
}
static void *tag(char *raw, size_t off, size_t n) {
    if (!raw) return NULL;
    char *p = raw + off;
    ((size_t *)p)[-2] = n;
    ((size_t *)p)[-1] = off;
    add((long long)n);
    return p;
}
void *malloc(size_t n) { return tag(__libc_malloc(n + H), H, n); }
void *calloc(size_t a, size_t b) {
    size_t n;
    if (__builtin_mul_overflow(a, b, &n)) { errno = ENOMEM; return NULL; }
    return tag(__libc_calloc(1, n + H), H, n);
}
void free(void *p) {
    if (!p) return;
    size_t n = ((size_t *)p)[-2], off = ((size_t *)p)[-1];
    add(-(long long)n);
    __libc_free((char *)p - off);
}
static void *aligned(size_t al, size_t n) {
    if (al <= H) return malloc(n);
    return tag(__libc_memalign(al, n + al), al, n);
}
void *realloc(void *p, size_t n) {
    if (!p) return malloc(n);
    if (n == 0) { free(p); return NULL; }
    size_t old = ((size_t *)p)[-2], off = ((size_t *)p)[-1];
    if (off == H) {
        char *raw = __libc_realloc((char *)p - H, n + H);
        if (!raw) return NULL;
        add(-(long long)old);
        return tag(raw, H, n);
    }
    void *q = aligned(off, n);
    if (!q) return NULL;
    memcpy(q, p, old < n ? old : n);
    free(p);
    return q;
}
int posix_memalign(void **out, size_t al, size_t n) {
    void *p = aligned(al, n);
    if (!p) return ENOMEM;
    *out = p;
    return 0;
}
void *aligned_alloc(size_t al, size_t n) { return aligned(al, n); }
void *memalign(size_t al, size_t n) { return aligned(al, n); }
size_t malloc_usable_size(void *p) { return p ? ((size_t *)p)[-2] : 0; }

__attribute__((destructor)) static void report(void) {
    char b[160];
    int k = snprintf(b, sizeof b, "peakheap: t-gmax %lld bytes, %lld allocations, %lld live at exit\n",
                     peak, nallocs, live);
    if (k > 0 && write(2, b, (size_t)k) != k) _exit(70);
}

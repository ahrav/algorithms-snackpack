// Linux only. Count linked calls in a separate single-threaded profile image.
#include <stdio.h>
#include <stdlib.h>

static size_t allocs, growths;
void *__real_malloc(size_t);
void *__real_calloc(size_t, size_t);
void *__real_realloc(void *, size_t);

void *__wrap_malloc(size_t n) {
    ++allocs;
    return __real_malloc(n);
}
void *__wrap_calloc(size_t n, size_t w) {
    ++allocs;
    return __real_calloc(n, w);
}
void *__wrap_realloc(void *p, size_t n) {
    ++growths;
    return __real_realloc(p, n);
}
__attribute__((destructor)) static void report(void) {
    fprintf(stderr, "%zu %zu\n", allocs, growths);
}

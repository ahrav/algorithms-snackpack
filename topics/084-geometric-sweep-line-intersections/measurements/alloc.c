// Optional separate Linux profile. Count requests linked through these symbols.
#include <stdio.h>
#include <stdlib.h>
static size_t requests, bytes;
void *__real_malloc(size_t);
void *__real_calloc(size_t, size_t);
void *__real_realloc(void *, size_t);
void *__wrap_malloc(size_t n) {
    requests++; bytes += n;
    return __real_malloc(n);
}
void *__wrap_calloc(size_t n, size_t width) {
    requests++; bytes += n * width;
    return __real_calloc(n, width);
}
void *__wrap_realloc(void *p, size_t n) {
    requests++; bytes += n;
    return __real_realloc(p, n);
}
__attribute__((destructor)) static void finish(void) {
    fprintf(stderr, "%zu %zu\n", requests, bytes);
}

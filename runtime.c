#include <stdio.h>
#include <stdlib.h>

void print(char* s) {
    printf("%s", s);
}

void print_int(int x) {
    printf("%d\n", x);
}

void* kir_malloc(long size) {
    return malloc(size);
}

void kir_free(void* ptr) {
    free(ptr);
}

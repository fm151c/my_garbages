#include <stdio.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

// inline int func(int);

inline int func(int a) {
    if (a > 10) return 9999;
    else return 8888;
}

int main() {
    printf("%d\n", func(5));
    // printf("%d\n", func2(5));
    return 0;
}

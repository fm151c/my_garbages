#include <stdio.h>

int (*func_a[2])(int a, int b);

int add(int a, int b) {
    return a + b;
}

int mul(int a, int b) {
    return a * b;
}

int main() {
    func_a[0] = add;
    func_a[1] = mul;

    printf("%d, %d\n", func_a[0](1, 2), func_a[1](1, 2));
    return 0;
}

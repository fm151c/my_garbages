#include <stdio.h>

void func(int a, int b, int c) {
    printf("%d, %d, %d\n", a, b, c);
}

int main() {
    int a = 0;
    func(a++, a, a);  // undefined behavior
    return 0;
}

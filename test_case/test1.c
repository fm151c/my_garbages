#include <stdio.h>

#ifdef ABCD
#define AAAA 10
#else
#define AAAA 5
#endif

#if AABB == 1
#define BBBB 20
#else
#define BBBB 10
#endif

int func(int a) {
    return a + a;
}

// abcd
// efjh
int main() {
    func( \
            10);
    /*
     *
     * abcd
     *
     * */
    printf("AAAA: %d\n", AAAA);
    printf("BBBB: %d\n", BBBB);
    return 0;
}

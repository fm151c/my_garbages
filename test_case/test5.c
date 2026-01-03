int printf(const char *restrict format, ...);

enum FUNCTYPE {
    ADD,
    SUB,
};

int add(int a, int b) {
    return a + b;
}

int sub(int a, int b) {
    return a - b;
}


int (*func_sel(enum FUNCTYPE type))(int, int) {
    if (type == ADD) return add;
    if (type == SUB) return sub;
}

int main() {
    printf("%d\n", func_sel(ADD)(1, 2));
    printf("%d\n", func_sel(SUB)(1, 2));
    return 0;
}

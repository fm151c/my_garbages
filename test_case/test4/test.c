inline int func(int a) {
    if (a < 10) return 9999;
    else return 8888;
}

extern int func(int a);


int func2(int a) {
    return func(a);
}

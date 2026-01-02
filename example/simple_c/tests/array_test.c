int main() {
    int a[5];
    a[0] = 10;
    a[1] = 20;
    a[2] = a[0] + a[1];
    print_int(a[2]);

    int i = 0;
    while (i < 5) {
        a[i] = i * 10;
        i = i + 1;
    }

    print_int(a[3]);
    return 0;
}

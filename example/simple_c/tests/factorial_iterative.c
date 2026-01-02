int factorial(int n) {
    int res = 1;
    int i = 1;
    while (i < n + 1) {
        res = res * i;
        i = i + 1;
    }
    return res;
}

int main() {
    print_int(factorial(5));
    return 0;
}

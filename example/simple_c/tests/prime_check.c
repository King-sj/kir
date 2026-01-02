int mod(int a, int b) {
    return a - (a / b) * b;
}

int is_prime(int n) {
    if (n < 2) {
        return 0;
    }
    int i = 2;
    while (i * i < n + 1) {
        if (mod(n, i) == 0) {
            return 0;
        }
        i = i + 1;
    }
    return 1;
}

int main() {
    print_int(is_prime(2));
    print_int(is_prime(4));
    print_int(is_prime(17));
    print_int(is_prime(100));
    return 0;
}

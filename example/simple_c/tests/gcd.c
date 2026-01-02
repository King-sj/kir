int mod(int a, int b) {
    return a - (a / b) * b;
}

int gcd(int a, int b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, mod(a, b));
}

int main() {
    print_int(gcd(48, 18));
    print_int(gcd(101, 103));
    return 0;
}

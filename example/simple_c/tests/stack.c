int stack[100];
int top = 0;

int push(int val) {
    if (top < 100) {
        stack[top] = val;
        top = top + 1;
        return 1;
    }
    return 0;
}

int pop() {
    if (top > 0) {
        top = top - 1;
        return stack[top];
    }
    return 0;
}

int main() {
    push(10);
    push(20);
    push(30);
    print_int(pop());
    print_int(pop());
    print_int(pop());
    return 0;
}

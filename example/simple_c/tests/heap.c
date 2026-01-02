int heap_arr[100];
int size = 0;

int swap(int i, int j) {
    int t = heap_arr[i];
    heap_arr[i] = heap_arr[j];
    heap_arr[j] = t;
    return 0;
}

int push(int val) {
    heap_arr[size] = val;
    int curr = size;
    size = size + 1;

    while (curr > 0) {
        int p = (curr - 1) / 2;
        if (heap_arr[curr] < heap_arr[p]) {
            swap(curr, p);
            curr = p;
        } else {
            return 0;
        }
    }
    return 0;
}

int pop() {
    int ret = heap_arr[0];
    size = size - 1;
    heap_arr[0] = heap_arr[size];

    int curr = 0;
    while (curr * 2 + 1 < size) {
        int left = curr * 2 + 1;
        int right = left + 1;
        int small = left;
        if (right < size) {
            if (heap_arr[right] < heap_arr[left]) {
                small = right;
            }
        }

        if (heap_arr[small] < heap_arr[curr]) {
            swap(curr, small);
            curr = small;
        } else {
            return ret;
        }
    }
    return ret;
}

int main() {
    push(30);
    push(10);
    push(50);
    push(20);
    push(40);

    print_int(pop());
    print_int(pop());
    print_int(pop());
    print_int(pop());
    print_int(pop());
    return 0;
}

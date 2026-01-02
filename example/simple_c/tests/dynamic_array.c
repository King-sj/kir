int heap[10000];
int heap_top = 0;

int malloc(int size) {
    int ptr = heap_top;
    heap_top = heap_top + size;
    return ptr;
}

int vector_new(int cap) {
    int v = malloc(3);
    heap[v] = cap;
    heap[v+1] = 0;
    heap[v+2] = malloc(cap);
    return v;
}

int vector_push(int v, int val) {
    int cap = heap[v];
    int size = heap[v+1];
    int data = heap[v+2];

    if (size < cap) {
        heap[data + size] = val;
        heap[v+1] = size + 1;
        return 1;
    }
    return 0;
}

int vector_get(int v, int idx) {
    int data = heap[v+2];
    return heap[data + idx];
}

int main() {
    int v = vector_new(5);
    vector_push(v, 10);
    vector_push(v, 20);
    vector_push(v, 30);

    print_int(vector_get(v, 0));
    print_int(vector_get(v, 1));
    print_int(vector_get(v, 2));
    return 0;
}

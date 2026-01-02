int heap[10000];
int heap_top = 0;

int malloc(int size) {
    int ptr = heap_top;
    heap_top = heap_top + size;
    return ptr;
}

int list_node_new(int val) {
    int node = malloc(2);
    heap[node] = val;
    heap[node+1] = -1;
    return node;
}

int list_append(int head, int val) {
    int current = head;
    while (heap[current+1] != -1) {
        current = heap[current+1];
    }
    heap[current+1] = list_node_new(val);
    return 0;
}

int list_print(int head) {
    int current = head;
    while (current != -1) {
        print_int(heap[current]);
        current = heap[current+1];
    }
    return 0;
}

int main() {
    int head = list_node_new(1);
    list_append(head, 2);
    list_append(head, 3);
    list_print(head);
    return 0;
}

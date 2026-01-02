int heap[10000];
int heap_top = 0;

int malloc(int size) {
    int ptr = heap_top;
    heap_top = heap_top + size;
    return ptr;
}

int bst_node_new(int val) {
    int node = malloc(3);
    heap[node] = val;
    heap[node+1] = -1;
    heap[node+2] = -1;
    return node;
}

int bst_insert(int root, int val) {
    if (root == -1) {
        return bst_node_new(val);
    }

    int root_val = heap[root];
    if (val < root_val) {
        heap[root+1] = bst_insert(heap[root+1], val);
    } else {
        heap[root+2] = bst_insert(heap[root+2], val);
    }
    return root;
}

int bst_inorder(int root) {
    if (root != -1) {
        bst_inorder(heap[root+1]);
        print_int(heap[root]);
        bst_inorder(heap[root+2]);
    }
    return 0;
}

int main() {
    int root = bst_node_new(5);
    bst_insert(root, 3);
    bst_insert(root, 7);
    bst_insert(root, 1);
    bst_insert(root, 9);

    bst_inorder(root);
    return 0;
}

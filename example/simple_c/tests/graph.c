int heap[10000];
int heap_top = 0;

int malloc(int size) {
    int ptr = heap_top;
    heap_top = heap_top + size;
    return ptr;
}

int adj[100];
int visited[10];

int add_edge(int u, int v) {
    int node = malloc(2);
    heap[node] = v;
    heap[node+1] = adj[u];
    adj[u] = node;
    return 0;
}

int dfs(int u) {
    visited[u] = 1;
    print_int(u);

    int current = adj[u];
    while (current != -1) {
        int v = heap[current];
        if (visited[v] == 0) {
            dfs(v);
        }
        current = heap[current+1];
    }
    return 0;
}

int main() {
    int i = 0;
    while (i < 10) {
        adj[i] = -1;
        visited[i] = 0;
        i = i + 1;
    }

    add_edge(0, 1);
    add_edge(0, 2);
    add_edge(1, 3);
    add_edge(2, 4);

    dfs(0);
    return 0;
}

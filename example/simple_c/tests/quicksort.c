int arr[10];

int swap(int i, int j) {
    int t = arr[i];
    arr[i] = arr[j];
    arr[j] = t;
    return 0;
}

int partition(int low, int high) {
    int pivot = arr[high];
    int i = low - 1;
    int j = low;
    while (j < high) {
        if (arr[j] < pivot) {
            i = i + 1;
            swap(i, j);
        }
        j = j + 1;
    }
    swap(i + 1, high);
    return i + 1;
}

int quicksort(int low, int high) {
    if (low < high) {
        int pi = partition(low, high);
        quicksort(low, pi - 1);
        quicksort(pi + 1, high);
    }
    return 0;
}

int main() {
    arr[0] = 50;
    arr[1] = 30;
    arr[2] = 20;
    arr[3] = 40;
    arr[4] = 10;

    quicksort(0, 4);

    print_int(arr[0]);
    print_int(arr[1]);
    print_int(arr[2]);
    print_int(arr[3]);
    print_int(arr[4]);
    return 0;
}

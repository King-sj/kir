int arr[10];

int main() {
    arr[0] = 5;
    arr[1] = 2;
    arr[2] = 9;
    arr[3] = 1;
    arr[4] = 5;

    int n = 5;
    int i = 0;
    while (i < n) {
        int j = 0;
        while (j < n - 1) {
            if (arr[j] > arr[j+1]) {
                int temp = arr[j];
                arr[j] = arr[j+1];
                arr[j+1] = temp;
            }
            j = j + 1;
        }
        i = i + 1;
    }

    i = 0;
    while (i < n) {
        print_int(arr[i]);
        i = i + 1;
    }
    return 0;
}

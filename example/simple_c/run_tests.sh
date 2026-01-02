#!/bin/bash

# Build simple_c
cargo build

SIMPLE_C="./target/debug/simple_c"
OUTPUT_DIR="target/simple_c_output"

mkdir -p $OUTPUT_DIR

echo "Running tests..."

TOTAL=0
PASSED=0
FAILED=0

run_test() {
    name=$1
    shift
    echo "Testing $name..."
    ((TOTAL++))
    if $SIMPLE_C "$@" -o "$OUTPUT_DIR/$name"; then
        echo "  Compilation: OK"

        # Run and capture output
        "$OUTPUT_DIR/$name" > "$OUTPUT_DIR/$name.out"

        # Compare with .ans
        if [ -f "tests/$name.ans" ]; then
            if diff -u "tests/$name.ans" "$OUTPUT_DIR/$name.out"; then
                echo "  Output: OK"
                ((PASSED++))
            else
                echo "  Output: FAILED (Mismatch)"
                ((FAILED++))
                return 1
            fi
        else
            echo "  Output: SKIPPED (No .ans file)"
            ((PASSED++))
        fi
    else
        echo "  Compilation: FAILED"
        ((FAILED++))
        return 1
    fi
    echo "--------------------------------"
}

run_fail_test() {
    name=$1
    shift
    echo "Testing (Expect Fail) $name..."
    ((TOTAL++))
    if $SIMPLE_C "$@" -o "$OUTPUT_DIR/$name" 2> "$OUTPUT_DIR/$name.err"; then
        echo "  Compilation: UNEXPECTED SUCCESS"
        ((FAILED++))
        return 1
    else
        echo "  Compilation: FAILED (Expected)"

        # Check error message
        if [ -f "tests/$name.err" ]; then
            expected=$(cat "tests/$name.err")
            if grep -Fq "$expected" "$OUTPUT_DIR/$name.err"; then
                echo "  Error Message: OK"
                ((PASSED++))
            else
                echo "  Error Message: FAILED"
                echo "    Expected to find: $expected"
                echo "    Actual output:"
                cat "$OUTPUT_DIR/$name.err"
                ((FAILED++))
                return 1
            fi
        else
             echo "  Error Message: SKIPPED (No .err file)"
             ((PASSED++))
        fi
    fi
    echo "--------------------------------"
}

# Auto-detect single file tests
for test_file in tests/*.c; do
    name=$(basename "$test_file" .c)

    # Skip special files
    if [[ "$name" == "multi_file_main" ]] || \
       [[ "$name" == "lib_math" ]] || \
       [[ "$name" == error_* ]]; then
        continue
    fi

    # Check if .ans exists
    if [ -f "tests/$name.ans" ]; then
        run_test "$name" "$test_file"
    fi
done

# Multi file test
run_test "multi_file" tests/multi_file_main.c tests/lib_math.c
echo "========================================"

# Include test
# run_test "include_test" tests/include_test.c # Already covered by auto-detect

# Error tests
for test_file in tests/error_*.c; do
    name=$(basename "$test_file" .c)
    run_fail_test "$name" "$test_file"
done

echo "========================================"
echo "Summary:"
echo "  Total:  $TOTAL"
echo "  Passed: $PASSED"
echo "  Failed: $FAILED"
echo "========================================"

if [ $FAILED -eq 0 ]; then
    echo "All tests passed!"
    exit 0
else
    echo "Some tests failed."
    exit 1
fi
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

# Single file tests
run_test "basic_arithmetic" tests/basic_arithmetic.c
run_test "loop" tests/loop.c
run_test "if_else" tests/if_else.c
run_test "function_call" tests/function_call.c

# Multi file test
run_test "multi_file" tests/multi_file_main.c tests/lib_math.c
echo "========================================"

# Include test
run_test "include_test" tests/include_test.c

# Error tests
run_fail_test "error_syntax" tests/error_syntax.c
run_fail_test "error_undefined_var" tests/error_undefined_var.c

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
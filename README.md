# Kir - A Simple Intermediate Representation

Kir is a lightweight, system-independent intermediate representation (IR) designed for educational purposes and simple compiler backends. It features SSA (Single Static Assignment) form, a straightforward type system, and an easy-to-parse syntax.

![CI](https://github.com/king-sj/kir/actions/workflows/ci.yml/badge.svg)

## Features

- **System Independent**: Designed to be portable.
- **SSA Form**: Uses Single Static Assignment for easier optimization.
- **Simple Syntax**: Easy to generate and parse.
- **Type System**: Supports integers, floats, pointers, arrays, structs, and functions.
- **Modular**: Supports imports.

## Project Structure

- `src/`: The core Kir compiler implementation (lexer, parser, codegen).
- `runtime/`: A minimal runtime library for Kir programs.
- `example/simple_c/`: A simple C-like compiler that targets Kir IR.
- `docs/`: Documentation.

## Getting Started

### Prerequisites

- Rust (latest stable)
- Clang (for linking)

### Building

Build the Kir compiler:

```bash
cargo build --release
```

Build the runtime:

```bash
cargo build --release --manifest-path runtime/Cargo.toml
```

### Running Examples

The project includes a simple C compiler (`simple_c`) that compiles a subset of C to Kir IR, and then uses `kir` to compile it to machine code.

1.  Build `simple_c`:

    ```bash
    cargo build --manifest-path example/simple_c/Cargo.toml
    ```

2.  Run the tests:

    ```bash
    cd example/simple_c
    ./run_tests.sh
    ```

3.  Compile a C file manually:

    ```bash
    # Assuming you are in the root directory
    ./example/simple_c/target/debug/simple_c example/simple_c/tests/quicksort.c -o quicksort
    ./quicksort
    ```

## Syntax Example

```kir
func max(i32 %a, i32 %b) -> i32 {
entry:
    %cond = gt i32 %a, %b
    br_cond %cond, then, else

then:
    br merge

else:
    br merge

merge:
    %result = phi i32 [%a, then], [%b, else]
    ret i32 %result
}
```

## Documentation

See [docs/grammar.md](docs/grammar.md) for the formal grammar definition.

## License

MIT

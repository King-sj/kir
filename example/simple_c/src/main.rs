mod lexer;
mod parser;
mod codegen;
mod preprocessor;

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: simple_c <file1.c> [file2.c ...] [-o output]");
        return;
    }

    let mut input_files = Vec::new();
    let mut output_file = "a.out".to_string();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "-o" {
            if i + 1 < args.len() {
                output_file = args[i+1].clone();
                i += 2;
            } else {
                eprintln!("Missing output file after -o");
                return;
            }
        } else {
            input_files.push(args[i].clone());
            i += 1;
        }
    }

    if input_files.is_empty() {
        eprintln!("No input files");
        return;
    }

    let mut all_functions = Vec::new();

    for filename in &input_files {
        let input = preprocessor::preprocess(filename);
        let lexer = lexer::Lexer::new(&input);
        let mut parser = parser::Parser::new(lexer);
        let functions = parser.parse_program();
        all_functions.extend(functions);
    }

    let mut codegen = codegen::CodeGen::new();
    let ir = codegen.generate(&all_functions);

    // Ensure output directory exists
    let output_dir = "target/simple_c_output";
    fs::create_dir_all(output_dir).expect("Failed to create output directory");

    // Write IR to a file in the output directory
    let output_path = Path::new(&output_file);
    let file_stem = output_path.file_stem().unwrap_or(std::ffi::OsStr::new("a")).to_str().unwrap();
    let ir_filename = format!("{}/{}.kir", output_dir, file_stem);

    fs::write(&ir_filename, ir).expect("Unable to write IR file");

    // Find kir executable
    let kir_path = if Path::new("./target/debug/kir").exists() {
        "./target/debug/kir"
    } else if Path::new("../../target/debug/kir").exists() {
        "../../target/debug/kir"
    } else {
        "kir" // Assume in PATH
    };

    // Find runtime.rs
    let runtime_path = if Path::new("example/simple_c/runtime.rs").exists() {
        "example/simple_c/runtime.rs"
    } else if Path::new("runtime.rs").exists() {
        "runtime.rs"
    } else {
        eprintln!("Warning: runtime.rs not found, assuming 'runtime.rs'");
        "runtime.rs"
    };

    println!("Compiling to IR: {}", ir_filename);
    println!("Invoking Kir: {} {} --runtime {}", kir_path, ir_filename, runtime_path);

    let status = Command::new(kir_path)
        .arg(&ir_filename)
        .arg("--runtime")
        .arg(runtime_path)
        .status()
        .expect("Failed to execute kir");

    if !status.success() {
        eprintln!("Kir compilation failed");
        std::process::exit(1);
    }

    let ir_path = Path::new(&ir_filename);
    let stem = ir_path.file_stem().unwrap().to_str().unwrap();
    let generated_executable = format!("target/kir_output/{}", stem);

    if Path::new(&generated_executable).exists() {
        // If output_file is a path (e.g. ./a.out), rename handles it.
        fs::rename(&generated_executable, &output_file).expect("Failed to move executable");
        println!("Build successful: {}", output_file);
    } else {
        eprintln!("Error: Could not find generated executable at {}", generated_executable);
    }
}

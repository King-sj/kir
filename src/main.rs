mod token;
mod lexer;
mod ast;
mod parser;
mod codegen;

use std::fs::File;
use std::io::Read;
use std::process::Command;
use std::env;
use std::collections::HashSet;
use std::path::Path;
use crate::ast::TopLevel;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: kir <file.kir>");
        return;
    }

    let entry_file = args[1].clone();
    let output_dir = "target/kir_output";
    std::fs::create_dir_all(output_dir).expect("Failed to create output directory");

    let mut visited = HashSet::new();
    let mut queue = Vec::new();
    let mut asm_files = Vec::new();

    queue.push(entry_file.clone());

    while let Some(filename) = queue.pop() {
        if visited.contains(&filename) {
            continue;
        }
        visited.insert(filename.clone());

        println!("Compiling {}", filename);

        let mut file = File::open(&filename).expect(&format!("Unable to open file {}", filename));
        let mut input = String::new();
        file.read_to_string(&mut input).expect("Unable to read file");

        let lexer = lexer::Lexer::new(&input);
        let mut parser = parser::Parser::new(lexer);

        match parser.parse_program() {
            Ok(program) => {
                // Find imports
                for decl in &program.decls {
                    if let TopLevel::Import(path, _) = decl {
                        queue.push(path.clone());
                    }
                }

                let mut codegen = codegen::macos_aarch64::CodeGen::new();
                let asm = codegen.generate(&program);

                let path = Path::new(&filename);
                let stem = path.file_stem().unwrap().to_str().unwrap();
                let asm_file = format!("{}/{}.s", output_dir, stem);

                std::fs::write(&asm_file, asm).expect("Unable to write asm file");
                asm_files.push(asm_file);
            }
            Err(e) => {
                eprintln!("Error parsing {}: {}", filename, e);
                return;
            }
        }
    }

    // Compile runtime
    let runtime_obj = format!("{}/runtime.o", output_dir);
    let status_runtime = Command::new("cc")
        .arg("-c")
        .arg("runtime.c")
        .arg("-o")
        .arg(&runtime_obj)
        .status()
        .expect("Failed to compile runtime");

    if !status_runtime.success() {
        eprintln!("Runtime compilation failed");
        return;
    }

    // Link all
    let entry_path = Path::new(&entry_file);
    let entry_stem = entry_path.file_stem().unwrap().to_str().unwrap();
    let output_exe = format!("{}/{}", output_dir, entry_stem);

    let mut cmd = Command::new("cc");
    cmd.arg("-o").arg(&output_exe);
    for asm_file in &asm_files {
        cmd.arg(asm_file);
    }
    cmd.arg(&runtime_obj);

    let status = cmd.status().expect("Failed to run cc");

    if status.success() {
        println!("Compiled successfully: {}", output_exe);
    } else {
        eprintln!("Compilation failed");
        std::process::exit(1);
    }
}

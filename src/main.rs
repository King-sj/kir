mod token;
mod lexer;
mod ast;
mod parser;
mod codegen;
mod sema;
mod plugin;
mod automata;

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
        eprintln!("Usage: kir <file.kir> [--runtime <path>]");
        return;
    }

    let mut entry_file = String::new();
    let mut runtime_path = "libkir_rt.a".to_string();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--runtime" => {
                if i + 1 < args.len() {
                    runtime_path = args[i+1].clone();
                    i += 2;
                } else {
                    eprintln!("Missing argument for --runtime");
                    return;
                }
            }
            s => {
                if entry_file.is_empty() {
                    entry_file = s.to_string();
                    i += 1;
                } else {
                    // Ignore extra args for now
                    i += 1;
                }
            }
        }
    }

    if entry_file.is_empty() {
        eprintln!("Usage: kir <file.kir> [--runtime <path>]");
        return;
    }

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
            Ok(mut program) => {
                // Find imports
                for decl in &program.decls {
                    if let TopLevel::Import(path, _) = decl {
                        queue.push(path.clone());
                    }
                }

                // Semantic Analysis
                let mut sema = sema::SemanticAnalyzer::new();
                if let Err(e) = sema.analyze(&program) {
                    eprintln!("Semantic Error in {}: {}", filename, e);
                    std::process::exit(1);
                }

                // Plugins
                let mut pm = plugin::PluginManager::new();
                pm.add_plugin(Box::new(plugin::DeadCodeElimination));
                pm.add_plugin(Box::new(plugin::SafetyChecker));
                if let Err(e) = pm.run_all(&mut program) {
                    eprintln!("Plugin Error in {}: {}", filename, e);
                    std::process::exit(1);
                }

                let path = Path::new(&filename);
                let stem = path.file_stem().unwrap().to_str().unwrap();

                let mut codegen = codegen::macos_aarch64::CodeGen::new(stem.to_string());
                let asm = codegen.generate(&program);

                let asm_file = format!("{}/{}.s", output_dir, stem);

                std::fs::write(&asm_file, asm).expect("Unable to write asm file");
                asm_files.push(asm_file);
            }
            Err(e) => {
                eprintln!("Error parsing {}: {}", filename, e);
                std::process::exit(1);
            }
        }
    }

    // Handle Runtime
    let runtime_obj = format!("{}/runtime.o", output_dir);
    let runtime_path_obj = Path::new(&runtime_path);
    let ext = runtime_path_obj.extension().and_then(|s| s.to_str()).unwrap_or("");

    let runtime_arg_for_link = if ["c", "cpp", "cc", "cxx", "rs"].contains(&ext) {
        let status = match ext {
            "c" => Command::new("cc")
                .arg("-c")
                .arg(&runtime_path)
                .arg("-o")
                .arg(&runtime_obj)
                .status(),
            "cpp" | "cc" | "cxx" => Command::new("c++")
                .arg("-c")
                .arg(&runtime_path)
                .arg("-o")
                .arg(&runtime_obj)
                .status(),
            "rs" => Command::new("rustc")
                .arg("--emit")
                .arg("obj")
                .arg("-o")
                .arg(&runtime_obj)
                .arg(&runtime_path)
                .status(),
            _ => unreachable!(),
        }.expect("Failed to run runtime compiler");

        if !status.success() {
            eprintln!("Runtime compilation failed");
            return;
        }
        runtime_obj
    } else {
        runtime_path
    };

    // Link all
    let entry_path = Path::new(&entry_file);
    let entry_stem = entry_path.file_stem().unwrap().to_str().unwrap();
    let output_exe = format!("{}/{}", output_dir, entry_stem);

    let mut cmd = Command::new("cc");
    cmd.arg("-o").arg(&output_exe);
    for asm_file in &asm_files {
        cmd.arg(asm_file);
    }
    cmd.arg(&runtime_arg_for_link);

    let status = cmd.status().expect("Failed to run cc");
    if !status.success() {
        eprintln!("Linking failed");
        std::process::exit(1);
    } else {
        println!("Compiled successfully: {}", output_exe);
    }
}

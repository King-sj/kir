use std::process::Command;
use std::fs;
use std::path::Path;

#[test]
fn test_compile_and_run() {
    // Build the compiler first
    let status = Command::new("cargo")
        .args(&["build"])
        .status()
        .expect("Failed to build compiler");
    assert!(status.success());

    let compiler_path = "./target/debug/kir";
    let tests_dir = "tests";

    // Walk directory
    visit_dirs(Path::new(tests_dir), compiler_path).unwrap();
}

fn visit_dirs(dir: &Path, compiler: &str) -> std::io::Result<()> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                visit_dirs(&path, compiler)?;
            } else {
                if path.extension().and_then(|s| s.to_str()) == Some("kir") {
                    // Check for .ans file
                    let ans_path = path.with_extension("ans");
                    if ans_path.exists() {
                        run_test(&path, &ans_path, compiler);
                    }
                }
            }
        }
    }
    Ok(())
}

fn run_test(kir_path: &Path, ans_path: &Path, compiler: &str) {
    println!("---------------------------------------------------");
    println!("Running test: {:?}", kir_path);

    // Compile
    let compile_output = Command::new(compiler)
        .arg(kir_path)
        .output()
        .expect("Failed to run compiler");

    println!("Compiler stdout: {}", String::from_utf8_lossy(&compile_output.stdout));
    println!("Compiler stderr: {}", String::from_utf8_lossy(&compile_output.stderr));

    if !compile_output.status.success() {
        eprintln!("Compilation failed for {:?}", kir_path);
        panic!("Compilation failed");
    }

    // Run executable
    // The compiler now outputs to target/kir_output/
    let stem = kir_path.file_stem().unwrap().to_str().unwrap();
    let exe_path = format!("target/kir_output/{}", stem);

    let run_output = Command::new(&exe_path)
        .output()
        .expect("Failed to run generated executable");

    if !run_output.status.success() {
        eprintln!("Execution failed for {:?}", kir_path);
        eprintln!("Stderr: {}", String::from_utf8_lossy(&run_output.stderr));
        // Don't panic here, let the assertion fail if output doesn't match,
        // or panic if it crashed unexpectedly.
    }

    let stdout = String::from_utf8(run_output.stdout).unwrap();
    let expected = fs::read_to_string(ans_path).unwrap();

    println!("Expected: {:?}", expected.trim());
    println!("Actual:   {:?}", stdout.trim());

    assert_eq!(stdout.trim(), expected.trim(), "Output mismatch for {:?}", kir_path);
    println!("Test passed: {:?}", kir_path);
}

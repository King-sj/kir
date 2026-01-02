use std::process::Command;
use std::fs;
use std::path::Path;

#[test]
fn test_compile_and_run() {
    // Build the runtime first
    let status = Command::new("cargo")
        .args(&["build", "--release", "--manifest-path", "runtime/Cargo.toml"])
        .status()
        .expect("Failed to build runtime");
    assert!(status.success());

    // Build the compiler first
    let status = Command::new("cargo")
        .args(&["build"])
        .status()
        .expect("Failed to build compiler");
    assert!(status.success());

    let compiler_path = "./target/debug/kir";
    let tests_dir = "tests";

    let mut stats = TestStats { total: 0, passed: 0, failed: 0 };

    // Walk directory
    visit_dirs(Path::new(tests_dir), compiler_path, &mut stats).unwrap();

    println!("\n===================================================");
    println!("Test Summary");
    println!("===================================================");
    println!("Total:  {}", stats.total);
    println!("Passed: {}", stats.passed);
    println!("Failed: {}", stats.failed);
    println!("===================================================");

    if stats.failed > 0 {
        panic!("{} tests failed", stats.failed);
    }
}

struct TestStats {
    total: usize,
    passed: usize,
    failed: usize,
}

fn visit_dirs(dir: &Path, compiler: &str, stats: &mut TestStats) -> std::io::Result<()> {
    if dir.is_dir() {
        // Sort entries to ensure deterministic order
        let mut entries: Vec<_> = fs::read_dir(dir)?.map(|r| r.unwrap()).collect();
        entries.sort_by_key(|dir| dir.path());

        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                visit_dirs(&path, compiler, stats)?;
            } else {
                if path.extension().and_then(|s| s.to_str()) == Some("kir") {
                    // Check for .ans file (Success test)
                    let ans_path = path.with_extension("ans");
                    if ans_path.exists() {
                        stats.total += 1;
                        if run_test(&path, &ans_path, compiler) {
                            stats.passed += 1;
                        } else {
                            stats.failed += 1;
                        }
                    }

                    // Check for .err file (Failure test)
                    let err_path = path.with_extension("err");
                    if err_path.exists() {
                        stats.total += 1;
                        if run_error_test(&path, &err_path, compiler) {
                            stats.passed += 1;
                        } else {
                            stats.failed += 1;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn run_error_test(kir_path: &Path, err_path: &Path, compiler: &str) -> bool {
    println!("---------------------------------------------------");
    println!("Running error test: {:?}", kir_path);

    // Compile
    let compile_output = Command::new(compiler)
        .arg(kir_path)
        .arg("--runtime")
        .arg("runtime/target/release/libkir_rt.a")
        .output()
        .expect("Failed to run compiler");

    let stderr = String::from_utf8_lossy(&compile_output.stderr);
    println!("Compiler stderr: {}", stderr);

    if compile_output.status.success() {
        eprintln!("Compilation succeeded but expected failure for {:?}", kir_path);
        return false;
    }

    let expected_err = fs::read_to_string(err_path).expect("Failed to read .err file");
    let expected_err = expected_err.trim();

    if stderr.contains(expected_err) {
        println!("Test passed: {:?}", kir_path);
        true
    } else {
        eprintln!("Expected error to contain: {:?}", expected_err);
        eprintln!("Actual stderr: {:?}", stderr);
        false
    }
}

fn run_test(kir_path: &Path, ans_path: &Path, compiler: &str) -> bool {
    println!("---------------------------------------------------");
    println!("Running test: {:?}", kir_path);

    // Compile
    let compile_output = Command::new(compiler)
        .arg(kir_path)
        .arg("--runtime")
        .arg("runtime/target/release/libkir_rt.a")
        .output()
        .expect("Failed to run compiler");

    println!("Compiler stdout: {}", String::from_utf8_lossy(&compile_output.stdout));
    println!("Compiler stderr: {}", String::from_utf8_lossy(&compile_output.stderr));

    if !compile_output.status.success() {
        eprintln!("Compilation failed for {:?}", kir_path);
        return false;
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
        // Continue to check output even if it failed (e.g. runtime error might print something)
    }

    let stdout = String::from_utf8(run_output.stdout).unwrap();
    let expected = fs::read_to_string(ans_path).unwrap();

    println!("Expected: {:?}", expected.trim());
    println!("Actual:   {:?}", stdout.trim());

    if stdout.trim() == expected.trim() {
        println!("Test passed: {:?}", kir_path);
        true
    } else {
        println!("Output mismatch for {:?}", kir_path);
        false
    }
}

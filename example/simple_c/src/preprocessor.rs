use std::fs;
use std::path::Path;

pub fn preprocess(filename: &str) -> String {
    let path = Path::new(filename);
    let dir = path.parent().unwrap_or(Path::new("."));

    let input = match fs::read_to_string(filename) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file {}: {}", filename, e);
            return String::new();
        }
    };

    let mut output = String::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("#include") {
            // Handle #include "filename"
            if let Some(start) = trimmed.find('"') {
                if let Some(end) = trimmed[start+1..].find('"') {
                    let include_name = &trimmed[start+1..start+1+end];
                    let include_path = dir.join(include_name);

                    if let Some(include_path_str) = include_path.to_str() {
                        output.push_str(&preprocess(include_path_str));
                        output.push('\n');
                    } else {
                        eprintln!("Invalid path for include: {}", include_name);
                    }
                    continue;
                }
            }
            // Handle #include <filename> - currently ignored/commented out as we don't have system headers
            eprintln!("Warning: Skipping unsupported include: {}", trimmed);
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }
    output
}

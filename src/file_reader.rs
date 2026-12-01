use std::fs::File;
use std::io::prelude::*;

fn read_file(path: String) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

pub fn file_to_string(path: String) -> String {
    let contents = read_file(path);
    match contents {
        Ok(c) => c,
        Err(e) => e.to_string(),
    }
}


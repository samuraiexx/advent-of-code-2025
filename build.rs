// build.rs
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=input/*");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap(); // "debug" or "release"

    // Calculate the final target directory path
    let target_dir = Path::new(&manifest_dir).join("target").join(profile);

    // Get all inputs files under input
    Path::new(&manifest_dir)
        .join("input")
        .read_dir()
        .unwrap()
        .for_each(|entry| {
            let entry = entry.unwrap();
            let file_name = entry.file_name();
            let src_path = entry.path();
            let dest_path = target_dir.join("input").join(file_name);
            fs::create_dir_all(dest_path.parent().unwrap()).unwrap();
            fs::copy(src_path, dest_path).expect("Failed to copy input file");
        });
}
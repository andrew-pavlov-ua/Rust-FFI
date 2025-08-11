use cc::{Build};

fn main() {
    // Tell Cargo that if the given file changes, to rerun this build script.
    println!("cargo::rerun-if-changed=src/add.c");
    // Use the `cc` crate to build a C file and statically link it.
    Build::new()
        .file("src/add.c")
        .compile("add");
}
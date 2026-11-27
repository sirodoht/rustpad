fn main() {
    // Track the directory as well as the individual files embedded by include_dir.
    println!("cargo:rerun-if-changed=../dist");
}

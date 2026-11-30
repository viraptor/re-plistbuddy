pub fn binary_with_name(name: &str) -> std::path::PathBuf {
    std::env::var_os(format!("CARGO_BIN_EXE_{}", name)).unwrap().into()
}

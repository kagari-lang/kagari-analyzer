fn main() {
    if let Err(error) = kagari_analyzer::run_server() {
        eprintln!("kagari-analyzer failed: {error}");
        std::process::exit(1);
    }
}

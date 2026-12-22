fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = romacode_server::serve_from_cli_args(args) {
        eprintln!("romacode-server: {e}");
        std::process::exit(1);
    }
}

//! `ServerLauncher.main`
fn main() {
    mindustry_server::server::server_launcher::main(std::env::args().skip(1).collect());
}

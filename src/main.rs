fn main() {
    println!("Flappy Wave is a web game (Rust -> WebAssembly).");
    println!();
    println!("  1. rustup target add wasm32-unknown-unknown");
    println!("  2. wasm-pack build --target web --release");
    println!("  3. python3 -m http.server 8080");
    println!("  4. open http://localhost:8080");
}
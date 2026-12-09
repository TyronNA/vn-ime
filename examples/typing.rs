//! Prints what the screen shows after every key of a sentence, as JSON lines:
//! `{"key":"w","text":"Tôi đang gõ tiếng Vi"}`. docs/cards/build.js turns them into the README GIF.
//! Usage: cargo run --example typing -- "Tooi ddang gox tieengs Vieetj"
use vn_ime_engine::Engine;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() {
    let input = std::env::args().nth(1).unwrap_or_else(|| "Tooi ddang gox tieengs Vieetj".into());
    let (mut e, mut done) = (Engine::default(), String::new());
    for c in input.chars() {
        // Như phía macOS: chữ cái vào engine, ký tự khác chốt từ rồi đi thẳng vào văn bản.
        let word = if c.is_ascii_alphabetic() { e.push(c) } else { done += &e.take(); done.push(c); String::new() };
        println!("{{\"key\":\"{}\",\"text\":\"{}\"}}", esc(&c.to_string()), esc(&(done.clone() + &word)));
    }
    println!("{{\"key\":\"\",\"text\":\"{}\"}}", esc(&(done + &e.take())));
}

#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg_attr(not(windows), allow(dead_code))]
mod typist;

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod speller;

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    app::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("VnIme for Windows: build with --target x86_64-pc-windows-msvc");
}

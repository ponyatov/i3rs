use std::process::Command;

fn main() {
    let hostname = String::from_utf8_lossy(&Command::new("hostname").output().unwrap().stdout)
        .trim()
        .to_lowercase();
    println!("cargo:rustc-cfg=feature=\"{}\"", hostname);
}

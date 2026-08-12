// https://i3wm.org/docs/i3bar-protocol.html

use chrono::Local;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;

fn main() {
    println!(r#"{{"version":1}}["#);
    let mut count = 0;
    const BG: &str = "#111111";
    loop {
        println!(r#"["#);

        // counter
        count += 1;
        println!(r#"{{"full_text":"Update {count}","background":"{BG}"}},"#);

        // clock
        let now = Local::now();
        let full = now.format("%d %a %H:%M").to_string();
        let short = now.format("%H:%M").to_string();
        println!(
            r#"{{"full_text":"{full}","short_text":"{short}","background":"{}"}}"#,
            "#112233"
        );

        // finish
        println!(r#"],"#);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
}

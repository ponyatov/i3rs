// https://i3wm.org/docs/i3bar-protocol.html

use chrono::Local;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::System;

const BG: &str = "#111111";
const FG: &str = "#777777";
const OK: &str = "#008800";
const WARN: &str = "#888800";
const ERR: &str = "#880000";

fn main() {
    println!(r#"{{"version":1}}["#);
    let mut sys = System::new_all();

    loop {
        println!(r#"["#);

        // memory
        sys.refresh_memory();
        let total = sys.total_memory() as f64 / 1024. / 1024. / 1024.;
        let used = sys.used_memory() as f64 / 1024. / 1024. / 1024.;
        let free = sys.free_memory() as f64 / 1024. / 1024. / 1024.;
        let memrate = free / total * 100.;

        println!(
            r#"{{"full_text":" M:{used:.1}/{free:.1} ","short_text":"M:{used:.1}","color":"{}","background":"{}"}},"#,
            if memrate > 20. {
                OK
            } else if memrate > 15. {
                WARN
            } else {
                ERR
            },
            BG
        );

        // clock
        let now = Local::now();
        let day = now.format("%d %a").to_string();
        let time = now.format("%H:%M").to_string();
        println!(
            r#"{{"full_text":" {day} ","short_text":"","color":"{}","background":"{}","separator":false,"separator_block_width":0}},"#,
            "#008888", BG
        );
        println!(
            r#"{{"full_text":" {time} ","short_text":"{time}","color":"{}","background":"{}"}}"#,
            "#00AA88", BG
        );

        // finish
        println!(r#"],"#);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
}

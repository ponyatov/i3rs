use crate::config;
use crate::config::{GB, NOSEP};

use chrono::Local;
use sysinfo::System;

pub fn clock(_sys: &sysinfo::System) {
    let now = Local::now();
    let day = now.format("%d %a").to_string();
    let time = now.format("%H:%M").to_string();
    println!(
        r#"{{"full_text":" {day} ","short_text":"","color":"{}",{NOSEP}}},"#,
        config::clock::DATE
    );
    println!(
        r#"{{"full_text":" {time} ","short_text":"{time}","color":"{}"}},"#,
        config::clock::TIME
    );
}

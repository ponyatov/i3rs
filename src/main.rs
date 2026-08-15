// https://i3wm.org/docs/i3bar-protocol.html

#![allow(dead_code)]
#![allow(unused_imports)]

use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::System;

mod config;

mod bat;
mod clock;
mod cpu;
mod disk;
mod keyboard;
mod mem;
mod net;
mod sensor;
mod thermal;

fn main() {
    println!(r#"{{"version":1}}["#);
    let mut sys = System::new_all();
    let mut disks = sysinfo::Disks::new_with_refreshed_list();
    let mut nets = sysinfo::Networks::new_with_refreshed_list();
    let batman = battery::Manager::new().unwrap();

    // sensors::sensors_init();

    loop {
        println!(r#"["#);

        sys.refresh_all();

        sensor::sensor();
        thermal::thermal();
        net::net(&mut nets);
        disk::disk(&mut disks);
        cpu::cpu(&sys);
        mem::memory(&sys);
        mem::swap(&sys);
        clock::clock(&sys);
        bat::battery(&batman);
        keyboard::keyboard();

        println!(r#"],"#);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
}

// https://i3wm.org/docs/i3bar-protocol.html

#![allow(dead_code)]
#![allow(unused_imports)]

use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::System;

mod config;

mod clock;
mod cpu;
mod disk;
mod mem;
mod net;
mod thermal;

fn main() {
    println!(r#"{{"version":1}}["#);
    let mut sys = System::new_all();
    let mut disks = sysinfo::Disks::new_with_refreshed_list();
    let mut nets = sysinfo::Networks::new_with_refreshed_list();

    loop {
        println!(r#"["#);

        sys.refresh_all();

        thermal::thermal();
        net::net(&mut nets);
        disk::disk(&mut disks);
        cpu::cpu(&sys);
        mem::memory(&sys);
        mem::swap(&sys);
        clock::clock(&sys);

        println!(r#"],"#);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
}

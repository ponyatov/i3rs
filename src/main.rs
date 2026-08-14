// https://i3wm.org/docs/i3bar-protocol.html

#![allow(dead_code)]
#![allow(unused_imports)]

use chrono::Local;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::System;

const GB: f64 = 1024. * 1024. * 1024.;
const NOSEP: &str = r#""separator":false,"separator_block_width":0"#;

mod config;

use pree::{Interface, interface};

fn net(_nets: &mut sysinfo::Networks) {
    let ifaces = pree::list_interfaces().unwrap();
    // dbg!(&ifaces);
    // std::process::exit(0);
    for iface in ifaces {
        dbg!(&iface);
        let name = iface.name;
        // match iface.typ {
        //     pree::InterfaceType::Ethernet => {
        println!(
            r#"{{"full_text":"{name}","color":"{}"}},"#,
            config::color::OK
        );
        //     }
        //     pree::InterfaceType::Wireless => {
        //         println!(
        //             r#"{{"full_text":"W:{name}","color":"{}"}},"#,
        //             config::color::FG
        //         );
        //     }
        // }
    }
}

fn disk(disks: &mut sysinfo::Disks) {
    disks.refresh(true);
    for disk in disks.iter() {
        let mount = disk.mount_point().to_str().unwrap(); //display();
        let total = disk.total_space() as f64 / GB;
        let avail = disk.available_space() as f64 / GB;
        let rate = 100. - avail / total * 100.;
        println!(
            r#"{{"full_text":"{mount}:{avail:.1}:{rate:.0}%","short_text":"{mount}:{avail:.1}","color":"{}"}},"#,
            if rate > config::disk::ERR {
                config::color::ERR
            } else if rate > config::disk::WARN {
                config::color::WARN
            } else {
                config::color::FG
            }
        )
    }
}

fn cpu(sys: &sysinfo::System) {
    for cpu in sys.cpus() {
        let usage = cpu.cpu_usage();
        println!(
            r#"{{"full_text":"{usage:.0}%","color":"{}"}},"#,
            if usage > config::cpu::ERR {
                config::color::ERR
            } else if usage > config::cpu::WARN {
                config::color::WARN
            } else {
                config::color::FG
            }
        );
    }
}

fn memory(sys: &sysinfo::System) {
    let total = sys.total_memory() as f64 / GB;
    let used = sys.used_memory() as f64 / GB;
    let free = sys.free_memory() as f64 / GB;
    let rate = free / total * 100.;

    println!(
        r#"{{"full_text":" M:{used:.1}/{free:.1} ","short_text":"M:{used:.1}","color":"{}",{NOSEP}}},"#,
        if rate < 15. {
            config::color::ERR
        } else if rate < 20. {
            config::color::WARN
        } else {
            config::color::OK
        }
    );
}

fn swap(sys: &sysinfo::System) {
    let swap = sys.used_swap() as f64 / GB;
    let swall = sys.total_swap() as f64 / GB;
    let rate = swap / swall * 100.;

    // stress-ng --vm 1 --vm-bytes 10G --timeout 1s
    // sudo swapoff -a ; sudo swapon -a
    println!(
        r#"{{"full_text":" S:{swap:.1}/{swall:.1} ","short_text":"S:{swap:.1}","color":"{}"}},"#,
        if rate > config::swap::ERR {
            config::color::ERR
        } else if rate > config::swap::WARN {
            config::color::WARN
        } else {
            config::color::FG
        }
    );
}

fn clock(_sys: &sysinfo::System) {
    let now = Local::now();
    let day = now.format("%d %a").to_string();
    let time = now.format("%H:%M").to_string();
    println!(
        r#"{{"full_text":" {day} ","short_text":"","color":"{}",{NOSEP}}},"#,
        "#008888"
    );
    println!(
        r#"{{"full_text":" {time} ","short_text":"{time}","color":"{}"}}"#,
        "#00AA88"
    );
}

fn main() {
    println!(r#"{{"version":1}}["#);
    let mut sys = System::new_all();
    let mut disks = sysinfo::Disks::new_with_refreshed_list();
    let mut nets = sysinfo::Networks::new_with_refreshed_list();

    loop {
        println!(r#"["#);

        sys.refresh_all();

        net(&mut nets);
        disk(&mut disks);
        cpu(&sys);
        memory(&sys);
        swap(&sys);
        clock(&sys);

        println!(r#"],"#);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
}

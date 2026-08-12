// https://i3wm.org/docs/i3bar-protocol.html

#![allow(dead_code)]

use chrono::Local;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::System;

const GB: f64 = 1024. * 1024. * 1024.;

const FG: &str = "#777777";
const OK: &str = "#008800";
const WARN: &str = "#888800";
const ERR: &str = "#880000";

fn net(nets: &mut sysinfo::Networks) {
    nets.refresh(true);
    for (iface, _data) in nets.iter() {
        println!(r#"{{"full_text":"{iface}","color":"{FG}"}},"#);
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
            if rate > 50. {
                ERR
            } else if rate > 20. {
                WARN
            } else {
                FG
            }
        )
    }
}

fn cpu(sys: &sysinfo::System) {
    for cpu in sys.cpus() {
        let usage = cpu.cpu_usage();
        println!(
            r#"{{"full_text":"{usage:.0}%","color":"{}"}},"#,
            if usage > 70. {
                ERR
            } else if usage > 50. {
                WARN
            } else {
                FG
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
        r#"{{"full_text":" M:{used:.1}/{free:.1} ","short_text":"M:{used:.1}","color":"{}"}},"#,
        if rate < 15. {
            ERR
        } else if rate < 20. {
            WARN
        } else {
            OK
        }
    );
}

fn swap(sys: &sysinfo::System) {
    let swap = sys.used_swap() as f64 / GB;
    let swall = sys.total_swap() as f64 / GB;
    let rate = swap / swall * 100.;

    println!(
        r#"{{"full_text":" S:{swap:.1}/{swall:.1} ","short_text":"S:{swap:.1}","color":"{}"}},"#,
        if rate > 50. {
            ERR
        } else if rate > 20. {
            WARN
        } else {
            FG
        }
    );
}

fn clock(_sys: &sysinfo::System) {
    let now = Local::now();
    let day = now.format("%d %a").to_string();
    let time = now.format("%H:%M").to_string();
    println!(
        r#"{{"full_text":" {day} ","short_text":"","color":"{}","separator":false,"separator_block_width":0}},"#,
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

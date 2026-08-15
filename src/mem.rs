use crate::config;
use crate::config::{GB, NOSEP};

pub fn memory(sys: &sysinfo::System) {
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

pub fn swap(sys: &sysinfo::System) {
    let swap = sys.used_swap() as f64 / GB;
    let swall = sys.total_swap() as f64 / GB;
    let rate = swap / swall * 100.;

    // stress-ng --vm 1 --vm-bytes 8G --timeout 1s
    // sudo swapoff -a ; sudo swapon -a
    println!(
        r#"{{"full_text":" S:{swap:.1}/{swall:.1} ","short_text":"S:{swap:.1}","color":"{}"}},"#,
        if rate > config::swap::ERR {
            config::color::ERR
        } else if rate > config::swap::WARN {
            config::color::WARN
        } else if rate > 0.1 {
            config::color::WARN
        } else {
            config::color::BG
        }
    );
}

use crate::config;

pub fn cpu(sys: &sysinfo::System) {
    for cpu in sys.cpus() {
        let usage = cpu.cpu_usage();
        println!(
            r#"{{"full_text":"{usage:>2.0}%","color":"{}"}},"#,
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

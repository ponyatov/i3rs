use std::fs;

use crate::config;

pub fn thermal() {
    let mut temps = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/thermal/") {
        let mut zones: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().starts_with("thermal_zone"))
            .collect();
        zones.sort_by_key(|e| e.file_name());
        for zone in zones {
            if let Ok(c) = fs::read_to_string(zone.path().join("temp")) {
                if let Ok(v) = c.trim().parse::<f32>() {
                    temps.push(v / 1000.0);
                }
            }
        }
        for temp in temps {
            if temp > 0. && temp < 99. {
                println!(
                    r#"{{"full_text":"{:>2.0}°C","color":"{}"}},"#,
                    temp,
                    if temp > config::thermal::ERR as f32 {
                        config::color::ERR
                    } else if temp > config::thermal::WARN as f32 {
                        config::color::WARN
                    } else {
                        config::color::FG
                    }
                );
            }
        }
    }
}

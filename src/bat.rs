use crate::config;
use battery::{Manager, State};
use std::fs;

pub fn battery(batman: &Manager) {
    if let Ok(batteries) = batman.batteries() {
        for bat in batteries.flatten() {
            let charge = bat.state_of_charge().value * 100.;
            let state = bat.state();
            let ac: bool = fs::read_to_string("/sys/class/power_supply/AC/online")
                .map(|s| s.trim().parse::<i32>().unwrap_or(0) != 0)
                .unwrap_or(false);
            let bicon = if ac {
                "🔌"
            } else if charge > 50. {
                "🔋"
            } else {
                "🪫"
            };
            let icon = match state {
                State::Charging => "⚡",
                State::Discharging => "⚠️",
                State::Full => "",
                State::Empty => "🚨",
                _ => "✨",
            };
            let color = if ac {
                config::color::BG
            } else if charge < 50. {
                config::color::ERR
            } else if state == State::Discharging {
                config::color::WARN
            } else {
                config::color::FG
            };

            println!(r#"{{"full_text":"{bicon}{charge:>2.0}%{icon}","color":"{color}"}},"#);
        }
    }
}

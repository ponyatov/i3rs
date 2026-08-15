pub enum NetType {
    LOOPBACK,
    ETH,
    WIFI,
    OTHER,
}

pub mod icon {
    pub const LOOPBACK: &str = "↺";
    pub const ETH: &str = "≡";
    pub const WIFI: &str = "◇";
    pub const OTHER: &str = "?";
}

impl NetType {
    pub fn typ(name: &str) -> NetType {
        if name.starts_with("lo") {
            return NetType::LOOPBACK;
        }
        if is_wifi(name) {
            // if name.starts_with("w") {
            return NetType::WIFI;
        }
        if is_eth(name) {
            // if name.starts_with("e") {
            return NetType::ETH;
        }
        NetType::OTHER
    }

    pub fn icon(&self) -> &'static str {
        match self {
            NetType::LOOPBACK => icon::LOOPBACK,
            NetType::ETH => icon::ETH,
            NetType::WIFI => icon::WIFI,
            NetType::OTHER => icon::OTHER,
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            NetType::LOOPBACK => config::net::LOOPBACK,
            NetType::ETH => config::net::ETH,
            NetType::WIFI => config::net::WIFI,
            NetType::OTHER => config::net::OTHER,
        }
    }
}

use std::fs;

use crate::config;

#[cfg(target_os = "linux")]
pub fn is_up(name: &str) -> bool {
    let operstate = format!("/sys/class/net/{}/operstate", name);
    fs::read_to_string(operstate)
        .map(|content| content.trim() == "up")
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
pub fn is_wifi(name: &str) -> bool {
    let wireless = format!("/sys/class/net/{}/wireless", name);
    std::fs::metadata(wireless).is_ok()
}

#[cfg(target_os = "linux")]
pub fn is_eth(name: &str) -> bool {
    let tupe = format!("/sys/class/net/{}/type", name);
    if let Ok(content) = fs::read_to_string(tupe)
        && let Ok(if_type) = content.trim().parse::<u32>()
    {
        return if_type == 1 || if_type == 2; // ARPHRD_ETHER or ARPHRD_EETHER
    }
    false
}

pub fn net(nets: &mut sysinfo::Networks) {
    nets.refresh(true);
    for name in nets.keys() {
        if !is_up(name) {
            continue;
        }
        let tupe = NetType::typ(name);
        let icon = NetType::icon(&tupe);
        let color = NetType::color(&tupe);
        if is_up(name) {
            match tupe {
                NetType::LOOPBACK => continue,
                NetType::WIFI => {
                    if let Some(essid) = ssid::get_ssid_for_interface(name) {
                        println!(r#"{{"full_text":" {icon} {essid} ","color":"{color}"}},"#)
                    } else {
                        println!(r#"{{"full_text":" {icon} {name} ","color":"{color}"}},"#)
                    }
                }
                _ => println!(r#"{{"full_text":" {icon} {name} ","color":"{color}"}},"#),
            }
        }
    }
}

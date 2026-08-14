pub enum NetType {
    LOOPBACK,
    ETH,
    WIFI,
    OTHER,
}

pub mod icon {
    pub const LOOPBACK: &'static str = "↺";
    pub const ETH: &'static str = "≡";
    pub const WIFI: &'static str = "◇";
    pub const OTHER: &'static str = "?";
}

pub mod color {
    pub const LOOPBACK: &str = "#123456";
    pub const ETH: &str = "#008800";
    pub const WIFI: &str = "#008888";
    pub const OTHER: &str = "#777777";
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
            NetType::LOOPBACK => color::LOOPBACK,
            NetType::ETH => color::ETH,
            NetType::WIFI => color::WIFI,
            NetType::OTHER => color::OTHER,
        }
    }
}

use std::fs;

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
    if let Ok(content) = fs::read_to_string(tupe) {
        if let Ok(if_type) = content.trim().parse::<u32>() {
            return if_type == 1 || if_type == 2; // ARPHRD_ETHER or ARPHRD_EETHER
        }
    }
    false
}

pub fn net(nets: &mut sysinfo::Networks) {
    nets.refresh(true);
    for (name, _) in nets.iter() {
        // if !is_up(name) {
        //     continue;
        // }
        let typ = NetType::typ(name);
        let icon = NetType::icon(&typ);
        let color = NetType::color(&typ);
        if is_up(name) {
            match typ {
                // NetType::LOOPBACK => continue,
                _ => println!(r#"{{"full_text":" {icon} {name} ","color":"{color}"}},"#),
            }
        }
    }
}

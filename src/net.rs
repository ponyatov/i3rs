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
    /// uncolored foreground
    pub const LOOPBACK: &str = "#123456";
    /// ok status coloring
    pub const ETH: &str = "#008800";
    /// warning coloring
    pub const WIFI: &str = "#008888";
    /// error coloring
    pub const OTHER: &str = "#777777";
}

use pnet::datalink;
use pnet::datalink::NetworkInterface;

impl NetType {
    pub fn typ(iface: &NetworkInterface) -> NetType {
        if iface.is_loopback() {
            return NetType::LOOPBACK;
        }

        // IFF_WIRELESS = 0x80 on Linux
        if (iface.flags & 0x80) != 0 {
            return NetType::WIFI;
        }

        if iface.mac.is_some() {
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

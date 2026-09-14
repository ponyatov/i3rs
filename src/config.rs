#[cfg(feature = "galin")]
/// coloring
pub mod color {
    /// background
    pub const BG: &str = "#444444";
    /// uncolored foreground
    pub const FG: &str = "#888888";
    /// ok status coloring
    pub const OK: &str = "#008800";
    /// warning coloring
    pub const WARN: &str = "#888800";
    /// error coloring
    pub const ERR: &str = "#AA0000";
}

#[cfg(feature = "mas")]
/// coloring
pub mod color {
    /// background
    pub const BG: &str = "#444444";
    /// uncolored foreground
    pub const FG: &str = "#CCCCCC";
    /// ok status coloring
    pub const OK: &str = "#00CC00";
    /// warning coloring
    pub const WARN: &str = "#CCCC00";
    /// error coloring
    pub const ERR: &str = "#FF0000";
}

#[cfg(feature = "acer")]
/// coloring
pub mod color {
    /// background
    pub const BG: &str = "#444444";
    /// uncolored foreground
    pub const FG: &str = "#CCCCCC";
    /// ok status coloring
    pub const OK: &str = "#00CC00";
    /// warning coloring
    pub const WARN: &str = "#CCCC00";
    /// error coloring
    pub const ERR: &str = "#FF0000";
}

#[cfg(feature = "galin")]
pub mod clock {
    pub const DATE: &str = "#008888";
    pub const TIME: &str = "#00AA88";
}

#[cfg(feature = "mas")]
pub mod clock {
    pub const DATE: &str = "#00CCCC";
    pub const TIME: &str = "#00FFAA";
}

#[cfg(feature = "acer")]
pub mod clock {
    pub const DATE: &str = "#00CCCC";
    pub const TIME: &str = "#00FFAA";
}

#[cfg(feature = "galin")]
pub mod net {
    pub const LOOPBACK: &str = "#123456";
    pub const ETH: &str = "#008800";
    pub const WIFI: &str = "#008888";
    pub const OTHER: &str = "#777777";
}

#[cfg(feature = "mas")]
pub mod net {
    pub const LOOPBACK: &str = "#123456";
    pub const ETH: &str = "#00CC00";
    pub const WIFI: &str = "#00CCCC";
    pub const OTHER: &str = "#CCCCCC";
}

#[cfg(feature = "acer")]
pub mod net {
    pub const LOOPBACK: &str = "#123456";
    pub const ETH: &str = "#00CC00";
    pub const WIFI: &str = "#00CCCC";
    pub const OTHER: &str = "#CCCCCC";
}

pub mod keyboard {
    pub const US: &str = "#4FC3F7";
    pub const RU: &str = "#E57373";
    pub const UNK: &str = "#AAAA00";
}

/// resource usage rates
macro_rules! rate {
    ($name:ident, $err:literal, $warn:literal, $f:ty) => {
        pub mod $name {
            // checks
            // const _ERR_RANGE: () = assert!($err >= 1 && $err <= 99);
            // const _WARN_RANGE: () = assert!($warn >= 1 && $warn <= 99);
            const _: fn($f) -> f64 = |x| x as f64;
            // values
            pub const ERR: $f = $err as $f;
            pub const WARN: $f = $warn as $f;
        }
    };
}

rate!(disk, 70, 50, f64);
rate!(cpu, 50, 22, f32);
rate!(swap, 5, 1, f64);
#[cfg(feature = "galin")]
rate!(thermal, 70, 60, f64);
#[cfg(feature = "mas")]
rate!(thermal, 70, 65, f64);
#[cfg(feature = "acer")]
rate!(thermal, 70, 65, f64);
rate!(battery, 12, 11, f64);

pub const GB: f64 = 1024. * 1024. * 1024.;
pub const NOSEP: &str = r#""separator":false,"separator_block_width":0"#;

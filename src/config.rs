/// coloring
pub mod color {
    /// uncolored foreground
    pub const FG: &str = "#777777";
    /// ok status coloring
    pub const OK: &str = "#008800";
    /// warning coloring
    pub const WARN: &str = "#888800";
    /// error coloring
    pub const ERR: &str = "#AA0000";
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

rate!(disk, 50, 20, f64);
rate!(cpu, 70, 50, f32);
rate!(swap, 5, 1, f64);

pub const GB: f64 = 1024. * 1024. * 1024.;
pub const NOSEP: &str = r#""separator":false,"separator_block_width":0"#;

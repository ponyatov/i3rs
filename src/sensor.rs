use crate::config;

pub fn sensor() {
    for chip in sensors::Sensors::new() {
        for feature in chip {
            let name = feature.get_label().unwrap();
            #[cfg(feature = "acer")]
            if name.starts_with("GPU") {
                continue;
            }
            for subfeature in feature {
                let sub = subfeature.name();
                let value = subfeature.get_value().unwrap_or(0.0);
                if value > 0.
                    && value < 99.
                    && !sub.ends_with("_max")
                    && !sub.ends_with("_crit")
                    && sub.starts_with("temp")
                {
                    println!(
                        r#"{{"full_text":"{name}:{value}","color":"{}"}},"#,
                        if value > config::thermal::ERR {
                            config::color::ERR
                        } else if value > config::thermal::WARN {
                            config::color::WARN
                        } else {
                            config::color::BG
                        }
                    );
                } else if !sub.starts_with("temp") {
                    println!(
                        r#"{{"full_text":"{name}:{value:.1}","color":"{}"}},"#,
                        config::color::BG
                    );
                }
            }
        }
    }
}

use crate::config;
use crate::config::{GB, NOSEP};

pub fn disk(disks: &mut sysinfo::Disks) {
    disks.refresh(true);
    for disk in disks.iter() {
        let mount = disk.mount_point().to_str().unwrap();
        #[cfg(feature = "acer")]
        if mount.contains("Outlin") {
            continue;
        }
        let total = disk.total_space() as f64 / GB;
        let avail = disk.available_space() as f64 / GB;
        let userate = 100. - avail / total * 100.;
        println!(
            r#"{{"full_text":"{mount}:{avail:.0} {userate:.0}%","short_text":"{mount}:{avail:.1}","color":"{}"}},"#,
            if userate > config::disk::ERR {
                config::color::ERR
            } else if userate > config::disk::WARN {
                config::color::WARN
            } else {
                config::color::BG
            }
        )
    }
}

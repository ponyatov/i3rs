use crate::config;
use x11::xlib;

const XKB_USE_CORE_KBD: u32 = 0x0100;

pub fn keyboard() {
    unsafe {
        let display = xlib::XOpenDisplay(std::ptr::null());
        let mut state: xlib::XkbStateRec = std::mem::zeroed();
        xlib::XkbGetState(display, XKB_USE_CORE_KBD, &mut state);
        xlib::XCloseDisplay(display);
        let (group, color) = match state.group {
            0 => ("🇺🇸 US ", config::keyboard::US),
            1 => ("🇷🇺 RU ", config::keyboard::RU),
            _ => (" 🏳️‍🌈 ?? ", config::keyboard::UNK),
        };
        println!(r#"{{"full_text":"{group}","color":"{color}"}}"#);
    }
}

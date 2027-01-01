// Sound volume for the default output device and media keys. Local only.
use crate::ffi::*;

// Volume of the default output device, 0..100.
pub fn read_volume() -> u32 {
    let mut v: u32 = 0;
    unsafe {
        waveOutGetVolume(0, &mut v);
    }
    let left = (v & 0xFFFF) as u64;
    let right = ((v >> 16) & 0xFFFF) as u64;
    (((left + right) / 2) * 100 / 0xFFFF) as u32
}

pub fn set_volume(pct: u32) {
    let p = pct.min(100) as u64;
    let word = (p * 0xFFFF / 100) as u32;
    let v = word | (word << 16);
    unsafe {
        waveOutSetVolume(0, v);
    }
}

// Send a media key to the system (next, previous, play/pause).
pub fn media_key(vk: u32) {
    unsafe {
        keybd_event(vk as u8, 0, 0, 0);
        keybd_event(vk as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

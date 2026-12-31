use crate::ffi::*;
use crate::util::zero;

fn ft_to_u64(f: &FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

pub fn cpu_init() -> (u64, u64, u64) {
    let mut idle: FILETIME = zero();
    let mut kernel: FILETIME = zero();
    let mut user: FILETIME = zero();
    unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
    }
    (ft_to_u64(&idle), ft_to_u64(&kernel), ft_to_u64(&user))
}

// Percent of processor time in use since the previous call.
pub fn cpu_percent(prev: &mut (u64, u64, u64)) -> u32 {
    let mut idle: FILETIME = zero();
    let mut kernel: FILETIME = zero();
    let mut user: FILETIME = zero();
    unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
    }
    let (i, k, u) = (ft_to_u64(&idle), ft_to_u64(&kernel), ft_to_u64(&user));
    let di = i.wrapping_sub(prev.0);
    let dk = k.wrapping_sub(prev.1);
    let du = u.wrapping_sub(prev.2);
    *prev = (i, k, u);
    let total = dk.wrapping_add(du);
    if total == 0 {
        return 0;
    }
    let busy = total.saturating_sub(di);
    ((busy as f64 / total as f64) * 100.0).round().min(100.0) as u32
}

// Battery percent and charging state, when the PC has a battery.
pub fn battery() -> Option<(u32, bool)> {
    let mut st: SYSTEM_POWER_STATUS = zero();
    let ok = unsafe { GetSystemPowerStatus(&mut st) };
    if ok == 0 || (st.BatteryFlag & 128) != 0 {
        return None;
    }
    if st.BatteryLifePercent == 255 {
        return None;
    }
    let charging = (st.BatteryFlag & 8) != 0 || st.ACLineStatus == 1;
    Some((st.BatteryLifePercent as u32, charging))
}

pub fn ram_percent() -> u32 {
    let mut m: MEMORYSTATUSEX = zero();
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    unsafe {
        GlobalMemoryStatusEx(&mut m);
    }
    if m.ullTotalPhys == 0 {
        return 0;
    }
    (((m.ullTotalPhys - m.ullAvailPhys) as f64 / m.ullTotalPhys as f64) * 100.0).round() as u32
}

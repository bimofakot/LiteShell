//! Data sistem untuk bar: CPU, RAM, jam lokal, nama user.

use std::mem::size_of;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::{
    GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::GetUserNameW;
use windows::core::PWSTR;

fn ft(f: FILETIME) -> u64 {
    (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)
}

/// Menghitung persen CPU dari selisih `GetSystemTimes` antar dua pemanggilan.
pub struct CpuSampler {
    prev: Option<(u64, u64, u64)>,
}

impl CpuSampler {
    pub fn new() -> Self {
        Self { prev: None }
    }

    /// Persen pemakaian CPU sejak sampel sebelumnya. `None` pada panggilan pertama.
    pub fn sample(&mut self) -> Option<f32> {
        let (mut idle, mut kernel, mut user) = (
            FILETIME::default(),
            FILETIME::default(),
            FILETIME::default(),
        );
        // SAFETY: tiga pointer menunjuk ke variabel lokal yang hidup selama panggilan.
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()? };
        let now = (ft(idle), ft(kernel), ft(user));
        let pct = self.prev.map(|(pi, pk, pu)| {
            let idle_d = now.0.saturating_sub(pi);
            // waktu kernel sudah termasuk waktu idle
            let total_d = now.1.saturating_sub(pk) + now.2.saturating_sub(pu);
            if total_d == 0 {
                0.0
            } else {
                (100.0 * (1.0 - idle_d as f64 / total_d as f64)).clamp(0.0, 100.0) as f32
            }
        });
        self.prev = Some(now);
        pct
    }
}

/// (terpakai, total) RAM fisik dalam GB.
pub fn ram_gb() -> Option<(f64, f64)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `m` valid dan dwLength sudah diisi sesuai ketentuan API.
    unsafe { GlobalMemoryStatusEx(&mut m).ok()? };
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let total = m.ullTotalPhys as f64 / GB;
    let used = (m.ullTotalPhys.saturating_sub(m.ullAvailPhys)) as f64 / GB;
    Some((used, total))
}

#[derive(Default, Clone, Copy)]
pub struct Clock {
    /// 0 = Minggu
    pub day_of_week: u16,
    pub day: u16,
    pub month: u16,
    pub hour: u16,
    pub minute: u16,
}

pub fn local_clock() -> Clock {
    // SAFETY: GetLocalTime tidak punya prasyarat.
    let t = unsafe { GetLocalTime() };
    Clock {
        day_of_week: t.wDayOfWeek,
        day: t.wDay,
        month: t.wMonth,
        hour: t.wHour,
        minute: t.wMinute,
    }
}

pub fn user_name() -> String {
    let mut buf = [0u16; 257];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` cukup besar (UNLEN + 1) dan `len` berisi ukurannya.
    let ok = unsafe { GetUserNameW(Some(PWSTR(buf.as_mut_ptr())), &mut len).is_ok() };
    if !ok {
        return String::new();
    }
    // `len` sudah termasuk karakter null di akhir.
    String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)])
}

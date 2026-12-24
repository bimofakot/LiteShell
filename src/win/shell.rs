//! Membuka URI/aplikasi lewat shell Windows.

use std::iter::once;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

/// Membuka `target` (URI seperti `ms-settings:sound` atau path file). `true` bila berhasil.
pub fn open(target: &str) -> bool {
    let wide: Vec<u16> = target.encode_utf16().chain(once(0)).collect();
    // SAFETY: `wide` berakhir null dan hidup selama panggilan.
    let h = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Dokumentasi: nilai > 32 berarti sukses.
    (h.0 as isize) > 32
}

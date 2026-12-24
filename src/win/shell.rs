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

/// Jalankan salinan program ini dengan argumen `arg`, tanpa jendela dan berprioritas rendah.
/// Dipakai untuk pekerjaan berat sesaat (pemindaian ikon) di proses terpisah supaya
/// memorinya langsung kembali ke sistem saat proses anak selesai.
pub fn spawn_self_hidden(arg: &str) -> Option<std::process::Child> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    let exe = std::env::current_exe().ok()?;
    std::process::Command::new(exe)
        .arg(arg)
        .creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS)
        .spawn()
        .ok()
}

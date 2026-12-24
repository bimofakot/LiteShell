//! Tombol power: kunci, tidur, restart, matikan.

use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn lock() {
    // SAFETY: tidak punya prasyarat.
    if unsafe { LockWorkStation() }.is_err() {
        crate::log::warn("LockWorkStation gagal");
    }
}

pub fn sleep() {
    // Catatan: bila hibernasi aktif di Windows, perilaku bisa jadi hibernasi.
    // SAFETY: tidak punya prasyarat.
    unsafe {
        SetSuspendState(0, 0, 0);
    }
}

fn shutdown(arg: &str) {
    let r = Command::new("shutdown")
        .args([arg, "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    if r.is_err() {
        crate::log::warn("perintah shutdown gagal dijalankan");
    }
}

pub fn restart() {
    shutdown("/r");
}

pub fn shut_down() {
    shutdown("/s");
}

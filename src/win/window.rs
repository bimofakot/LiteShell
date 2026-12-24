//! Utilitas jendela: gaya tool window, layar, fokus.

use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, SM_CXSCREEN,
    SM_CYSCREEN, SetForegroundWindow, SetWindowLongPtrW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

/// Sembunyikan dari taskbar. Dengan `no_activate` jendela juga tidak merebut fokus saat diklik
/// (cocok untuk bar dan dock, tidak untuk launcher yang butuh keyboard).
pub fn set_tool_window(h: isize, no_activate: bool) {
    // SAFETY: `h` adalah HWND jendela milik proses ini.
    unsafe {
        let cur = GetWindowLongPtrW(hwnd(h), GWL_EXSTYLE);
        let mut add = WS_EX_TOOLWINDOW.0;
        if no_activate {
            add |= WS_EX_NOACTIVATE.0;
        }
        SetWindowLongPtrW(hwnd(h), GWL_EXSTYLE, cur | add as isize);
    }
}

/// Ukuran layar utama dalam piksel fisik.
pub fn screen_size() -> (i32, i32) {
    // SAFETY: GetSystemMetrics tidak punya prasyarat.
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// Apakah jendela `h` sedang jadi jendela latar depan.
pub fn is_foreground(h: isize) -> bool {
    // SAFETY: tidak punya prasyarat.
    unsafe { GetForegroundWindow() == hwnd(h) }
}

pub fn bring_to_front(h: isize) {
    // SAFETY: `h` milik proses ini. Hasil diabaikan, Windows boleh menolak.
    unsafe {
        let _ = SetForegroundWindow(hwnd(h));
    }
}

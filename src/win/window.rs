//! Utilitas jendela: gaya tool window, layar, fokus.

use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, SM_CXSCREEN,
    SM_CYSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

/// Sembunyikan dari taskbar dan Alt+Tab. Dengan `no_activate` jendela juga tidak merebut fokus saat
/// diklik (cocok untuk bar dan dock, tidak untuk launcher yang butuh keyboard).
///
/// winit memberi `WS_EX_APPWINDOW` pada jendela tanpa owner, dan gaya itu mengalahkan
/// `WS_EX_TOOLWINDOW` (jendela tetap muncul di Alt+Tab). Karena itu `WS_EX_APPWINDOW` dibuang di sini.
/// winit menulis ulang gaya ini setiap ada perubahan flag jendela (mis. sembunyi/tampil), jadi
/// panggil fungsi ini lagi setiap jendela ditampilkan.
pub fn set_tool_window(h: isize, no_activate: bool) {
    // SAFETY: `h` adalah HWND jendela milik proses ini.
    unsafe {
        let cur = GetWindowLongPtrW(hwnd(h), GWL_EXSTYLE);
        let mut add = WS_EX_TOOLWINDOW.0;
        if no_activate {
            add |= WS_EX_NOACTIVATE.0;
        }
        let new = (cur & !(WS_EX_APPWINDOW.0 as isize)) | add as isize;
        if new != cur {
            SetWindowLongPtrW(hwnd(h), GWL_EXSTYLE, new);
            // Beri tahu sistem bahwa gaya berubah tanpa menggeser, mengubah ukuran, atau memberi fokus.
            let _ = SetWindowPos(
                hwnd(h),
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        crate::log::info(&format!(
            "gaya jendela {h:#x}: ex-style {cur:#x} -> {new:#x} (tool window, tanpa app window)"
        ));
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

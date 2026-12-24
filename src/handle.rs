//! Mengambil HWND dari jendela Slint (hanya ada setelah jendela asli dibuat).

use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn hwnd_of(window: &slint::Window) -> Option<isize> {
    let handle = window.window_handle();
    match handle.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

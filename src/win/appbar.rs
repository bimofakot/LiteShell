//! Appbar di tepi atas layar lewat SHAppBarMessage, supaya jendela lain tidak menutup bar.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Shell::{
    ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetSystemMetrics, GetWindowLongPtrW, HWND_TOPMOST, SM_CXSCREEN, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos, WM_APP, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

/// HWND appbar yang sedang terdaftar (0 = tidak ada). Disimpan sebagai isize agar bisa
/// dibaca dari panic hook.
static REGISTERED: AtomicIsize = AtomicIsize::new(0);

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

/// Sembunyikan dari taskbar dan jangan merebut fokus saat diklik.
pub fn set_tool_window(h: isize) {
    // SAFETY: `h` adalah HWND jendela milik proses ini.
    unsafe {
        let cur = GetWindowLongPtrW(hwnd(h), GWL_EXSTYLE);
        let add = (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize;
        SetWindowLongPtrW(hwnd(h), GWL_EXSTYLE, cur | add);
    }
}

/// Daftarkan jendela sebagai appbar di tepi atas setinggi `height` piksel fisik,
/// lalu posisikan jendela di area yang disetujui sistem.
pub fn register_top(h: isize, height: i32) -> Option<Rect> {
    let mut abd = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd(h),
        uCallbackMessage: WM_APP + 1,
        uEdge: ABE_TOP,
        ..Default::default()
    };
    // SAFETY: `abd` valid selama panggilan, cbSize benar, HWND milik proses ini.
    unsafe {
        if SHAppBarMessage(ABM_NEW, &mut abd) == 0 {
            return None;
        }
        REGISTERED.store(h, Ordering::SeqCst);

        let width = GetSystemMetrics(SM_CXSCREEN);
        abd.rc = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.bottom = abd.rc.top + height;
        SHAppBarMessage(ABM_SETPOS, &mut abd);

        let r = abd.rc;
        let _ = SetWindowPos(
            hwnd(h),
            Some(HWND_TOPMOST),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
        Some(Rect {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        })
    }
}

/// Lepas appbar agar ruang layar dikembalikan. Aman dipanggil berkali-kali
/// dan dari panic hook.
pub fn unregister() {
    let h = REGISTERED.swap(0, Ordering::SeqCst);
    if h == 0 {
        return;
    }
    let mut abd = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: hwnd(h),
        ..Default::default()
    };
    // SAFETY: sama seperti di atas.
    unsafe {
        SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
}

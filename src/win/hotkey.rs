//! Hotkey global di thread sendiri dengan message loop sendiri, karena loop jendela milik
//! Slint tidak menerima WM_HOTKEY tanpa HWND.
//!   Ctrl+Alt+Q : keluar darurat
//!   Alt+Space  : buka/tutup launcher

use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

const ID_QUIT: i32 = 1;
const ID_LAUNCHER: i32 = 2;
const VK_Q: u32 = 0x51;
const VK_SPACE: u32 = 0x20;

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Quit,
    ToggleLauncher,
}

pub fn spawn(on_action: impl Fn(Action) + Send + 'static) {
    let spawned = std::thread::Builder::new()
        .name("hotkey".into())
        .spawn(move || {
            // SAFETY: hwnd None berarti hotkey diikat ke thread ini.
            unsafe {
                if RegisterHotKey(None, ID_QUIT, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_Q)
                    .is_err()
                {
                    crate::log::warn("hotkey Ctrl+Alt+Q gagal didaftarkan");
                }
                if RegisterHotKey(None, ID_LAUNCHER, MOD_ALT | MOD_NOREPEAT, VK_SPACE).is_err() {
                    crate::log::warn("hotkey Alt+Space gagal didaftarkan");
                }
            }
            let mut msg = MSG::default();
            // SAFETY: `msg` valid. GetMessageW mengembalikan 0 untuk WM_QUIT dan -1 untuk error.
            while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
                if msg.message == WM_HOTKEY {
                    match msg.wParam.0 as i32 {
                        ID_QUIT => on_action(Action::Quit),
                        ID_LAUNCHER => on_action(Action::ToggleLauncher),
                        _ => {}
                    }
                }
            }
        });
    if spawned.is_err() {
        crate::log::warn("thread hotkey gagal dibuat");
    }
}

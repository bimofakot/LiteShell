//! Hotkey keluar darurat (Ctrl+Alt+Q) di thread sendiri dengan message loop sendiri,
//! karena loop jendela milik Slint tidak menerima WM_HOTKEY tanpa HWND.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

const HOTKEY_ID: i32 = 1;
const VK_Q: u32 = 0x51;

pub fn spawn_quit_hotkey(on_hotkey: fn()) {
    let spawned = std::thread::Builder::new()
        .name("hotkey".into())
        .spawn(move || {
            // SAFETY: hwnd None berarti hotkey diikat ke thread ini.
            let reg = unsafe {
                RegisterHotKey(None, HOTKEY_ID, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_Q)
            };
            if reg.is_err() {
                crate::log::warn("hotkey Ctrl+Alt+Q gagal didaftarkan (mungkin sudah dipakai)");
                return;
            }
            let mut msg = MSG::default();
            // SAFETY: `msg` valid. GetMessageW mengembalikan 0 untuk WM_QUIT dan -1 untuk error.
            while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
                if msg.message == WM_HOTKEY {
                    on_hotkey();
                }
            }
        });
    if spawned.is_err() {
        crate::log::warn("thread hotkey gagal dibuat");
    }
}

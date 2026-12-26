//! Semua pemanggilan Win32 tinggal di sini. Modul lain tidak boleh memakai `unsafe` Win32.
//! Di non-Windows hanya ada stub supaya kode bisa di-check di Linux.

#[cfg(windows)]
pub mod appbar;
#[cfg(windows)]
pub mod hotkey;
#[cfg(windows)]
pub mod power;
#[cfg(windows)]
pub mod shell;
#[cfg(windows)]
pub mod shortcuts;
#[cfg(windows)]
pub mod sysinfo;
#[cfg(windows)]
pub mod window;
#[cfg(windows)]
pub mod windows_watch;

// Logika murni, ikut dibuild dan dites di semua platform.
pub mod window_filter;

#[cfg(not(windows))]
mod stub;
#[cfg(not(windows))]
pub use stub::*;

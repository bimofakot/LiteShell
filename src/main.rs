//! LiteShell Tahap 1: bar atas sebagai appbar.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod log;
mod win;

slint::include_modules!();

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// Tinggi bar dalam piksel logis (dikali skala DPI saat didaftarkan).
const BAR_HEIGHT: f32 = 32.0;

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn hwnd_of(window: &slint::Window) -> Option<isize> {
    let handle = window.window_handle();
    match handle.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

fn quit() {
    let _ = slint::quit_event_loop();
}

fn open_or_log(target: &str) {
    if !win::shell::open(target) {
        log::warn(&format!("gagal membuka: {target}"));
    }
}

fn main() -> Result<(), slint::PlatformError> {
    // Apapun yang terjadi, jangan tinggalkan ruang layar yang "hilang".
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        win::appbar::unregister();
        log::warn(&format!("panic: {info}"));
        default_hook(info);
    }));

    log::info("LiteShell mulai");
    let bar = Bar::new()?;
    bar.set_user_name(win::sysinfo::user_name().into());

    bar.on_quit_clicked(quit);
    bar.on_apps_clicked(|| log::info("Apps Menu diklik (launcher belum ada, Tahap 2)"));
    bar.on_wifi_clicked(|| open_or_log("ms-availablenetworks:"));
    bar.on_volume_clicked(|| open_or_log("ms-settings:sound"));
    bar.on_notify_clicked(|| open_or_log("ms-actioncenter:"));
    bar.on_settings_clicked(|| open_or_log("ms-settings:"));

    win::hotkey::spawn_quit_hotkey(quit);

    // Jam, CPU, RAM: satu timer 1 detik. Tidak ada timer lain, jadi idle tetap tenang.
    let mut cpu = win::sysinfo::CpuSampler::new();
    let weak = bar.as_weak();
    let stats_timer = Timer::default();
    let mut tick = move || {
        let Some(bar) = weak.upgrade() else { return };
        if let Some(p) = cpu.sample() {
            bar.set_cpu_text(format!("CPU {p:.0}%").into());
        }
        if let Some((used, total)) = win::sysinfo::ram_gb() {
            bar.set_ram_text(format!("{used:.0}GB / {total:.0}GB").into());
        }
        let c = win::sysinfo::local_clock();
        let day = DAYS[usize::from(c.day_of_week) % 7];
        let month = MONTHS[usize::from(c.month.max(1) - 1) % 12];
        bar.set_time_text(format!("{day} {} {month}, {:02}:{:02}", c.day, c.hour, c.minute).into());
    };
    tick();
    stats_timer.start(TimerMode::Repeated, Duration::from_secs(1), tick);

    // Jendela asli baru dibuat saat event loop berjalan, jadi HWND dicari berulang
    // (maksimal ~3 detik) lalu appbar didaftarkan satu kali.
    bar.show()?;
    let setup_timer = Rc::new(Timer::default());
    let attempts = Rc::new(Cell::new(0u32));
    {
        let timer_for_stop = setup_timer.clone();
        let weak = bar.as_weak();
        setup_timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
            let Some(bar) = weak.upgrade() else {
                timer_for_stop.stop();
                return;
            };
            attempts.set(attempts.get() + 1);
            let Some(h) = hwnd_of(bar.window()) else {
                if attempts.get() > 100 {
                    log::warn("HWND bar tidak ditemukan, appbar tidak didaftarkan");
                    timer_for_stop.stop();
                }
                return;
            };
            timer_for_stop.stop();
            win::appbar::set_tool_window(h);
            let height = (BAR_HEIGHT * bar.window().scale_factor()).round() as i32;
            match win::appbar::register_top(h, height) {
                Some(r) => log::info(&format!(
                    "appbar terdaftar: {}x{} di ({}, {})",
                    r.right - r.left,
                    r.bottom - r.top,
                    r.left,
                    r.top
                )),
                None => log::warn("registrasi appbar gagal"),
            }
        });
    }

    let result = slint::run_event_loop();
    win::appbar::unregister();
    log::info("LiteShell selesai");
    result
}

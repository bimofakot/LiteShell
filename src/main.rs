//! Mashell: bar atas (appbar) dan launcher.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appcache;
mod config;
mod dock;
mod dock_model;
mod handle;
mod launcher;
mod log;
mod update;
mod win;

slint::include_modules!();

use handle::hwnd_of;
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

fn quit() {
    let _ = slint::quit_event_loop();
}

fn open_or_log(target: &str) {
    if !win::shell::open(target) {
        log::warn(&format!("gagal membuka: {target}"));
    }
}

/// Mode proses anak: pindai Start Menu dan ikon pin dock, tulis kedua cache, lalu keluar.
fn build_cache() {
    let apps = win::shortcuts::scan_apps();
    match appcache::write(&apps) {
        Ok(()) => log::info(&format!("cache aplikasi ditulis: {} aplikasi", apps.len())),
        Err(e) => log::warn(&format!("gagal menulis cache aplikasi: {e}")),
    }
    let pins = win::shortcuts::pin_icons(&config::load_pins());
    match appcache::write_pins(&pins) {
        Ok(()) => log::info(&format!("cache pin dock ditulis: {} pin", pins.len())),
        Err(e) => log::warn(&format!("gagal menulis cache pin dock: {e}")),
    }
}

/// Segarkan cache lewat proses anak bila cache aplikasi sudah tua (6 jam) atau daftar pin di config
/// berbeda dari `pins.cache`. Proses anak yang menanggung beban RAM pemindaian ikon dan langsung
/// keluar. Hasilnya dibaca ulang oleh launcher dan dock.
fn refresh_caches_if_needed(pins: &[config::Pin]) {
    if !appcache::is_stale(Duration::from_secs(6 * 3600)) && !dock::cache_outdated(pins) {
        return;
    }
    std::thread::spawn(|| {
        let Some(mut child) = win::shell::spawn_self_hidden("--build-cache") else {
            log::warn("proses pemindai ikon gagal dijalankan");
            return;
        };
        let _ = child.wait();
        let _ = slint::invoke_from_event_loop(|| {
            launcher::reload();
            dock::reload_icons();
        });
    });
}

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args().any(|a| a == "--build-cache") {
        build_cache();
        return Ok(());
    }
    if std::env::args().any(|a| a == "--debug-windows") {
        // Mode uji potongan 2 dock: hasilnya ada di mashell.log.
        win::windows_watch::run_diagnostic(30);
        return Ok(());
    }
    // Pembaruan tertunda ditukar sebelum apa pun dibuat. Bila berhasil, exe baru sudah berjalan.
    if update::apply_pending_and_relaunch() {
        return Ok(());
    }
    // Apapun yang terjadi, jangan tinggalkan ruang layar yang "hilang".
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        win::appbar::unregister();
        log::warn(&format!("panic: {info}"));
        default_hook(info);
    }));

    log::info(&format!("Mashell v{} mulai", env!("CARGO_PKG_VERSION")));
    let bar = Bar::new()?;
    bar.set_user_name(win::sysinfo::user_name().into());

    bar.on_quit_clicked(quit);
    bar.on_apps_clicked(launcher::toggle);
    bar.on_wifi_clicked(|| open_or_log("ms-availablenetworks:"));
    bar.on_volume_clicked(|| open_or_log("ms-settings:sound"));
    bar.on_notify_clicked(|| open_or_log("ms-actioncenter:"));
    bar.on_settings_clicked(|| open_or_log("ms-settings:"));
    bar.on_update_clicked(|| {
        update::request_restart();
        quit();
    });
    if config::load_check_updates() {
        let weak = bar.as_weak();
        update::start_background(move |version| {
            let _ = weak.upgrade_in_event_loop(move |bar| {
                bar.set_update_text(format!("Update {version}: mulai ulang").into());
            });
        });
    }

    let user = win::sysinfo::user_name();
    launcher::init(&user)?;
    let pins = config::load_pins();
    dock::init(pins.clone())?;
    refresh_caches_if_needed(&pins);
    win::hotkey::spawn(|action| match action {
        win::hotkey::Action::Quit => quit(),
        win::hotkey::Action::ToggleLauncher => launcher::toggle_from_any_thread(),
    });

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
            win::window::set_tool_window(h, true);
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
    dock::shutdown();
    win::appbar::unregister();
    log::info("Mashell selesai");
    update::relaunch_if_requested();
    result
}

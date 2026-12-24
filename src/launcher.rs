//! Launcher: daftar aplikasi, pencarian, buka/tutup, aksi power.

use crate::appcache::{self, AppRaw};
use crate::handle::hwnd_of;
use crate::log;
use crate::win;
use crate::{AppItem, Launcher};
use slint::{
    ComponentHandle, Image, Model, ModelRc, PhysicalPosition, Rgba8Pixel, SharedPixelBuffer,
    SharedString, Timer, TimerMode, VecModel,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Ukuran panel dalam piksel logis (harus sama dengan width/height di launcher.slint).
const PANEL_W: f32 = 1036.0;
const PANEL_H: f32 = 574.0;

struct AppEntry {
    name: String,
    path: String,
    icon: Image,
}

pub struct Controller {
    ui: Launcher,
    apps: RefCell<Vec<AppEntry>>,
    query: RefCell<String>,
    model: Rc<VecModel<AppItem>>,
    hwnd: Cell<Option<isize>>,
    styled: Cell<bool>,
    activate_timer: Timer,
    focus_timer: Timer,
}

thread_local! {
    static CTRL: RefCell<Option<Rc<Controller>>> = const { RefCell::new(None) };
}

fn current() -> Option<Rc<Controller>> {
    CTRL.with(|c| c.borrow().clone())
}

/// Buat launcher (belum ditampilkan) dan mulai memindai aplikasi di thread latar.
/// Harus dipanggil di UI thread.
pub fn init(user: &str) -> Result<(), slint::PlatformError> {
    let ui = Launcher::new()?;
    ui.set_user_name(user.into());
    let initial: String = user
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    ui.set_user_initial(initial.into());

    let model = Rc::new(VecModel::<AppItem>::default());
    ui.set_apps(ModelRc::from(model.clone()));

    let c = Rc::new(Controller {
        ui,
        apps: RefCell::new(Vec::new()),
        query: RefCell::new(String::new()),
        model,
        hwnd: Cell::new(None),
        styled: Cell::new(false),
        activate_timer: Timer::default(),
        focus_timer: Timer::default(),
    });
    c.wire();
    CTRL.with(|slot| *slot.borrow_mut() = Some(c));

    // Tampilkan dulu dari cache (cepat, tanpa memuat ekstensi shell di proses ini).
    if let Some(c) = current() {
        c.set_apps(appcache::read());
    }
    // Segarkan cache lewat proses anak bila sudah tua. Proses anak yang menanggung
    // beban RAM pemindaian ikon dan langsung keluar setelahnya.
    if appcache::is_stale(Duration::from_secs(6 * 3600)) {
        std::thread::spawn(|| {
            let Some(mut child) = win::shell::spawn_self_hidden("--build-cache") else {
                log::warn("proses pemindai ikon gagal dijalankan");
                return;
            };
            let _ = child.wait();
            let _ = slint::invoke_from_event_loop(|| {
                if let Some(c) = current() {
                    c.set_apps(appcache::read());
                    log::info("daftar aplikasi disegarkan dari cache");
                }
            });
        });
    }
    Ok(())
}

/// Buka/tutup launcher. Dipanggil dari UI thread.
pub fn toggle() {
    if let Some(c) = current() {
        c.toggle();
    }
}

/// Sama seperti `toggle`, aman dipanggil dari thread mana pun (misalnya thread hotkey).
pub fn toggle_from_any_thread() {
    let _ = slint::invoke_from_event_loop(toggle);
}

impl Controller {
    fn wire(self: &Rc<Self>) {
        let c = self.clone();
        self.ui.on_dismiss(move || c.hide());

        let c = self.clone();
        self.ui.on_launch(move |path| {
            if !win::shell::open(&path) {
                log::warn(&format!("gagal membuka aplikasi: {path}"));
            }
            c.hide();
        });

        let c = self.clone();
        self.ui.on_key_typed(move |text| c.type_text(&text));

        let c = self.clone();
        self.ui.on_backspace(move || {
            c.query.borrow_mut().pop();
            c.refilter();
        });

        let c = self.clone();
        self.ui.on_power_action(move |id| {
            c.hide();
            match id.as_str() {
                "lock" => win::power::lock(),
                "sleep" => win::power::sleep(),
                "restart" => win::power::restart(),
                "shutdown" => win::power::shut_down(),
                other => log::warn(&format!("aksi power tidak dikenal: {other}")),
            }
        });

        let c = self.clone();
        self.ui.on_settings_clicked(move || {
            let _ = win::shell::open("ms-settings:");
            c.hide();
        });
    }

    fn set_apps(&self, raw: Vec<AppRaw>) {
        let entries = raw
            .into_iter()
            .map(|a| {
                let icon = if a.width > 0 && a.rgba.len() == (a.width * a.height * 4) as usize {
                    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(a.width, a.height);
                    buf.make_mut_bytes().copy_from_slice(&a.rgba);
                    Image::from_rgba8_premultiplied(buf)
                } else {
                    Image::default()
                };
                AppEntry {
                    name: a.name,
                    path: a.path,
                    icon,
                }
            })
            .collect();
        *self.apps.borrow_mut() = entries;
        self.refilter();
    }

    fn type_text(&self, text: &str) {
        // Buang tombol khusus (kode kontrol dan private-use area) dari input.
        let clean: String = text
            .chars()
            .filter(|c| !c.is_control() && !('\u{E000}'..='\u{F8FF}').contains(c))
            .collect();
        if clean.is_empty() {
            return;
        }
        self.query.borrow_mut().push_str(&clean);
        self.refilter();
    }

    fn refilter(&self) {
        let q = self.query.borrow().to_lowercase();
        self.ui
            .set_query(SharedString::from(self.query.borrow().as_str()));
        let apps = self.apps.borrow();
        let mut hits: Vec<&AppEntry> = apps
            .iter()
            .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q))
            .collect();
        // Yang diawali kata yang diketik tampil lebih dulu.
        hits.sort_by_key(|a| !(q.is_empty() || a.name.to_lowercase().starts_with(&q)));
        let items: Vec<AppItem> = hits
            .into_iter()
            .map(|a| AppItem {
                name: a.name.as_str().into(),
                icon: a.icon.clone(),
                path: a.path.as_str().into(),
            })
            .collect();
        self.model.set_vec(items);
        self.ui.set_selected(0);
        self.ui.invoke_reset_scroll();
    }

    fn toggle(self: &Rc<Self>) {
        if self.ui.window().is_visible() {
            self.hide();
        } else {
            self.show();
        }
    }

    fn show(self: &Rc<Self>) {
        self.query.borrow_mut().clear();
        self.refilter();
        self.ui.set_power_open(false);
        self.ui.set_pending(SharedString::new());

        let win = self.ui.window();
        let scale = win.scale_factor();
        let (sw, sh) = win::window::screen_size();
        let w = (PANEL_W * scale).round() as i32;
        let h = (PANEL_H * scale).round() as i32;
        win.set_position(PhysicalPosition::new((sw - w) / 2, (sh - h) / 2));
        if let Err(e) = self.ui.show() {
            log::warn(&format!("launcher gagal tampil: {e}"));
            return;
        }

        // HWND baru ada setelah jendela asli dibuat. Cari berulang (maksimal ~2 detik),
        // lalu beri gaya, fokus, dan mulai memantau kehilangan fokus.
        let c = self.clone();
        let attempts = Cell::new(0u32);
        self.activate_timer
            .start(TimerMode::Repeated, Duration::from_millis(20), move || {
                attempts.set(attempts.get() + 1);
                let Some(h) = hwnd_of(c.ui.window()) else {
                    if attempts.get() > 100 {
                        log::warn("HWND launcher tidak ditemukan");
                        c.activate_timer.stop();
                    }
                    return;
                };
                c.activate_timer.stop();
                c.hwnd.set(Some(h));
                if !c.styled.get() {
                    win::window::set_tool_window(h, false);
                    c.styled.set(true);
                }
                let w = c.ui.window();
                let scale = w.scale_factor();
                let (sw, sh) = win::window::screen_size();
                let pw = (PANEL_W * scale).round() as i32;
                let ph = (PANEL_H * scale).round() as i32;
                w.set_position(PhysicalPosition::new((sw - pw) / 2, (sh - ph) / 2));
                win::window::bring_to_front(h);
                c.ui.invoke_focus_input();
                c.start_focus_watch(h);
            });
    }

    /// Tutup launcher bila jendela lain mengambil fokus (klik di luar panel).
    fn start_focus_watch(self: &Rc<Self>, h: isize) {
        let c = self.clone();
        let seen = Cell::new(false);
        let ticks = Cell::new(0u32);
        self.focus_timer
            .start(TimerMode::Repeated, Duration::from_millis(250), move || {
                ticks.set(ticks.get() + 1);
                if win::window::is_foreground(h) {
                    seen.set(true);
                } else if seen.get() || ticks.get() > 8 {
                    c.hide();
                }
            });
    }

    fn hide(&self) {
        self.activate_timer.stop();
        self.focus_timer.stop();
        if let Err(e) = self.ui.hide() {
            log::warn(&format!("launcher gagal ditutup: {e}"));
        }
    }
}

// Menghindari peringatan "unused" untuk trait Model yang dipakai lewat VecModel::set_vec di atas.
#[allow(dead_code)]
fn _model_len(m: &VecModel<AppItem>) -> usize {
    m.row_count()
}

//! Dock: pil ikon di bawah tengah layar. Ikon pin dibaca dari `pins.cache` (dibuat proses anak),
//! jendela terbuka dipantau lewat `windows_watch` dengan debounce, susunan ikon dari `dock_model`.
//! Potongan ini hanya menampilkan. Klik (buka/aktifkan) menyusul di potongan 4.

use crate::appcache;
use crate::config::Pin;
use crate::dock_model::{DockState, Slot, pins_match_cache};
use crate::handle::hwnd_of;
use crate::log;
use crate::win;
use crate::{Dock, DockItem};
use slint::{
    ComponentHandle, Image, LogicalSize, Model, ModelRc, PhysicalPosition, Rgba8Pixel,
    SharedPixelBuffer, Timer, TimerMode, VecModel,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

// Ukuran dalam piksel logis, harus sama dengan ui/dock.slint.
const CELL_W: f32 = 44.0;
const SPACING: f32 = 4.0;
const PAD_X: f32 = 8.0;
const DOCK_H: f32 = 56.0;
/// Jarak pil dari tepi bawah layar.
const MARGIN_BOTTOM: f32 = 8.0;
/// Rentetan peristiwa jendela digabung jadi satu pembaruan. Peristiwa pertama menjadwalkan pembaruan
/// sekian milidetik kemudian, peristiwa berikutnya di rentang itu tidak menjadwalkan lagi, jadi
/// pembaruan tidak tertunda terus walau ada jendela yang sering berganti judul.
const DEBOUNCE: Duration = Duration::from_millis(120);

struct Controller {
    ui: Dock,
    pins: Vec<Pin>,
    /// Ikon per pin (sejajar dengan `pins`), `None` bila tidak ada.
    icons: RefCell<Vec<Option<Image>>>,
    state: RefCell<DockState>,
    last: RefCell<Vec<Slot>>,
    model: Rc<VecModel<DockItem>>,
    refresh_timer: Timer,
    pending: Cell<bool>,
    setup_timer: Timer,
}

thread_local! {
    static CTRL: RefCell<Option<Rc<Controller>>> = const { RefCell::new(None) };
}

fn current() -> Option<Rc<Controller>> {
    CTRL.with(|c| c.borrow().clone())
}

/// Apakah `pins.cache` perlu dibuat ulang karena daftar pin di config berubah atau belum ada.
pub fn cache_outdated(pins: &[Pin]) -> bool {
    !pins_match_cache(&appcache::read_pins(), pins)
}

/// Buat dock, tampilkan, dan mulai memantau jendela. Harus dipanggil di UI thread.
pub fn init(pins: Vec<Pin>) -> Result<(), slint::PlatformError> {
    let ui = Dock::new()?;
    let model = Rc::new(VecModel::<DockItem>::default());
    ui.set_items(ModelRc::from(model.clone()));
    let c = Rc::new(Controller {
        ui,
        pins,
        icons: RefCell::new(Vec::new()),
        state: RefCell::new(DockState::default()),
        last: RefCell::new(Vec::new()),
        model,
        refresh_timer: Timer::default(),
        pending: Cell::new(false),
        setup_timer: Timer::default(),
    });
    c.load_icons();
    c.refresh();
    c.place();
    c.ui.show()?;
    c.finish_window_setup();
    CTRL.with(|slot| *slot.borrow_mut() = Some(c.clone()));

    let hooks = win::windows_watch::start(|| {
        if let Some(c) = current() {
            c.schedule();
        }
    });
    log::info(&format!("dock tampil, hook jendela terpasang: {hooks}"));
    Ok(())
}

/// Baca ulang `pins.cache` (setelah proses anak selesai) dan gambar ulang ikon.
pub fn reload_icons() {
    if let Some(c) = current() {
        c.load_icons();
        let slots = c.last.borrow().clone();
        c.apply(&slots);
    }
}

/// Lepas hook jendela. Dipanggil sekali setelah event loop selesai.
pub fn shutdown() {
    win::windows_watch::stop();
}

fn to_image(a: &appcache::AppRaw) -> Option<Image> {
    let expected = (a.width as usize)
        .checked_mul(a.height as usize)?
        .checked_mul(4)?;
    if a.width == 0 || a.rgba.len() != expected {
        return None;
    }
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(a.width, a.height);
    buf.make_mut_bytes().copy_from_slice(&a.rgba);
    Some(Image::from_rgba8_premultiplied(buf))
}

impl Controller {
    fn load_icons(&self) {
        let raw = appcache::read_pins();
        // Hanya dipakai bila cache memang dari daftar pin ini, kalau tidak urutannya bisa tertukar.
        let icons = if pins_match_cache(&raw, &self.pins) {
            raw.iter().map(to_image).collect()
        } else {
            vec![None; self.pins.len()]
        };
        *self.icons.borrow_mut() = icons;
    }

    /// Jadwalkan pembaruan (debounce). Dipanggil dari callback hook, harus murah.
    fn schedule(self: &Rc<Self>) {
        if self.pending.replace(true) {
            return;
        }
        let c = self.clone();
        self.refresh_timer
            .start(TimerMode::SingleShot, DEBOUNCE, move || c.refresh());
    }

    fn refresh(&self) {
        self.pending.set(false);
        let windows = win::windows_watch::list_windows();
        let fg = win::windows_watch::foreground();
        let slots = self.state.borrow_mut().compute(&self.pins, &windows, fg);
        if *self.last.borrow() == slots {
            return;
        }
        self.apply(&slots);
        *self.last.borrow_mut() = slots;
    }

    fn apply(&self, slots: &[Slot]) {
        let icons = self.icons.borrow();
        let items: Vec<DockItem> = slots
            .iter()
            .map(|s| {
                let icon = s.pin.and_then(|i| icons.get(i)).and_then(Option::clone);
                DockItem {
                    name: s.name.as_str().into(),
                    has_icon: icon.is_some(),
                    icon: icon.unwrap_or_default(),
                    letter: s
                        .name
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().collect::<String>())
                        .unwrap_or_default()
                        .into(),
                    count: i32::try_from(s.count).unwrap_or(i32::MAX),
                    running: s.count > 0,
                    active: s.active,
                }
            })
            .collect();
        let n = items.len();
        self.model.set_vec(items);
        self.place_for(n);
    }

    fn place(&self) {
        self.place_for(self.model.row_count());
    }

    /// Atur ukuran pil menurut jumlah ikon dan taruh di bawah tengah layar.
    fn place_for(&self, n: usize) {
        let n_f = n.max(1) as f32;
        let w = 2.0 * PAD_X + n_f * CELL_W + (n_f - 1.0) * SPACING;
        let win = self.ui.window();
        let scale = win.scale_factor();
        win.set_size(LogicalSize::new(w, DOCK_H));
        let (sw, sh) = win::window::screen_size();
        let pw = (w * scale).round() as i32;
        let ph = (DOCK_H * scale).round() as i32;
        let margin = (MARGIN_BOTTOM * scale).round() as i32;
        win.set_position(PhysicalPosition::new((sw - pw) / 2, sh - ph - margin));
    }

    /// HWND baru ada setelah jendela asli dibuat. Cari berulang (maksimal ~3 detik), lalu sembunyikan
    /// dari taskbar/Alt+Tab dan cegah merebut fokus. Posisi diatur ulang karena skala DPI baru pasti.
    fn finish_window_setup(self: &Rc<Self>) {
        let c = self.clone();
        let attempts = Cell::new(0u32);
        self.setup_timer
            .start(TimerMode::Repeated, Duration::from_millis(30), move || {
                attempts.set(attempts.get() + 1);
                let Some(h) = hwnd_of(c.ui.window()) else {
                    if attempts.get() > 100 {
                        log::warn("HWND dock tidak ditemukan");
                        c.setup_timer.stop();
                    }
                    return;
                };
                c.setup_timer.stop();
                win::window::set_tool_window(h, true);
                c.place();
            });
    }
}

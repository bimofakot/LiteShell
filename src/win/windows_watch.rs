//! Memantau jendela aplikasi yang terbuka (untuk dock): daftar saat ini lewat `EnumWindows`
//! dan pemberitahuan perubahan lewat `SetWinEventHook` (bukan polling).
//!
//! Hook jenis out-of-context hanya jalan bila thread yang memasangnya memompa pesan, jadi `start`
//! harus dipanggil dari thread UI (event loop Slint/winit sudah memompa pesan). Callback hook
//! hanya memanggil `on_event` yang disimpan. `on_event` harus murah (mis. menandai "kotor" atau
//! menjadwalkan timer debounce), pembaruan model dilakukan di luar callback.

// Dipakai oleh dock pada potongan berikutnya.
#![allow(dead_code)]

use super::window_filter::{WinInfo, is_app_window};
use std::cell::RefCell;
use std::ffi::c_void;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, EnumWindows,
    GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowLongPtrW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, MSG, OBJID_WINDOW,
    PM_REMOVE, PeekMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow, TranslateMessage,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, PWSTR};

/// Jendela aplikasi yang lolos penyaring.
#[derive(Debug, Clone)]
pub struct AppWindow {
    pub hwnd: isize,
    pub title: String,
    /// Path penuh exe pemilik jendela. Kosong bila tidak bisa dibaca (mis. proses berhak admin).
    pub exe: String,
}

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

unsafe extern "system" fn collect_hwnd(h: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` berisi pointer ke `Vec<HWND>` milik `list_windows` yang masih hidup.
    let out = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    out.push(h);
    true.into() // lanjutkan pencacahan
}

/// Isi `WinInfo` dari Win32. Pemanggil sudah memastikan jendela terlihat.
fn info_of(h: HWND, own_pid: u32) -> (WinInfo, u32) {
    let mut title = [0u16; 512];
    let mut class = [0u16; 256];
    let mut pid = 0u32;
    let mut cloaked = 0u32;
    // SAFETY: `h` berasal dari EnumWindows. Semua buffer lokal dan ukurannya sesuai.
    let (ex, has_owner, title_len, class_len, is_cloaked) = unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        // GetWindow gagal bila tidak ada owner.
        let has_owner = GetWindow(h, GW_OWNER)
            .map(|o| !o.0.is_null())
            .unwrap_or(false);
        let title_len = GetWindowTextW(h, &mut title);
        let class_len = GetClassNameW(h, &mut class);
        GetWindowThreadProcessId(h, Some(&mut pid));
        let is_cloaked = DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0;
        (ex, has_owner, title_len, class_len, is_cloaked)
    };
    let info = WinInfo {
        visible: true,
        has_owner,
        ex_tool_window: ex & WS_EX_TOOLWINDOW.0 != 0,
        ex_app_window: ex & WS_EX_APPWINDOW.0 != 0,
        cloaked: is_cloaked,
        title: String::from_utf16_lossy(&title[..title_len.max(0) as usize]),
        class: String::from_utf16_lossy(&class[..class_len.max(0) as usize]),
        own_process: pid == own_pid,
    };
    (info, pid)
}

/// Path penuh exe dari proses `pid`, atau string kosong bila tidak bisa dibuka.
fn exe_of(pid: u32) -> String {
    // SAFETY: handle dibuka dan ditutup di sini. `buf` hidup selama panggilan dan `len` memuat ukurannya.
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(process);
        if ok {
            String::from_utf16_lossy(&buf[..len as usize])
        } else {
            String::new()
        }
    }
}

/// Semua jendela aplikasi yang sedang terbuka, urutan z dari atas ke bawah.
pub fn list_windows() -> Vec<AppWindow> {
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: callback hanya mengisi `all`, yang hidup sampai EnumWindows selesai.
    unsafe {
        let _ = EnumWindows(
            Some(collect_hwnd),
            LPARAM(&mut all as *mut Vec<HWND> as isize),
        );
    }
    // SAFETY: tidak punya prasyarat.
    let own_pid = unsafe { GetCurrentProcessId() };
    let mut out = Vec::new();
    for h in all {
        // SAFETY: `h` dari EnumWindows. Cek murah dulu sebelum mengumpulkan info lain.
        if !unsafe { IsWindowVisible(h) }.as_bool() {
            continue;
        }
        let (info, pid) = info_of(h, own_pid);
        if is_app_window(&info) {
            out.push(AppWindow {
                hwnd: h.0 as isize,
                title: info.title,
                exe: exe_of(pid),
            });
        }
    }
    out
}

/// Jendela yang sedang jadi latar depan (0 bila tidak ada).
pub fn foreground() -> isize {
    // SAFETY: tidak punya prasyarat.
    unsafe { GetForegroundWindow().0 as isize }
}

/// Pulihkan (bila diminimalkan) lalu jadikan jendela latar depan. Windows boleh menolak.
pub fn activate(h: isize) {
    let w = hwnd(h);
    // SAFETY: `h` adalah HWND jendela orang lain, panggilan gagal dengan aman bila sudah tidak ada.
    unsafe {
        if IsIconic(w).as_bool() {
            let _ = ShowWindow(w, SW_RESTORE);
        }
        let _ = SetForegroundWindow(w);
    }
}

thread_local! {
    static ON_EVENT: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
    static HOOKS: RefCell<Vec<HWINEVENTHOOK>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn hook_proc(
    _hook: HWINEVENTHOOK,
    _event: u32,
    h: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Hanya peristiwa pada jendela itu sendiri, bukan elemen di dalamnya (menu, tombol, dll.).
    if id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 || h.0.is_null() {
        return;
    }
    ON_EVENT.with(|cell| {
        // try_borrow: lindungi dari pemanggilan bersarang bila callback memompa pesan.
        if let Ok(cb) = cell.try_borrow()
            && let Some(f) = cb.as_ref()
        {
            f();
        }
    });
}

/// Pasang hook. Harus dipanggil dari thread UI. `on_event` dipanggil di thread yang sama setiap kali
/// jendela dibuat, ditutup, ditampilkan/disembunyikan, berganti judul, di-cloak, atau berpindah fokus.
/// Panggilan ulang mengganti `on_event` tanpa memasang hook kedua. Mengembalikan jumlah hook aktif.
pub fn start(on_event: impl Fn() + 'static) -> usize {
    ON_EVENT.with(|cell| *cell.borrow_mut() = Some(Box::new(on_event)));
    if HOOKS.with(|h| !h.borrow().is_empty()) {
        return HOOKS.with(|h| h.borrow().len());
    }
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    // (awal, akhir): fokus; create..hide (create, destroy, show, hide berurutan); judul; cloak/uncloak.
    let ranges = [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE),
        (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
        (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    ];
    for (min, max) in ranges {
        // SAFETY: `hook_proc` bertanda extern "system" dan tidak menyimpan pointer dari argumen.
        let hook = unsafe { SetWinEventHook(min, max, None, Some(hook_proc), 0, 0, flags) };
        if hook.0.is_null() {
            crate::log::warn(&format!("SetWinEventHook gagal untuk {min:#x}..{max:#x}"));
        } else {
            HOOKS.with(|h| h.borrow_mut().push(hook));
        }
    }
    HOOKS.with(|h| h.borrow().len())
}

/// Lepas semua hook dan hapus callback. Aman dipanggil berkali-kali.
pub fn stop() {
    HOOKS.with(|h| {
        for hook in h.borrow_mut().drain(..) {
            // SAFETY: `hook` dikembalikan oleh SetWinEventHook di thread ini.
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
        }
    });
    ON_EVENT.with(|cell| *cell.borrow_mut() = None);
}

/// Mode uji untuk Andra (`mashell --debug-windows`): mencatat daftar jendela ke log sekarang, lalu
/// memasang hook selama `seconds` detik dengan pompa pesan sendiri dan mencatat daftar baru setiap
/// ada perubahan. Buka dan tutup aplikasi selama itu, lalu baca `mashell.log`.
pub fn run_diagnostic(seconds: u64) {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    fn log_list(label: &str) {
        let list = list_windows();
        crate::log::info(&format!("{label}: {} jendela aplikasi", list.len()));
        for w in &list {
            crate::log::info(&format!("  [{:#x}] {} | {}", w.hwnd, w.title, w.exe));
        }
    }

    log_list("awal");
    let dirty = Rc::new(Cell::new(false));
    let flag = dirty.clone();
    let hooks = start(move || flag.set(true));
    crate::log::info(&format!(
        "hook terpasang: {hooks} (diharapkan 4), memantau {seconds} detik"
    ));
    let end = Instant::now() + Duration::from_secs(seconds);
    let mut events = 0u32;
    let mut msg = MSG::default();
    while Instant::now() < end {
        // SAFETY: `msg` lokal dan hidup selama pemanggilan. Pesan hook out-of-context dikirim
        // saat thread ini memompa pesan.
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if dirty.replace(false) {
            events += 1;
            log_list(&format!("perubahan #{events}"));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    stop();
    crate::log::info(&format!("selesai: {events} perubahan tercatat"));
}

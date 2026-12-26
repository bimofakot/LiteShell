//! Daftar aplikasi dari shortcut Start Menu beserta ikonnya.
//! Dijalankan di thread latar (butuh COM sendiri).

use crate::appcache::AppRaw;
use crate::config::Pin;
use crate::dock_model;
use std::collections::HashSet;
use std::ffi::c_void;
use std::fs;
use std::iter::once;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SHFILEINFOW, SHGFI_SYSICONINDEX,
    SHGetFileInfoW, SHGetImageList, SHIL_EXTRALARGE, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

const ICON_SIZE: i32 = 64;

fn start_menu_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            dirs.push(PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs"));
        }
    }
    dirs
}

fn collect_lnk(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_lnk(&p, out, depth + 1);
        } else if p
            .extension()
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
}

fn is_noise(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("uninstall") || n.starts_with("remove ") || n.contains("readme")
}

/// Pindai Start Menu dan ambil ikon tiap aplikasi, terurut menurut nama.
pub fn scan_apps() -> Vec<AppRaw> {
    // SAFETY: inisialisasi COM untuk thread ini, dipasangkan dengan CoUninitialize di bawah.
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();

    let mut files = Vec::new();
    for d in start_menu_dirs() {
        collect_lnk(&d, &mut files, 0);
    }
    files.sort();

    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    let mut blank: Vec<String> = Vec::new();
    for f in files {
        let Some(name) = f.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
            continue;
        };
        if is_noise(&name) || !seen.insert(name.to_lowercase()) {
            continue;
        }
        let path = f.to_string_lossy().into_owned();
        let icon = icon_via_factory(&path, ICON_SIZE).or_else(|| icon_via_system_list(&path));
        if icon.is_none() {
            blank.push(name.clone());
        }
        let (width, height, rgba) = icon.unwrap_or((0, 0, Vec::new()));
        apps.push(AppRaw {
            name,
            path,
            width,
            height,
            rgba,
        });
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    if !blank.is_empty() {
        crate::log::warn(&format!("ikon kosong untuk: {}", blank.join(", ")));
    }

    if com_ok {
        // SAFETY: pasangan dari CoInitializeEx yang berhasil.
        unsafe { CoUninitialize() };
    }
    apps
}

/// Ikon untuk tiap pin dock, satu entri per pin sesuai urutan (ikon kosong bila target tidak ketemu
/// atau ikonnya gagal diambil, dock lalu memakai huruf awal). Dijalankan di proses anak.
pub fn pin_icons(pins: &[Pin]) -> Vec<AppRaw> {
    // SAFETY: inisialisasi COM untuk thread ini, dipasangkan dengan CoUninitialize di bawah.
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let dirs = dock_model::search_dirs();
    let out = pins
        .iter()
        .map(|p| {
            let icon = dock_model::resolve_target(&p.target, &dirs).and_then(|path| {
                let path = path.to_string_lossy().into_owned();
                icon_via_factory(&path, ICON_SIZE).or_else(|| icon_via_system_list(&path))
            });
            if icon.is_none() {
                crate::log::warn(&format!("ikon pin kosong: {} ({})", p.name, p.target));
            }
            let (width, height, rgba) = icon.unwrap_or((0, 0, Vec::new()));
            AppRaw {
                name: p.name.clone(),
                path: p.target.clone(),
                width,
                height,
                rgba,
            }
        })
        .collect();
    if com_ok {
        // SAFETY: pasangan dari CoInitializeEx yang berhasil.
        unsafe { CoUninitialize() };
    }
    out
}

/// Baca piksel bitmap GDI sebagai BGRA top-down. Tidak membebaskan `hbm`.
fn bitmap_bgra(hbm: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    if hbm.0.is_null() {
        return None;
    }
    let mut bm = BITMAP::default();
    // SAFETY: `bm` valid dan ukurannya sesuai. Bitmap dimiliki pemanggil.
    unsafe {
        let got = GetObjectW(
            HGDIOBJ(hbm.0),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut c_void),
        );
        if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // negatif = baris dari atas ke bawah
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let hdc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            hdc,
            hbm,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut c_void),
            &mut bi,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(hdc);
        if lines == 0 {
            None
        } else {
            Some((w as u32, h as u32, buf))
        }
    }
}

/// BGRA -> RGBA, perbaiki alpha. `None` bila gambar sepenuhnya kosong.
fn finish_rgba(w: u32, h: u32, mut buf: Vec<u8>) -> Option<(u32, u32, Vec<u8>)> {
    for px in buf.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let any_color = buf.chunks_exact(4).any(|p| (p[0] | p[1] | p[2]) != 0);
    if !any_color {
        return None;
    }
    // Ikon lama tanpa alpha: semua alpha 0. Anggap piksel berwarna sebagai buram.
    if buf.chunks_exact(4).all(|p| p[3] == 0) {
        for px in buf.chunks_exact_mut(4) {
            px[3] = if (px[0] | px[1] | px[2]) != 0 { 255 } else { 0 };
        }
    }
    Some((w, h, buf))
}

/// Cara 1: IShellItemImageFactory (ikon sesuai tampilan Explorer).
fn icon_via_factory(path: &str, size: i32) -> Option<(u32, u32, Vec<u8>)> {
    let wide: Vec<u16> = path.encode_utf16().chain(once(0)).collect();
    // SAFETY: `wide` berakhir null dan hidup selama panggilan.
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }.ok()?;
    // SAFETY: COM sudah diinisialisasi di thread ini oleh pemanggil.
    let hbm = unsafe {
        factory.GetImage(
            SIZE { cx: size, cy: size },
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
        )
    }
    .ok()?;
    let raw = bitmap_bgra(hbm);
    // SAFETY: `hbm` dibuat oleh GetImage dan menjadi tanggung jawab kita.
    unsafe {
        let _ = DeleteObject(HGDIOBJ(hbm.0));
    }
    let (w, h, buf) = raw?;
    finish_rgba(w, h, buf)
}

/// Cara 2 (cadangan): ikon dari daftar gambar sistem ukuran extra-large (48 px).
fn icon_via_system_list(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    let wide: Vec<u16> = path.encode_utf16().chain(once(0)).collect();
    // SAFETY: struct hanya berisi data polos, nol adalah nilai awal yang sah.
    let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    // SAFETY: `wide` berakhir null, `info` valid dan ukurannya diberikan.
    let r = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        )
    };
    if r == 0 {
        return None;
    }
    // SAFETY: COM sudah aktif di thread ini.
    let list: IImageList = unsafe { SHGetImageList(SHIL_EXTRALARGE as i32) }.ok()?;
    // SAFETY: indeks berasal dari SHGetFileInfoW di atas.
    let hicon = unsafe { list.GetIcon(info.iIcon, ILD_TRANSPARENT.0) }.ok()?;
    let out = hicon_rgba(hicon);
    // SAFETY: HICON dibuat oleh GetIcon dan menjadi tanggung jawab kita.
    unsafe {
        let _ = DestroyIcon(hicon);
    }
    out
}

fn hicon_rgba(hicon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut ii = ICONINFO::default();
    // SAFETY: `ii` valid. Bitmap yang dikembalikan wajib dibebaskan pemanggil (di bawah).
    unsafe { GetIconInfo(hicon, &mut ii) }.ok()?;
    let raw = bitmap_bgra(ii.hbmColor);
    // SAFETY: kedua bitmap dibuat oleh GetIconInfo.
    unsafe {
        if !ii.hbmColor.0.is_null() {
            let _ = DeleteObject(HGDIOBJ(ii.hbmColor.0));
        }
        if !ii.hbmMask.0.is_null() {
            let _ = DeleteObject(HGDIOBJ(ii.hbmMask.0));
        }
    }
    let (w, h, buf) = raw?;
    finish_rgba(w, h, buf)
}

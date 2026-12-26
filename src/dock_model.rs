//! Logika murni dock (tanpa Win32 dan tanpa Slint, jadi bisa dites di Linux): menyusun deretan ikon
//! dari pin di `config.toml` dan jendela yang sedang terbuka, sesuai D34.
//!
//! - Pin tampil lebih dulu menurut urutan config, lalu aplikasi lain.
//! - Jendela dikelompokkan per exe dan dihitung.
//! - Urutan aplikasi lain TETAP: yang baru muncul ditaruh di akhir, tidak ikut urutan z-order
//!   (yang berubah tiap fokus pindah).

use crate::appcache::AppRaw;
use crate::config::Pin;
use crate::win::window_filter::pin_matches;
use crate::win::windows_watch::AppWindow;
use std::path::{Path, PathBuf};

/// Satu ikon di dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Indeks pin di config, `None` untuk aplikasi yang tidak di-pin.
    pub pin: Option<usize>,
    /// Nama tampilan (nama pin, atau nama exe untuk aplikasi lain).
    pub name: String,
    /// Jumlah jendela terbuka. 0 berarti pin yang belum berjalan.
    pub count: usize,
    /// Salah satu jendelanya sedang jadi latar depan.
    pub active: bool,
}

/// Ingatan urutan aplikasi non-pin antar pembaruan.
#[derive(Default)]
pub struct DockState {
    /// Kunci exe (huruf kecil) menurut urutan pertama kali muncul. Dibuang saat aplikasinya tutup semua.
    others: Vec<String>,
}

struct Other {
    key: String,
    name: String,
    count: usize,
    active: bool,
}

fn exe_stem(exe: &str) -> String {
    let file = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    match file.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("exe") && !stem.is_empty() => stem.to_owned(),
        _ => file.to_owned(),
    }
}

impl DockState {
    pub fn compute(&mut self, pins: &[Pin], windows: &[AppWindow], foreground: isize) -> Vec<Slot> {
        let mut slots: Vec<Slot> = pins
            .iter()
            .enumerate()
            .map(|(i, p)| Slot {
                pin: Some(i),
                name: p.name.clone(),
                count: 0,
                active: false,
            })
            .collect();
        let mut others: Vec<Other> = Vec::new();

        for w in windows {
            let is_fg = w.hwnd == foreground;
            if let Some(i) = pins.iter().position(|p| pin_matches(&p.target, &w.exe)) {
                slots[i].count += 1;
                slots[i].active |= is_fg;
                continue;
            }
            // Exe tidak terbaca (proses berhak admin): jangan digabung, tiap jendela berdiri sendiri.
            let (key, name) = if w.exe.is_empty() {
                (format!("hwnd:{}", w.hwnd), w.title.clone())
            } else {
                (
                    w.exe.replace('/', "\\").to_ascii_lowercase(),
                    exe_stem(&w.exe),
                )
            };
            match others.iter_mut().find(|o| o.key == key) {
                Some(o) => {
                    o.count += 1;
                    o.active |= is_fg;
                }
                None => others.push(Other {
                    key,
                    name,
                    count: 1,
                    active: is_fg,
                }),
            }
        }

        // Buang yang sudah tutup, tambahkan yang baru di akhir.
        self.others.retain(|k| others.iter().any(|o| &o.key == k));
        for o in &others {
            if !self.others.contains(&o.key) {
                self.others.push(o.key.clone());
            }
        }
        for k in &self.others {
            if let Some(o) = others.iter().find(|o| &o.key == k) {
                slots.push(Slot {
                    pin: None,
                    name: o.name.clone(),
                    count: o.count,
                    active: o.active,
                });
            }
        }
        slots
    }
}

/// Apakah isi `pins.cache` memang dibuat dari daftar pin saat ini (nama dan target sama, urutan sama).
pub fn pins_match_cache(cached: &[AppRaw], pins: &[Pin]) -> bool {
    cached.len() == pins.len()
        && cached
            .iter()
            .zip(pins)
            .all(|(c, p)| c.name == p.name && c.path == p.target)
}

/// Folder tempat mencari exe yang ditulis tanpa path (mis. `notepad.exe`): PATH, lalu folder Windows.
#[cfg_attr(not(windows), allow(dead_code))] // dipakai pembuat ikon pin (Windows)
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(root) = std::env::var_os("SystemRoot") {
        let root = PathBuf::from(root);
        dirs.push(root.join("System32"));
        dirs.push(root);
    }
    dirs
}

/// Cari file program untuk target pin. Target dengan path dipakai apa adanya, target tanpa path dicari
/// di `dirs` (tanpa ekstensi dicoba dengan `.exe`). `None` bila tidak ketemu atau bukan file.
#[cfg_attr(not(windows), allow(dead_code))] // dipakai pembuat ikon pin (Windows)
pub fn resolve_target(target: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let t = target.trim().trim_matches('"');
    if t.is_empty() {
        return None;
    }
    if t.contains(['\\', '/']) {
        let p = PathBuf::from(t);
        return p.is_file().then_some(p);
    }
    let mut names = vec![t.to_owned()];
    if Path::new(t).extension().is_none() {
        names.push(format!("{t}.exe"));
    }
    dirs.iter()
        .flat_map(|d| names.iter().map(move |n| d.join(n)))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(name: &str, target: &str) -> Pin {
        Pin {
            name: name.into(),
            target: target.into(),
        }
    }

    fn win(hwnd: isize, exe: &str) -> AppWindow {
        AppWindow {
            hwnd,
            title: format!("jendela {hwnd}"),
            exe: exe.into(),
        }
    }

    fn pins() -> Vec<Pin> {
        vec![
            pin("File Explorer", "explorer.exe"),
            pin("Chrome", r"C:\Chrome\chrome.exe"),
        ]
    }

    #[test]
    fn pin_selalu_tampil_walau_belum_berjalan() {
        let mut st = DockState::default();
        let s = st.compute(&pins(), &[], 0);
        assert_eq!(s.len(), 2);
        assert!(s.iter().all(|x| x.count == 0 && !x.active));
        assert_eq!(s[0].pin, Some(0));
    }

    #[test]
    fn jendela_dikelompokkan_per_exe_dan_dihitung() {
        let mut st = DockState::default();
        let w = [
            win(1, r"C:\Chrome\chrome.exe"),
            win(2, r"C:\Windows\explorer.exe"),
            win(3, r"c:\chrome\CHROME.EXE"),
        ];
        let s = st.compute(&pins(), &w, 3);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].count, s[0].active), (1, false));
        assert_eq!((s[1].count, s[1].active), (2, true));
    }

    #[test]
    fn aplikasi_lain_diurutkan_tetap_bukan_menurut_z_order() {
        let mut st = DockState::default();
        let a = win(10, r"C:\x\alpha.exe");
        let b = win(11, r"C:\x\beta.exe");
        let s = st.compute(&pins(), &[a.clone(), b.clone()], 0);
        assert_eq!(s[2].name, "alpha");
        assert_eq!(s[3].name, "beta");
        // z-order terbalik dan fokus pindah: urutan ikon tidak berubah.
        let s = st.compute(&pins(), &[b.clone(), a.clone()], 10);
        assert_eq!(s[2].name, "alpha");
        assert!(s[2].active);
        assert_eq!(s[3].name, "beta");
    }

    #[test]
    fn aplikasi_baru_di_akhir_dan_yang_tutup_dibuang() {
        let mut st = DockState::default();
        let a = win(10, r"C:\x\alpha.exe");
        let b = win(11, r"C:\x\beta.exe");
        let c = win(12, r"C:\x\gamma.exe");
        st.compute(&pins(), &[a.clone(), b.clone()], 0);
        let s = st.compute(&pins(), &[c.clone(), b.clone()], 0);
        let names: Vec<_> = s[2..].iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["beta", "gamma"]);
        // alpha dibuka lagi: masuk di akhir, bukan di posisi lamanya.
        let s = st.compute(&pins(), &[a, b, c], 0);
        let names: Vec<_> = s[2..].iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["beta", "gamma", "alpha"]);
    }

    #[test]
    fn exe_tak_terbaca_berdiri_sendiri() {
        let mut st = DockState::default();
        let s = st.compute(&pins(), &[win(5, ""), win(6, "")], 0);
        assert_eq!(s.len(), 4);
        assert_eq!(s[2].count, 1);
        assert_eq!(s[2].name, "jendela 5");
    }

    #[test]
    fn cache_pin_cocok_hanya_bila_nama_target_dan_urutan_sama() {
        let raw = |n: &str, p: &str| AppRaw {
            name: n.into(),
            path: p.into(),
            width: 0,
            height: 0,
            rgba: Vec::new(),
        };
        let p = pins();
        let ok = vec![
            raw("File Explorer", "explorer.exe"),
            raw("Chrome", r"C:\Chrome\chrome.exe"),
        ];
        assert!(pins_match_cache(&ok, &p));
        assert!(!pins_match_cache(&ok[..1], &p));
        assert!(!pins_match_cache(&[], &p));
        let tertukar = [
            raw("Chrome", r"C:\Chrome\chrome.exe"),
            raw("File Explorer", "explorer.exe"),
        ];
        assert!(!pins_match_cache(&tertukar, &p));
    }

    #[test]
    fn resolve_target_mencari_di_folder_dan_mencoba_exe() {
        let dir = std::env::temp_dir().join(format!("mashell-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("alat.exe");
        std::fs::write(&file, b"x").unwrap();
        let dirs = vec![PathBuf::from("/tidak/ada"), dir.clone()];
        assert_eq!(resolve_target("alat.exe", &dirs), Some(file.clone()));
        assert_eq!(resolve_target("\"alat\"", &dirs), Some(file.clone()));
        assert_eq!(resolve_target("lain.exe", &dirs), None);
        assert_eq!(resolve_target("", &dirs), None);
        let full = file.to_string_lossy().into_owned();
        assert_eq!(resolve_target(&full, &[]), Some(file));
        let _ = std::fs::remove_dir_all(dir);
    }
}

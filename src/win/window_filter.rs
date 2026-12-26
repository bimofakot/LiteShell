//! Logika murni (tanpa Win32) untuk dock: jendela mana yang dianggap "aplikasi", dan jendela mana
//! cocok dengan pin. Dipisah dari `windows_watch` supaya bisa dites di Linux.

// Dipakai oleh dock pada potongan berikutnya.
#![allow(dead_code)]

/// Ringkasan properti sebuah jendela, diisi oleh `windows_watch` dari Win32.
#[derive(Debug, Clone, Default)]
pub struct WinInfo {
    pub visible: bool,
    pub has_owner: bool,
    pub ex_tool_window: bool,
    /// `WS_EX_APPWINDOW`: memaksa jendela tampil di taskbar walau punya owner.
    pub ex_app_window: bool,
    /// Disembunyikan DWM (mis. aplikasi UWP yang ditangguhkan atau di desktop virtual lain).
    pub cloaked: bool,
    pub title: String,
    pub class: String,
    /// Jendela milik proses Mashell sendiri (bar, launcher, dock).
    pub own_process: bool,
}

/// Kelas jendela milik shell Windows yang tidak boleh muncul sebagai aplikasi.
const SHELL_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// Aturan dari ARCHITECTURE.md: terlihat, tidak punya owner (kecuali `WS_EX_APPWINDOW`),
/// bukan tool window (kecuali `WS_EX_APPWINDOW`), tidak cloaked, punya judul, bukan milik kita
/// dan bukan jendela shell.
pub fn is_app_window(i: &WinInfo) -> bool {
    if !i.visible || i.cloaked || i.own_process || i.title.trim().is_empty() {
        return false;
    }
    if SHELL_CLASSES.contains(&i.class.as_str()) {
        return false;
    }
    if i.ex_app_window {
        return true;
    }
    !i.has_owner && !i.ex_tool_window
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

fn normalize(path: &str) -> String {
    path.replace('/', "\\").to_ascii_lowercase()
}

/// Apakah jendela dari program `exe_path` (path penuh) cocok dengan target pin.
/// Target tanpa direktori (mis. `explorer.exe`) dicocokkan lewat nama file saja.
/// Target dengan path penuh dicocokkan lewat path penuh. Tidak peka huruf besar/kecil.
pub fn pin_matches(pin_target: &str, exe_path: &str) -> bool {
    let target = pin_target.trim().trim_matches('"');
    if target.is_empty() || exe_path.is_empty() {
        return false;
    }
    if target.contains(['\\', '/']) {
        normalize(target) == normalize(exe_path)
    } else {
        file_name(target).eq_ignore_ascii_case(file_name(exe_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal() -> WinInfo {
        WinInfo {
            visible: true,
            title: "Dokumen - Notepad".into(),
            class: "Notepad".into(),
            ..WinInfo::default()
        }
    }

    #[test]
    fn jendela_biasa_lolos() {
        assert!(is_app_window(&normal()));
    }

    #[test]
    fn tersembunyi_cloaked_atau_tanpa_judul_ditolak() {
        let mut i = normal();
        i.visible = false;
        assert!(!is_app_window(&i));
        let mut i = normal();
        i.cloaked = true;
        assert!(!is_app_window(&i));
        let mut i = normal();
        i.title = "   ".into();
        assert!(!is_app_window(&i));
    }

    #[test]
    fn owner_dan_tool_window_ditolak_kecuali_appwindow() {
        let mut i = normal();
        i.has_owner = true;
        assert!(!is_app_window(&i));
        i.ex_app_window = true;
        assert!(is_app_window(&i));
        let mut i = normal();
        i.ex_tool_window = true;
        assert!(!is_app_window(&i));
    }

    #[test]
    fn milik_sendiri_dan_shell_ditolak() {
        let mut i = normal();
        i.own_process = true;
        assert!(!is_app_window(&i));
        for c in SHELL_CLASSES {
            let mut i = normal();
            i.class = c.into();
            i.ex_app_window = true; // tetap ditolak
            assert!(!is_app_window(&i), "{c}");
        }
    }

    #[test]
    fn pin_dengan_nama_file_cocok_tanpa_peduli_folder_dan_huruf() {
        assert!(pin_matches("explorer.exe", r"C:\Windows\Explorer.EXE"));
        assert!(pin_matches(
            "Notepad.exe",
            "c:/windows/system32/notepad.exe"
        ));
        assert!(!pin_matches("cmd.exe", r"C:\Windows\explorer.exe"));
    }

    #[test]
    fn pin_dengan_path_penuh_harus_sama_persis() {
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        assert!(pin_matches(chrome, &chrome.to_ascii_uppercase()));
        assert!(pin_matches(&format!("\"{chrome}\""), chrome));
        assert!(!pin_matches(chrome, r"D:\portable\chrome.exe"));
    }

    #[test]
    fn masukan_kosong_tidak_cocok() {
        assert!(!pin_matches("", "a.exe"));
        assert!(!pin_matches("a.exe", ""));
    }
}

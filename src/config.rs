//! Membaca `%APPDATA%\Mashell\config.toml`. Untuk sekarang hanya daftar pin dock.
//!
//! Parser ditulis sendiri untuk subset TOML yang kecil (tabel `[[pin]]` dengan kunci string),
//! supaya tidak menambah dependensi. Kalau format config bertambah rumit, pertimbangkan crate `toml`.
//!
//! Contoh:
//!
//! ```toml
//! [[pin]]
//! name = "File Explorer"
//! target = "explorer.exe"
//!
//! [[pin]]
//! name = "Chrome"
//! target = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"
//! ```

// Dipakai oleh dock pada potongan berikutnya.
#![allow(dead_code)]

use std::path::PathBuf;

/// Satu aplikasi yang di-pin di dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// Nama tampilan (tooltip dan log).
    pub name: String,
    /// Path exe atau perintah yang bisa dibuka ShellExecute (mis. `explorer.exe`).
    pub target: String,
}

/// Pin bawaan bila config tidak ada atau tidak valid. Hanya program bawaan Windows 10.
pub fn default_pins() -> Vec<Pin> {
    vec![
        Pin {
            name: "File Explorer".into(),
            target: "explorer.exe".into(),
        },
        Pin {
            name: "Command Prompt".into(),
            target: "cmd.exe".into(),
        },
        Pin {
            name: "Notepad".into(),
            target: "notepad.exe".into(),
        },
    ]
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Mashell").join("config.toml"))
}

/// Baca daftar pin. Mengembalikan pin bawaan bila file tidak ada, tidak terbaca,
/// atau tidak berisi satu pin pun yang valid. Baris yang salah dilewati dan dicatat ke log.
pub fn load_pins() -> Vec<Pin> {
    let Some(path) = config_path() else {
        return default_pins();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return default_pins();
    };
    let (pins, problems) = parse_pins(&text);
    for p in &problems {
        crate::log::warn(&format!("config.toml: {p}"));
    }
    if pins.is_empty() {
        default_pins()
    } else {
        pins
    }
}

/// Apakah cek pembaruan aktif (D35). Bawaan aktif; matikan dengan `check_updates = false` di bagian
/// paling atas `config.toml` (sebelum tabel `[[pin]]` pertama).
pub fn load_check_updates() -> bool {
    let Some(path) = config_path() else {
        return true;
    };
    std::fs::read_to_string(path)
        .map(|t| parse_check_updates(&t))
        .unwrap_or(true)
}

pub fn parse_check_updates(text: &str) -> bool {
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            break; // kunci di bawah tabel bukan milik tingkat atas
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "check_updates" {
            let value = value.split('#').next().unwrap_or("").trim();
            return value != "false";
        }
    }
    true
}

/// Urai teks config. Mengembalikan pin yang valid dan daftar masalah (satu string per masalah).
pub fn parse_pins(text: &str) -> (Vec<Pin>, Vec<String>) {
    let mut pins = Vec::new();
    let mut problems = Vec::new();
    // Pin yang sedang dibaca: (nama, target, nomor baris awal).
    let mut cur: Option<(Option<String>, Option<String>, usize)> = None;

    fn finish(
        cur: &mut Option<(Option<String>, Option<String>, usize)>,
        pins: &mut Vec<Pin>,
        problems: &mut Vec<String>,
    ) {
        if let Some((name, target, line)) = cur.take() {
            match (name, target) {
                (name, Some(target)) if !target.is_empty() => {
                    // Pin tanpa nama memakai target sebagai nama.
                    let name = name
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| target.clone());
                    pins.push(Pin { name, target });
                }
                _ => problems.push(format!("pin di baris {line} tidak punya `target`")),
            }
        }
    }

    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[pin]]" {
            finish(&mut cur, &mut pins, &mut problems);
            cur = Some((None, None, line_no));
            continue;
        }
        if line.starts_with('[') {
            // Tabel lain: belum dikenal, abaikan isinya sampai tabel pin berikutnya.
            finish(&mut cur, &mut pins, &mut problems);
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            problems.push(format!("baris {line_no} bukan `kunci = nilai`"));
            continue;
        };
        let Some(entry) = cur.as_mut() else { continue };
        let key = key.trim();
        let Some(value) = parse_string(value.trim()) else {
            problems.push(format!("baris {line_no}: nilai `{key}` harus string"));
            continue;
        };
        match key {
            "name" => entry.0 = Some(value),
            "target" => entry.1 = Some(value),
            _ => {} // kunci lain diabaikan agar config baru tetap terbaca versi lama
        }
    }
    finish(&mut cur, &mut pins, &mut problems);

    (pins, problems)
}

/// String TOML dasar `"..."` (escape `\\`, `\"`, `\n`, `\t`) atau literal `'...'`.
/// Komentar setelah nilai (`# ...`) diabaikan.
fn parse_string(v: &str) -> Option<String> {
    let mut chars = v.chars();
    match chars.next()? {
        '\'' => {
            let rest = &v[1..];
            let end = rest.find('\'')?;
            Some(rest[..end].to_string())
        }
        '"' => {
            let mut out = String::new();
            let mut escaped = false;
            for c in chars {
                if escaped {
                    out.push(match c {
                        'n' => '\n',
                        't' => '\t',
                        other => other, // termasuk `\\` dan `\"`
                    });
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    return Some(out);
                } else {
                    out.push(c);
                }
            }
            None // tanda kutip penutup tidak ada
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn check_updates_bawaan_aktif_dan_bisa_dimatikan() {
        use super::parse_check_updates as p;
        assert!(p(""));
        assert!(p("check_updates = true"));
        assert!(!p(
            "# komentar\ncheck_updates = false # matikan\n[[pin]]\ntarget = \"a\""
        ));
        // Di bawah tabel tidak dihitung.
        assert!(p("[[pin]]\ncheck_updates = false"));
    }

    use super::*;

    #[test]
    fn membaca_dua_pin() {
        let t = r#"
# komentar
[[pin]]
name = "File Explorer"
target = "explorer.exe"

[[pin]]
name = 'Chrome'
target = "C:\\Program Files\\Google\\chrome.exe"  # path
"#;
        let (pins, problems) = parse_pins(t);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].target, "explorer.exe");
        assert_eq!(pins[1].name, "Chrome");
        assert_eq!(pins[1].target, r"C:\Program Files\Google\chrome.exe");
    }

    #[test]
    fn pin_tanpa_target_dilewati_dan_dilaporkan() {
        let (pins, problems) = parse_pins("[[pin]]\nname = \"X\"\n");
        assert!(pins.is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn nama_kosong_memakai_target() {
        let (pins, problems) = parse_pins("[[pin]]\ntarget = \"a.exe\"\n");
        assert!(problems.is_empty());
        assert_eq!(pins[0].name, "a.exe");
    }

    #[test]
    fn nilai_bukan_string_dilaporkan() {
        let (pins, problems) = parse_pins("[[pin]]\nname = 5\ntarget = \"a.exe\"\n");
        assert_eq!(pins.len(), 1);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn kunci_tak_dikenal_dan_tabel_lain_diabaikan() {
        let t = "[tema]\nwarna = \"x\"\n[[pin]]\nname = \"A\"\ntarget = \"a.exe\"\nikon = \"z\"\n";
        let (pins, problems) = parse_pins(t);
        assert!(problems.is_empty());
        assert_eq!(pins.len(), 1);
    }

    #[test]
    fn kutip_tak_tertutup_ditolak() {
        assert_eq!(parse_string("\"abc"), None);
    }
}

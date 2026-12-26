//! Pembaruan otomatis (D35, menggantikan D28 yang hanya memberi tahu): cek rilis terbaru di GitHub,
//! unduh `mashell.exe`, cocokkan SHA-256 dari berkas `.sha256` rilis yang sama, simpan sebagai
//! pembaruan tertunda, lalu tukar saat Mashell dimulai berikutnya (atau saat pil "Update" di bar diklik).
//!
//! Jaringan dikerjakan `curl.exe` bawaan Windows 10 (System32) di proses terpisah tanpa jendela, jadi
//! tidak ada dependensi baru dan tidak ada kode Win32 baru di sini. Semua unduhan lewat HTTPS ke github.com.
//! Catatan: SHA-256 melindungi dari unduhan rusak, bukan dari rilis yang dipalsukan di GitHub.
//!
//! Berkas di `%LOCALAPPDATA%\Mashell\update\`: `mashell-new.exe` (hasil unduhan terverifikasi) dan
//! `pending.txt` (baris 1 = versi, baris 2 = SHA-256). Windows boleh mengganti nama exe yang sedang
//! berjalan, tapi tidak menimpa atau menghapusnya, jadi exe lama diganti nama `mashell.exe.old` dulu.

use crate::log;
use crate::win;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const LATEST_URL: &str = "https://github.com/bimofakot/Mashell/releases/latest";
const DOWNLOAD_BASE: &str = "https://github.com/bimofakot/Mashell/releases/download";
/// Batas ukuran unduhan (byte). Exe Mashell hanya beberapa MB.
const MAX_BYTES: u64 = 100 * 1024 * 1024;
/// Di bawah ini bukan exe Mashell yang wajar.
const MIN_BYTES: u64 = 512 * 1024;

static RESTART_AFTER_EXIT: AtomicBool = AtomicBool::new(false);

// ---------- Logika murni (dites di Linux) ----------

/// `v1.2.3` atau `1.2.3` menjadi (1, 2, 3). Versi berakhiran (`-rc.1`) ditolak: hanya rilis stabil yang ditawarkan.
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let mut it = s.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    let c = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

/// Versi dari alamat akhir pengalihan `.../releases/tag/v0.1.2` (versi tanpa `v`), atau `None`.
pub fn version_from_url(url: &str) -> Option<String> {
    let tag = url.trim().rsplit_once("/tag/")?.1;
    let tag = tag.split(['?', '#', '/']).next()?;
    parse_version(tag)?;
    Some(tag.trim_start_matches('v').to_owned())
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    match (parse_version(remote), parse_version(local)) {
        (Some(r), Some(l)) => r > l,
        _ => false,
    }
}

/// Ambil SHA-256 (huruf kecil) dari isi `mashell.exe.sha256` berformat `<hash>  mashell.exe`.
pub fn parse_sha256_file(text: &str) -> Option<String> {
    let h = text.split_whitespace().next()?.to_ascii_lowercase();
    (h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(h)
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 sederhana (streaming), supaya tidak perlu dependensi baru.
pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0; 64],
            buf_len: 0,
            total: 0,
        }
    }

    fn block(&mut self, b: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (i, c) in b.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b_, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b_) ^ (a & c) ^ (b_ & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b_;
            b_ = a;
            a = t1.wrapping_add(t2);
        }
        for (s, v) in self.state.iter_mut().zip([a, b_, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total += data.len() as u64;
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len < 64 {
                return;
            }
            let b = self.buf;
            self.block(&b);
            self.buf_len = 0;
        }
        let mut chunks = data.chunks_exact(64);
        for c in &mut chunks {
            let mut b = [0u8; 64];
            b.copy_from_slice(c);
            self.block(&b);
        }
        let rest = chunks.remainder();
        self.buf[..rest.len()].copy_from_slice(rest);
        self.buf_len = rest.len();
    }

    pub fn finish_hex(mut self) -> String {
        let bits = self.total * 8;
        let mut pad = vec![0x80u8];
        let len_mod = (self.buf_len + 1) % 64;
        let zeros = if len_mod <= 56 {
            56 - len_mod
        } else {
            120 - len_mod
        };
        pad.extend(std::iter::repeat_n(0u8, zeros));
        pad.extend_from_slice(&bits.to_be_bytes());
        self.update(&pad);
        self.state.iter().map(|v| format!("{v:08x}")).collect()
    }
}

/// SHA-256 isi berkas (huruf kecil heksadesimal), dibaca bertahap.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    use io::Read;
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finish_hex())
}

/// Tukar `current` dengan `new_file`: salin berkas baru ke samping exe (satu volume), ganti nama exe lama
/// menjadi `<nama>.old`, lalu ganti nama salinan baru menjadi exe. Bila gagal di tengah, exe lama dikembalikan.
pub fn swap_in(current: &Path, new_file: &Path) -> io::Result<()> {
    let name = current
        .file_name()
        .ok_or_else(|| io::Error::other("nama exe tidak ada"))?
        .to_string_lossy()
        .into_owned();
    let staged = current.with_file_name(format!("{name}.new"));
    let old = current.with_file_name(format!("{name}.old"));
    let _ = fs::remove_file(&staged);
    let _ = fs::remove_file(&old);
    fs::copy(new_file, &staged)?;
    if let Err(e) = fs::rename(current, &old) {
        let _ = fs::remove_file(&staged);
        return Err(e);
    }
    if let Err(e) = fs::rename(&staged, current) {
        let _ = fs::rename(&old, current);
        let _ = fs::remove_file(&staged);
        return Err(e);
    }
    Ok(())
}

// ---------- Berkas dan jaringan ----------

fn update_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("Mashell")
        .join("update");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn curl_path() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    format!(r"{root}\System32\curl.exe")
}

/// Jalankan curl dengan opsi aman (hanya HTTPS, termasuk saat dialihkan). `Ok(stdout)` bila sukses.
fn curl(extra: &[&str], url: &str) -> Result<String, String> {
    let mut args = vec![
        "-sSL",
        "--proto",
        "=https",
        "--tlsv1.2",
        "--max-time",
        "300",
    ];
    args.extend_from_slice(extra);
    args.push(url);
    match win::shell::run_hidden(&curl_path(), &args) {
        Some((true, out)) => Ok(out),
        Some((false, _)) => Err(format!("curl gagal untuk {url}")),
        None => Err("curl.exe tidak bisa dijalankan".into()),
    }
}

fn read_pending() -> Option<(String, String, PathBuf)> {
    let dir = update_dir()?;
    let text = fs::read_to_string(dir.join("pending.txt")).ok()?;
    let mut lines = text.lines();
    let version = lines.next()?.trim().to_owned();
    let sha = lines.next()?.trim().to_owned();
    let exe = dir.join("mashell-new.exe");
    exe.is_file().then_some((version, sha, exe))
}

fn clear_pending() {
    if let Some(dir) = update_dir() {
        for f in [
            "pending.txt",
            "mashell-new.exe",
            "mashell-new.exe.part",
            "mashell.exe.sha256",
        ] {
            let _ = fs::remove_file(dir.join(f));
        }
    }
}

/// Cek rilis terbaru. `Ok(Some(versi))` bila ada pembaruan terverifikasi yang siap ditukar.
pub fn check_and_download() -> Result<Option<String>, String> {
    let local = env!("CARGO_PKG_VERSION");
    if let Some((v, _, _)) = read_pending()
        && is_newer(&v, local)
    {
        return Ok(Some(v));
    }
    let dir = update_dir().ok_or("folder update tidak bisa dibuat")?;
    let final_url = curl(&["-o", "NUL", "-w", "%{url_effective}"], LATEST_URL)?;
    let Some(remote) = version_from_url(&final_url) else {
        return Ok(None); // belum ada rilis stabil
    };
    if !is_newer(&remote, local) {
        return Ok(None);
    }
    log::info(&format!(
        "versi baru {remote} tersedia (sekarang {local}), mengunduh"
    ));

    let exe_part = dir.join("mashell-new.exe.part");
    let sha_file = dir.join("mashell.exe.sha256");
    let max = MAX_BYTES.to_string();
    let _ = fs::remove_file(&exe_part);
    curl(
        &[
            "-f",
            "--max-filesize",
            &max,
            "-o",
            &exe_part.to_string_lossy(),
        ],
        &format!("{DOWNLOAD_BASE}/v{remote}/mashell.exe"),
    )?;
    curl(
        &[
            "-f",
            "--max-filesize",
            "4096",
            "-o",
            &sha_file.to_string_lossy(),
        ],
        &format!("{DOWNLOAD_BASE}/v{remote}/mashell.exe.sha256"),
    )?;

    let expected = parse_sha256_file(&fs::read_to_string(&sha_file).map_err(|e| e.to_string())?)
        .ok_or("isi berkas .sha256 tidak valid")?;
    let size = fs::metadata(&exe_part).map_err(|e| e.to_string())?.len();
    if !(MIN_BYTES..=MAX_BYTES).contains(&size) {
        let _ = fs::remove_file(&exe_part);
        return Err(format!("ukuran unduhan tidak wajar: {size} byte"));
    }
    let actual = sha256_file(&exe_part).map_err(|e| e.to_string())?;
    if actual != expected {
        let _ = fs::remove_file(&exe_part);
        return Err(format!(
            "SHA-256 tidak cocok (diharapkan {expected}, didapat {actual})"
        ));
    }
    let mut magic = [0u8; 2];
    {
        use io::Read;
        fs::File::open(&exe_part)
            .and_then(|mut f| f.read_exact(&mut magic))
            .map_err(|e| e.to_string())?;
    }
    if &magic != b"MZ" {
        let _ = fs::remove_file(&exe_part);
        return Err("unduhan bukan berkas exe".into());
    }
    let ready = dir.join("mashell-new.exe");
    let _ = fs::remove_file(&ready);
    fs::rename(&exe_part, &ready).map_err(|e| e.to_string())?;
    let meta_tmp = dir.join("pending.tmp");
    fs::write(&meta_tmp, format!("{remote}\n{expected}\n")).map_err(|e| e.to_string())?;
    fs::rename(&meta_tmp, dir.join("pending.txt")).map_err(|e| e.to_string())?;
    log::info(&format!(
        "pembaruan {remote} terunduh dan terverifikasi, ditukar saat start berikutnya"
    ));
    Ok(Some(remote))
}

/// Jalankan cek di thread latar: sekali ~15 detik setelah start, lalu sehari sekali. Berhenti setelah
/// ada pembaruan siap. `on_ready` dipanggil di thread latar dengan nomor versinya.
pub fn start_background(on_ready: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(15));
        loop {
            match check_and_download() {
                Ok(Some(v)) => {
                    on_ready(v);
                    return;
                }
                Ok(None) => log::info("cek pembaruan: sudah versi terbaru"),
                Err(e) => log::warn(&format!("cek pembaruan gagal: {e}")),
            }
            std::thread::sleep(Duration::from_secs(24 * 3600));
        }
    });
}

/// Panggil paling awal saat start. Hapus sisa `.old`, lalu tukar pembaruan tertunda bila ada dan
/// jalankan exe baru. `true` bila exe baru sudah dijalankan dan proses ini harus langsung keluar.
pub fn apply_pending_and_relaunch() -> bool {
    let Ok(current) = std::env::current_exe() else {
        return false;
    };
    if let Some(name) = current.file_name() {
        let _ = fs::remove_file(current.with_file_name(format!("{}.old", name.to_string_lossy())));
    }
    let Some((version, sha, new_exe)) = read_pending() else {
        return false;
    };
    if !is_newer(&version, env!("CARGO_PKG_VERSION")) {
        clear_pending();
        return false;
    }
    if sha256_file(&new_exe).ok().as_deref() != Some(sha.as_str()) {
        log::warn("pembaruan tertunda rusak (SHA-256 berubah), dibuang");
        clear_pending();
        return false;
    }
    if let Err(e) = swap_in(&current, &new_exe) {
        log::warn(&format!("gagal menukar exe ke versi {version}: {e}"));
        return false;
    }
    clear_pending();
    log::info(&format!(
        "exe ditukar ke versi {version}, menjalankan ulang"
    ));
    std::process::Command::new(&current).spawn().is_ok()
}

/// Dari pil "Update" di bar: minta keluar, lalu `relaunch_if_requested` menjalankan versi baru.
pub fn request_restart() {
    RESTART_AFTER_EXIT.store(true, Ordering::SeqCst);
}

/// Panggil setelah event loop selesai dan appbar dilepas.
pub fn relaunch_if_requested() {
    if RESTART_AFTER_EXIT.load(Ordering::SeqCst) && !apply_pending_and_relaunch() {
        log::warn("mulai ulang diminta tapi tidak ada pembaruan yang bisa ditukar");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(data: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(data);
        h.finish_hex()
    }

    #[test]
    fn sha256_vektor_baku() {
        assert_eq!(
            hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let d: Vec<u8> = (0..=255u8).cycle().take(1280).collect();
        assert_eq!(
            hex(&d),
            "d414b085826eb06778483ba35564dc849e643359f69ed9747878ba6e54985bed"
        );
        assert_eq!(
            hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn sha256_bertahap_sama_dengan_sekaligus() {
        let d: Vec<u8> = (0..=255u8).cycle().take(1280).collect();
        let mut h = Sha256::new();
        for part in d.chunks(37) {
            h.update(part);
        }
        assert_eq!(h.finish_hex(), hex(&d));
    }

    #[test]
    fn versi_dibaca_dan_dibandingkan() {
        assert_eq!(parse_version("v0.1.12"), Some((0, 1, 12)));
        assert_eq!(parse_version("1.0.0-rc.1"), None);
        assert_eq!(parse_version("1.0"), None);
        assert!(is_newer("0.1.2", "0.1.1"));
        assert!(is_newer("0.2.0", "0.1.12"));
        assert!(!is_newer("0.1.1", "0.1.1"));
        assert!(!is_newer("0.1.0", "0.1.1"));
        assert!(!is_newer("bukan", "0.1.1"));
    }

    #[test]
    fn versi_dari_alamat_pengalihan() {
        let base = "https://github.com/bimofakot/Mashell/releases";
        assert_eq!(
            version_from_url(&format!("{base}/tag/v0.1.2")),
            Some("0.1.2".into())
        );
        assert_eq!(
            version_from_url(&format!("{base}/tag/v0.1.2?x=1\n")),
            Some("0.1.2".into())
        );
        assert_eq!(version_from_url(base), None);
        assert_eq!(version_from_url(&format!("{base}/tag/v1.0.0-rc.1")), None);
    }

    #[test]
    fn berkas_sha256_dibaca() {
        let h = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(
            parse_sha256_file(&format!("{}  mashell.exe\n", h.to_uppercase())),
            Some(h.into())
        );
        assert_eq!(parse_sha256_file("pendek  x"), None);
        assert_eq!(parse_sha256_file(""), None);
    }

    #[test]
    fn tukar_exe_menyisakan_old_dan_bisa_diulang() {
        let dir = std::env::temp_dir().join(format!("mashell-swap-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cur = dir.join("mashell.exe");
        let new = dir.join("baru.bin");
        fs::write(&cur, b"lama").unwrap();
        fs::write(&new, b"baru").unwrap();
        swap_in(&cur, &new).unwrap();
        assert_eq!(fs::read(&cur).unwrap(), b"baru");
        assert_eq!(fs::read(dir.join("mashell.exe.old")).unwrap(), b"lama");
        assert!(!dir.join("mashell.exe.new").exists());
        // Berkas baru tidak ada: exe tidak boleh rusak.
        assert!(swap_in(&cur, &dir.join("tidak-ada")).is_err());
        assert_eq!(fs::read(&cur).unwrap(), b"baru");
        let _ = fs::remove_dir_all(dir);
    }
}

//! Cache daftar aplikasi + ikon di disk, supaya proses utama tidak perlu memuat
//! ekstensi shell (yang menambah puluhan MB RAM). Pemindaian dilakukan proses anak
//! (`mashell --build-cache`) yang langsung keluar setelah menulis cache.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

const MAGIC: &[u8; 5] = b"LSAC1";

/// Data mentah satu aplikasi. Aman dikirim antar thread; diubah jadi gambar Slint di UI thread.
pub struct AppRaw {
    pub name: String,
    /// Path file .lnk, dibuka lewat ShellExecute.
    pub path: String,
    pub width: u32,
    pub height: u32,
    /// RGBA premultiplied, urutan byte R, G, B, A. Kosong bila ikon gagal diambil.
    pub rgba: Vec<u8>,
}

fn cache_file(name: &str) -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("Mashell");
    fs::create_dir_all(&dir).ok()?;
    Some(dir.join(name))
}

pub fn cache_path() -> Option<PathBuf> {
    cache_file("apps.cache")
}

/// Cache ikon pin dock (D34). Formatnya sama dengan `apps.cache`: `name` = nama pin,
/// `path` = target pin, satu entri per pin sesuai urutan config (ikon kosong bila gagal diambil).
pub fn pins_cache_path() -> Option<PathBuf> {
    cache_file("pins.cache")
}

/// Cache belum ada atau lebih tua dari `max_age`.
pub fn is_stale(max_age: Duration) -> bool {
    let Some(p) = cache_path() else { return true };
    match fs::metadata(p).and_then(|m| m.modified()) {
        Ok(t) => t.elapsed().map(|e| e > max_age).unwrap_or(true),
        Err(_) => true,
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    let len = b.len().min(u16::MAX as usize);
    out.extend_from_slice(&(len as u16).to_le_bytes());
    out.extend_from_slice(&b[..len]);
}

pub fn write(apps: &[AppRaw]) -> io::Result<()> {
    write_to(cache_path(), apps)
}

pub fn write_pins(pins: &[AppRaw]) -> io::Result<()> {
    write_to(pins_cache_path(), pins)
}

fn write_to(path: Option<PathBuf>, apps: &[AppRaw]) -> io::Result<()> {
    let path = path.ok_or_else(|| io::Error::other("LOCALAPPDATA tidak ada"))?;
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(apps.len() as u32).to_le_bytes());
    for a in apps {
        put_str(&mut out, &a.name);
        put_str(&mut out, &a.path);
        out.extend_from_slice(&a.width.to_le_bytes());
        out.extend_from_slice(&a.height.to_le_bytes());
        out.extend_from_slice(&a.rgba);
    }
    // Tulis ke file sementara lalu ganti nama, supaya pembaca tidak melihat file setengah jadi.
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, out)?;
    fs::rename(tmp, path)
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let s = self.data.get(self.pos..end)?;
        self.pos = end;
        Some(s)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn string(&mut self) -> Option<String> {
        let n = usize::from(self.u16()?);
        Some(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

fn parse(data: &[u8]) -> Option<Vec<AppRaw>> {
    let mut c = Cursor { data, pos: 0 };
    if c.take(MAGIC.len())? != MAGIC {
        return None;
    }
    let count = c.u32()? as usize;
    let mut apps = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let name = c.string()?;
        let path = c.string()?;
        let width = c.u32()?;
        let height = c.u32()?;
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let rgba = c.take(len)?.to_vec();
        apps.push(AppRaw {
            name,
            path,
            width,
            height,
            rgba,
        });
    }
    Some(apps)
}

/// Baca cache. Daftar kosong bila belum ada atau rusak.
pub fn read() -> Vec<AppRaw> {
    read_from(cache_path())
}

/// Baca `pins.cache`. Daftar kosong bila belum ada atau rusak.
pub fn read_pins() -> Vec<AppRaw> {
    read_from(pins_cache_path())
}

fn read_from(path: Option<PathBuf>) -> Vec<AppRaw> {
    let Some(path) = path else {
        return Vec::new();
    };
    fs::read(path)
        .ok()
        .and_then(|d| parse(&d))
        .unwrap_or_default()
}

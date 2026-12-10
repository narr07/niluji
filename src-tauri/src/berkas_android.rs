//! File pilihan pengguna di Android (NILUJI Server untuk HP dan IFP).
//!
//! Pemilih file Android tidak memberi path biasa, melainkan alamat `content://` (folder Download,
//! Google Drive, flashdisk, dsb.) yang tidak bisa dibuka dengan `std::fs`. Modul ini menjembatani:
//! file dari pemilih disalin ke folder sementara aplikasi, lalu diproses oleh perintah yang sama
//! dengan desktop (Pindah Laptop, Cadangan). Saat menyimpan, file dibuat dulu di folder sementara,
//! lalu disalin ke alamat yang dipilih pengguna.
//!
//! Penyalinan ke luar hanya boleh dari folder sementara ini, jadi perintah ini tidak bisa dipakai
//! untuk mengirim file lain milik aplikasi (mis. basis data) ke luar tanpa lewat alur resmi.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tauri::{AppHandle, Manager, Runtime, Url};
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

const SUBFOLDER: &str = "berkas";
// File sementara yang lebih tua dari ini dihapus saat perintah berikutnya dipanggil.
const UMUR_MAKS: Duration = Duration::from_secs(24 * 3600);

fn folder<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
	let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join(SUBFOLDER);
	fs::create_dir_all(&dir).map_err(|e| format!("Folder sementara tidak bisa dibuat: {e}"))?;
	bersihkan_lama(&dir);
	Ok(dir)
}

fn bersihkan_lama(dir: &Path) {
	let Ok(isi) = fs::read_dir(dir) else { return };
	let batas = SystemTime::now() - UMUR_MAKS;
	for e in isi.flatten() {
		if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < batas) {
			let _ = fs::remove_file(e.path());
		}
	}
}

/// Nama file aman: hanya bagian nama (tanpa folder), huruf/angka/titik/strip/garis bawah/spasi.
pub fn nama_aman(nama: &str) -> String {
	let dasar = Path::new(nama).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
	let bersih: String = dasar.chars().filter(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ')).collect();
	let bersih = bersih.trim_start_matches('.').trim().to_string();
	if bersih.is_empty() { "berkas".to_string() } else { bersih }
}

fn uri(alamat: &str) -> Result<Url, String> {
	let url = Url::parse(alamat).map_err(|_| "Alamat file tidak dikenali.".to_string())?;
	if url.scheme() != "content" {
		return Err("Alamat file harus berasal dari pemilih file Android.".to_string());
	}
	Ok(url)
}

/// Path di folder sementara untuk file yang akan dibuat (mis. file pindahan), sebelum disalin ke
/// alamat pilihan pengguna dengan [`salin_ke_uri`].
pub fn path_sementara<R: Runtime>(app: &AppHandle<R>, nama: &str) -> Result<PathBuf, String> {
	Ok(folder(app)?.join(nama_aman(nama)))
}

/// Salin file dari alamat `content://` pilihan pengguna ke folder sementara; mengembalikan path-nya.
pub fn salin_dari_uri<R: Runtime>(app: &AppHandle<R>, alamat: &str, nama: &str) -> Result<PathBuf, String> {
	let url = uri(alamat)?;
	let tujuan = folder(app)?.join(format!(
		"masuk-{}-{}",
		SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0),
		nama_aman(nama)
	));
	let mut sumber = app
		.fs()
		.open(FilePath::Url(url), OpenOptions::new().read(true).clone())
		.map_err(|e| format!("File tidak bisa dibuka: {e}"))?;
	let mut keluar = fs::File::create(&tujuan).map_err(|e| format!("File sementara tidak bisa dibuat: {e}"))?;
	io::copy(&mut sumber, &mut keluar).map_err(|e| format!("File gagal dibaca: {e}"))?;
	Ok(tujuan)
}

/// Salin file dari folder sementara ke alamat `content://` pilihan pengguna, lalu hapus file sementara.
pub fn salin_ke_uri<R: Runtime>(app: &AppHandle<R>, path: &Path, alamat: &str) -> Result<(), String> {
	let url = uri(alamat)?;
	let dir = folder(app)?;
	let asal = path.canonicalize().map_err(|_| "File yang akan disimpan tidak ditemukan.".to_string())?;
	let dir = dir.canonicalize().map_err(|e| e.to_string())?;
	if !asal.starts_with(&dir) {
		return Err("Hanya file yang baru dibuat aplikasi yang bisa disimpan ke luar.".to_string());
	}
	let mut sumber = fs::File::open(&asal).map_err(|e| format!("File tidak bisa dibuka: {e}"))?;
	let mut keluar = app
		.fs()
		.open(FilePath::Url(url), OpenOptions::new().write(true).truncate(true).clone())
		.map_err(|e| format!("Tempat simpan tidak bisa ditulis: {e}"))?;
	io::copy(&mut sumber, &mut keluar).map_err(|e| format!("File gagal disimpan: {e}"))?;
	keluar.sync_all().ok();
	let _ = fs::remove_file(&asal);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::nama_aman;

	#[test]
	fn nama_file_tidak_bisa_keluar_folder() {
		assert_eq!(nama_aman("../../data/niluji.db"), "niluji.db");
		assert_eq!(nama_aman("/sdcard/x/NILUJI 2026-12-09.niluji"), "NILUJI 2026-12-09.niluji");
		assert_eq!(nama_aman(".."), "berkas");
		assert_eq!(nama_aman(".rahasia"), "rahasia");
		assert_eq!(nama_aman("a;b|c.niluji"), "abc.niluji");
	}
}

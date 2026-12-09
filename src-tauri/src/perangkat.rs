// Hal-hal yang berbeda antara NILUJI Desktop dan NILUJI Server untuk Android: info perangkat untuk
// Cek Kesiapan, dan (khusus Android) menyiapkan file frontend yang disajikan ke siswa di /cbt.

use serde::Serialize;
use std::path::Path;

// Batas yang sama dengan PRD: HP RAM 4 GB adalah perangkat acuan terendah, dan Mode Ringan aktif
// otomatis sampai RAM 5 GB. Sistem melaporkan RAM sedikit di bawah angka di kotak (HP "4 GB"
// biasanya terbaca ±3,6 GB), jadi batasnya diberi kelonggaran.
const RAM_MINIMUM_MB: u64 = 3_300;
const RAM_MODE_RINGAN_MB: u64 = 5_800;
const RUANG_MINIMUM_MB: u64 = 3_000;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InfoPerangkat {
	/// "android", "windows", "macos", atau "linux".
	pub platform: &'static str,
	pub ram_mb: Option<u64>,
	pub ruang_kosong_mb: Option<u64>,
	pub ram_cukup: bool,
	pub ruang_cukup: bool,
	pub mode_ringan_disarankan: bool
}

pub fn info(data_dir: &Path) -> InfoPerangkat {
	let platform = if cfg!(target_os = "android") {
		"android"
	} else if cfg!(windows) {
		"windows"
	} else if cfg!(target_os = "macos") {
		"macos"
	} else {
		"linux"
	};
	nilai(platform, ram_total_mb(), ruang_kosong_mb(data_dir))
}

fn nilai(platform: &'static str, ram_mb: Option<u64>, ruang_kosong_mb: Option<u64>) -> InfoPerangkat {
	InfoPerangkat {
		platform,
		ram_mb,
		ruang_kosong_mb,
		// Bila tidak bisa dibaca, jangan menakut-nakuti pengguna dengan peringatan palsu.
		ram_cukup: ram_mb.is_none_or(|r| r >= RAM_MINIMUM_MB),
		ruang_cukup: ruang_kosong_mb.is_none_or(|r| r >= RUANG_MINIMUM_MB),
		mode_ringan_disarankan: platform == "android" && ram_mb.is_some_and(|r| r <= RAM_MODE_RINGAN_MB)
	}
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn ram_total_mb() -> Option<u64> {
	let isi = std::fs::read_to_string("/proc/meminfo").ok()?;
	baca_memtotal(&isi)
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn ram_total_mb() -> Option<u64> {
	None
}

#[cfg_attr(not(any(test, target_os = "android", target_os = "linux")), allow(dead_code))]
fn baca_memtotal(meminfo: &str) -> Option<u64> {
	let baris = meminfo.lines().find(|l| l.starts_with("MemTotal:"))?;
	let kb: u64 = baris.split_whitespace().nth(1)?.parse().ok()?;
	Some(kb / 1024)
}

#[cfg(unix)]
fn ruang_kosong_mb(dir: &Path) -> Option<u64> {
	use std::ffi::CString;
	use std::os::unix::ffi::OsStrExt;
	let c = CString::new(dir.as_os_str().as_bytes()).ok()?;
	let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
	// SAFETY: `c` adalah string C yang valid dan `st` dimiliki fungsi ini.
	if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
		return None;
	}
	#[allow(clippy::unnecessary_cast)]
	Some((st.f_bavail as u64).saturating_mul(st.f_frsize as u64) / (1024 * 1024))
}

#[cfg(not(unix))]
fn ruang_kosong_mb(_dir: &Path) -> Option<u64> {
	None
}

// ---------------------------------------------------------------------------------------------
// Frontend untuk siswa (khusus Android)
// ---------------------------------------------------------------------------------------------

/// Di desktop, server ujian menyajikan /cbt dari salinan `dist` di folder resource. Di Android
/// folder resource ada di dalam APK dan tidak bisa dibaca sebagai folder biasa, jadi frontend yang
/// tertanam di aplikasi diekstrak ke folder data. Ekstraksi hanya diulang bila versi aplikasi
/// berganti, supaya membuka aplikasi tetap cepat.
#[cfg(target_os = "android")]
pub fn siapkan_web<R: tauri::Runtime>(app: &tauri::App<R>, data_dir: &Path) -> std::path::PathBuf {
	let tujuan = data_dir.join("web");
	let versi = app.package_info().version.to_string();
	let penanda = tujuan.join(".versi");
	if std::fs::read_to_string(&penanda).ok().as_deref() == Some(versi.as_str()) {
		return tujuan;
	}
	let berkas = app.asset_resolver().iter().map(|(k, v)| (k.into_owned(), v.into_owned())).collect::<Vec<_>>();
	if let Err(e) = ekstrak(&tujuan, berkas.iter().map(|(k, v)| (k.as_str(), v.as_slice())), dekompres) {
		eprintln!("Gagal menyiapkan halaman ujian siswa: {e}");
		return tujuan;
	}
	if let Err(e) = std::fs::write(&penanda, versi) {
		eprintln!("Gagal menulis penanda versi halaman ujian: {e}");
	}
	tujuan
}

#[cfg(target_os = "android")]
fn dekompres(isi: &[u8]) -> Result<Vec<u8>, String> {
	let mut keluar = Vec::with_capacity(isi.len() * 3);
	brotli::BrotliDecompress(&mut &isi[..], &mut keluar).map_err(|e| e.to_string())?;
	Ok(keluar)
}

/// Menulis setiap aset (`/index.html`, `/_nuxt/x.js`, ...) ke `tujuan`, ke folder sementara dulu
/// lalu ditukar, supaya server tidak pernah melihat folder yang setengah jadi.
#[cfg_attr(not(any(test, target_os = "android")), allow(dead_code))]
fn ekstrak<'a>(
	tujuan: &Path,
	berkas: impl Iterator<Item = (&'a str, &'a [u8])>,
	dekompres: impl Fn(&[u8]) -> Result<Vec<u8>, String>
) -> Result<usize, String> {
	let sementara = tujuan.with_extension("baru");
	let _ = std::fs::remove_dir_all(&sementara);
	let mut jumlah = 0;
	for (kunci, isi) in berkas {
		let relatif = kunci.trim_start_matches('/');
		if relatif.is_empty() || relatif.split('/').any(|b| b == ".." || b.is_empty()) {
			continue;
		}
		let jalur = sementara.join(relatif);
		if let Some(induk) = jalur.parent() {
			std::fs::create_dir_all(induk).map_err(|e| format!("{}: {e}", induk.display()))?;
		}
		let data = dekompres(isi).map_err(|e| format!("{relatif}: {e}"))?;
		std::fs::write(&jalur, data).map_err(|e| format!("{}: {e}", jalur.display()))?;
		jumlah += 1;
	}
	if !sementara.join("index.html").is_file() {
		let _ = std::fs::remove_dir_all(&sementara);
		return Err("index.html tidak ada di frontend aplikasi.".to_string());
	}
	let _ = std::fs::remove_dir_all(tujuan);
	std::fs::rename(&sementara, tujuan).map_err(|e| e.to_string())?;
	Ok(jumlah)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn memtotal_dibaca_dalam_mb() {
		let meminfo = "MemTotal:        3800000 kB\nMemFree:          120000 kB\n";
		assert_eq!(baca_memtotal(meminfo), Some(3710));
		assert_eq!(baca_memtotal("MemFree: 1 kB"), None);
	}

	#[test]
	fn hp_4gb_lolos_minimum_dan_memakai_mode_ringan() {
		// HP "4 GB" terbaca sekitar 3,6 GB oleh sistem.
		let hp = nilai("android", Some(3_650), Some(10_000));
		assert!(hp.ram_cukup && hp.ruang_cukup && hp.mode_ringan_disarankan);

		let hp_3gb = nilai("android", Some(2_800), Some(10_000));
		assert!(!hp_3gb.ram_cukup);

		let ifp = nilai("android", Some(15_600), Some(200_000));
		assert!(ifp.ram_cukup && !ifp.mode_ringan_disarankan);

		let laptop = nilai("windows", None, None);
		assert!(laptop.ram_cukup && laptop.ruang_cukup && !laptop.mode_ringan_disarankan);

		assert!(!nilai("android", Some(8_000), Some(1_000)).ruang_cukup);
	}

	#[test]
	fn ekstrak_menulis_aset_dan_menolak_jalur_aneh() {
		let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("niluji_web_{}_{nanos}", std::process::id()));
		let tujuan = dir.join("web");
		std::fs::create_dir_all(&tujuan).unwrap();
		std::fs::write(tujuan.join("lama.txt"), "sisa versi lama").unwrap();

		let berkas: Vec<(&str, &[u8])> = vec![
			("/index.html", b"<html></html>"),
			("/_nuxt/app.js", b"console.log(1)"),
			("/../keluar.txt", b"x"),
			("/a//b.txt", b"x")
		];
		let n = ekstrak(&tujuan, berkas.into_iter(), |b| Ok(b.to_vec())).unwrap();
		assert_eq!(n, 2);
		assert_eq!(std::fs::read_to_string(tujuan.join("index.html")).unwrap(), "<html></html>");
		assert!(tujuan.join("_nuxt/app.js").is_file());
		assert!(!tujuan.join("lama.txt").exists(), "versi lama diganti utuh");
		assert!(!dir.join("keluar.txt").exists());

		let tanpa_index: Vec<(&str, &[u8])> = vec![("/a.js", b"x")];
		assert!(ekstrak(&tujuan, tanpa_index.into_iter(), |b| Ok(b.to_vec())).is_err());
		assert!(tujuan.join("index.html").is_file(), "frontend lama tetap ada bila ekstraksi gagal");
		std::fs::remove_dir_all(&dir).unwrap();
	}
}

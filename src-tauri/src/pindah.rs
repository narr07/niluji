// Pindah laptop: satu file `.niluji` berisi seluruh data NILUJI laptop ini beserta gambar soalnya.
// Guru cukup menyimpannya ke flashdisk lewat jendela Simpan, tanpa mencari folder data aplikasi.
//
// File pindahan adalah salinan database biasa (Backup API SQLite, jadi tetap utuh walau ada ujian
// yang baru selesai) ditambah tabel `pindahan_gambar` berisi file gambar soal. Di laptop baru,
// file ini bisa digabungkan hasil ujiannya (gabung.rs) atau dipakai mengganti semua data (`pulihkan`).

use crate::backup;
use crate::db::{self, Db};
use crate::gabung::{self, IsiData, TABEL_GAMBAR};
use rusqlite::backup::Backup;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::{Component, Path};
use std::time::Duration;

const PAGES_PER_STEP: i32 = 2_000;
const EKSTENSI: &str = "niluji";
const GAMBAR: &[&str] = &["jpg", "jpeg", "png", "gif", "webp"];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePindahan {
	pub path: String,
	pub nama: String,
	pub ukuran: u64,
	pub gambar: usize,
	pub isi: IsiData
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HasilPulihkan {
	pub isi: IsiData,
	pub gambar: usize,
	pub cadangan: String
}

fn cek_tujuan(path: &str) -> Result<&Path, String> {
	let p = Path::new(path);
	if p.components().any(|c| matches!(c, Component::ParentDir)) {
		return Err("Lokasi file tidak diizinkan.".to_string());
	}
	if !p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(EKSTENSI)) {
		return Err("File pindahan harus berakhiran .niluji.".to_string());
	}
	Ok(p)
}

fn tanggal_hari_ini() -> String {
	// std tidak tahu zona waktu lokal; nama file memakai tanggal WIB (UTC+7), cukup untuk penanda.
	let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
	backup::date_stamp(secs + 7 * 3600)
}

fn nama_aman(s: &str) -> String {
	let bersih: String = s.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '.') { c } else { ' ' }).collect();
	bersih.split_whitespace().collect::<Vec<_>>().join(" ")
}

// Nama bawaan di jendela Simpan, mudah dikenali walau ekstensi file disembunyikan Windows.
pub fn nama_file(db: &Db) -> Result<String, String> {
	let sekolah: String = db.lock().unwrap().query_row("SELECT name FROM school WHERE id = 1", [], |r| r.get(0)).map_err(|e| e.to_string())?;
	let sekolah = nama_aman(&sekolah);
	let bagian = if sekolah.is_empty() || sekolah == "Nama Sekolah" { String::new() } else { format!(" - {sekolah}") };
	Ok(format!("NILUJI pindahan{bagian} - {}.{EKSTENSI}", tanggal_hari_ini()))
}

pub fn simpan(db: &Db, data_dir: &Path, uploads_dir: &Path, path: &str) -> Result<FilePindahan, String> {
	let tujuan = cek_tujuan(path)?;
	let aktif = backup::active_session_count(&db.lock().unwrap())?;
	if aktif > 0 {
		return Err(format!("Masih ada {aktif} siswa yang sedang ujian. Tunggu sampai semua selesai, lalu simpan lagi."));
	}
	// Cadangan biasa di laptop ini juga, sebagai pegangan kedua.
	backup::backup_now(db, data_dir)?;

	let sementara = tujuan.with_extension("niluji-sementara");
	let _ = std::fs::remove_file(&sementara);
	let hasil = (|| {
		backup::write_backup(db, &sementara)?;
		let conn = Connection::open(&sementara).map_err(|e| format!("Gagal membuka file pindahan: {e}"))?;
		conn.execute_batch(&format!("PRAGMA journal_mode = DELETE; CREATE TABLE IF NOT EXISTS {TABEL_GAMBAR} (nama TEXT PRIMARY KEY, isi BLOB NOT NULL);"))
			.map_err(|e| e.to_string())?;
		let mut gambar = 0;
		if uploads_dir.is_dir() {
			let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
			for entry in std::fs::read_dir(uploads_dir).map_err(|e| e.to_string())?.flatten() {
				let file = entry.path();
				let ok = file.is_file() && file.extension().and_then(|e| e.to_str()).is_some_and(|e| GAMBAR.contains(&e.to_ascii_lowercase().as_str()));
				if !ok {
					continue;
				}
				let isi = std::fs::read(&file).map_err(|e| format!("Gagal membaca gambar soal: {e}"))?;
				tx.execute(&format!("INSERT OR REPLACE INTO {TABEL_GAMBAR} (nama, isi) VALUES (?1, ?2)"), params![entry.file_name().to_string_lossy(), isi])
					.map_err(|e| e.to_string())?;
				gambar += 1;
			}
			tx.commit().map_err(|e| e.to_string())?;
		}
		let isi = gabung::isi_data(&conn)?;
		drop(conn);
		Ok::<_, String>((gambar, isi))
	})();
	let (gambar, isi) = match hasil {
		Ok(v) => v,
		Err(e) => {
			let _ = std::fs::remove_file(&sementara);
			return Err(e);
		}
	};
	let _ = std::fs::remove_file(tujuan);
	std::fs::rename(&sementara, tujuan).map_err(|e| format!("Gagal menyimpan file pindahan: {e}"))?;
	let ukuran = std::fs::metadata(tujuan).map(|m| m.len()).unwrap_or(0);
	Ok(FilePindahan {
		path: tujuan.to_string_lossy().to_string(),
		nama: tujuan.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
		ukuran,
		gambar,
		isi
	})
}

// Mengganti seluruh data laptop ini dengan isi file (untuk laptop yang belum dipakai). Kondisi
// sekarang dicadangkan lebih dulu sebagai "Sebelum perubahan", jadi masih bisa dikembalikan.
pub fn pulihkan(db: &Db, data_dir: &Path, uploads_dir: &Path, path: &str) -> Result<HasilPulihkan, String> {
	let sumber = gabung::buka_sumber(data_dir, path)?;
	let aktif = backup::active_session_count(&db.lock().unwrap())?;
	if aktif > 0 {
		return Err(format!("Masih ada {aktif} siswa yang sedang ujian di laptop ini. Tunggu sampai selesai."));
	}
	let cadangan = backup::backup_before_change(db, data_dir)?;

	let mut gambar = 0;
	if let Some(dir) = &sumber.uploads {
		std::fs::create_dir_all(uploads_dir).map_err(|e| format!("Gagal membuat folder gambar: {e}"))?;
		for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
			let dest = uploads_dir.join(entry.file_name());
			if entry.path().is_file() && !dest.exists() {
				std::fs::copy(entry.path(), &dest).map_err(|e| format!("Gagal menyalin gambar soal: {e}"))?;
				gambar += 1;
			}
		}
	}

	let mut conn = db.lock().unwrap();
	{
		let salin = Backup::new(sumber.conn(), &mut conn).map_err(|e| format!("Gagal memulai pemulihan: {e}"))?;
		salin.run_to_completion(PAGES_PER_STEP, Duration::ZERO, None).map_err(|e| format!("Pemulihan gagal: {e}"))?;
	}
	conn.execute_batch(&format!("DROP TABLE IF EXISTS {TABEL_GAMBAR};")).map_err(|e| e.to_string())?;
	db::migrate(&conn).map_err(|e| format!("Gagal menyesuaikan struktur database: {e}"))?;
	let isi = gabung::isi_data(&conn)?;
	Ok(HasilPulihkan { isi, gambar, cadangan: cadangan.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default() })
}

// Menampilkan file pindahan di File Explorer (file-nya terpilih), supaya guru bisa memastikan
// file sudah ada di flashdisk.
pub fn tampilkan_di_folder(path: &str) -> Result<(), String> {
	let p = cek_tujuan(path)?;
	if !p.is_file() {
		return Err("File pindahan tidak ditemukan.".to_string());
	}
	#[cfg(windows)]
	{
		std::process::Command::new("explorer").arg("/select,").arg(p).spawn().map_err(|e| format!("Gagal membuka folder: {e}"))?;
	}
	#[cfg(not(windows))]
	{
		let folder = p.parent().ok_or("Folder tidak ditemukan.")?;
		let program = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
		std::process::Command::new(program).arg(folder).spawn().map_err(|e| format!("Gagal membuka folder: {e}"))?;
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::path::PathBuf;

	fn temp_dir(tag: &str) -> PathBuf {
		let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		std::env::temp_dir().join(format!("niluji_pindah_{tag}_{}_{nanos}", std::process::id()))
	}

	// Laptop berisi satu soal bergambar, satu jadwal, dan satu siswa yang sudah selesai ujian.
	fn laptop_terisi(tag: &str) -> (Db, PathBuf) {
		let dir = temp_dir(tag);
		let db = db::open(&dir);
		{
			let conn = db.lock().unwrap();
			conn.execute("UPDATE school SET name = 'SDN Uji/Pindah 1' WHERE id = 1", []).unwrap();
			conn.execute("INSERT INTO subjects (name) VALUES ('Mapel Pindah')", []).unwrap();
			let sid = conn.last_insert_rowid();
			conn.execute("INSERT INTO questions (subject_id, class, jenis, question_text, question_type, score, image) VALUES (?1, '4', 'SAS', 'Soal', 'essay', 1, 'uploads/g1.png')", [sid])
				.unwrap();
			let qid = conn.last_insert_rowid();
			conn.execute("INSERT INTO exams (subject_id, class, jenis, title, token) VALUES (?1, '4', 'SAS', 'SAS', 'PINDAH1')", [sid]).unwrap();
			let eid = conn.last_insert_rowid();
			conn.execute("INSERT INTO students (nisn, name, class) VALUES ('9', 'Budi', '4')", []).unwrap();
			conn.execute(
				"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at, submitted_at, score) VALUES (?1, '9', 'Budi', ?2, 1, 2, 90)",
				params![eid, qid.to_string()]
			)
			.unwrap();
		}
		std::fs::create_dir_all(dir.join("uploads")).unwrap();
		std::fs::write(dir.join("uploads").join("g1.png"), b"gambar").unwrap();
		(db, dir)
	}

	#[test]
	fn one_file_carries_data_and_images_to_an_empty_laptop() {
		let (lama, dir_lama) = laptop_terisi("lama");
		let flashdisk = temp_dir("flashdisk");
		std::fs::create_dir_all(&flashdisk).unwrap();
		let nama = nama_file(&lama).unwrap();
		assert!(nama.starts_with("NILUJI pindahan - SDN Uji Pindah 1 - ") && nama.ends_with(".niluji"), "{nama}");
		let file = flashdisk.join(&nama).to_string_lossy().to_string();

		let simpanan = simpan(&lama, &dir_lama, &dir_lama.join("uploads"), &file).unwrap();
		assert_eq!((simpanan.gambar, simpanan.isi.sesi, simpanan.isi.siswa), (1, 1, 1));
		assert!(Path::new(&file).is_file());
		assert!(backup::list_backups(&dir_lama).unwrap().iter().any(|b| b.kind == "manual"), "laptop lama juga dicadangkan");

		let dir_baru = temp_dir("baru");
		let baru = db::open(&dir_baru);
		let rencana = gabung::rencana(&baru, &dir_baru, &dir_baru.join("uploads"), &file).unwrap();
		assert!(rencana.isi_laptop.kosong() && !rencana.isi_file.kosong());
		assert_eq!(rencana.isi_file.sekolah, "SDN Uji/Pindah 1");

		let hasil = pulihkan(&baru, &dir_baru, &dir_baru.join("uploads"), &file).unwrap();
		assert_eq!((hasil.isi.sesi, hasil.isi.siswa, hasil.gambar), (1, 1, 1));
		assert_eq!(std::fs::read(dir_baru.join("uploads").join("g1.png")).unwrap(), b"gambar");
		let sisa: i64 = baru
			.lock()
			.unwrap()
			.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name = ?1", [TABEL_GAMBAR], |r| r.get(0))
			.unwrap();
		assert_eq!(sisa, 0, "tabel gambar pindahan tidak tertinggal di database");
		assert!(backup::list_backups(&dir_baru).unwrap().iter().any(|b| b.kind == "sebelum-perubahan"));

		drop((lama, baru));
		for d in [dir_lama, dir_baru, flashdisk] {
			let _ = std::fs::remove_dir_all(d);
		}
	}

	#[test]
	fn saving_waits_for_students_still_in_an_exam_and_needs_the_niluji_extension() {
		let (db_ini, dir) = laptop_terisi("aktif");
		assert!(simpan(&db_ini, &dir, &dir.join("uploads"), &dir.join("x.zip").to_string_lossy()).unwrap_err().contains(".niluji"));
		{
			let conn = db_ini.lock().unwrap();
			let eid: i64 = conn.query_row("SELECT id FROM exams", [], |r| r.get(0)).unwrap();
			conn.execute("UPDATE exams SET duration = 90 WHERE id = ?1", [eid]).unwrap();
			conn.execute(
				"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at) VALUES (?1, '10', 'Ani', '', ?2)",
				params![eid, crate::exam_session::now_secs()]
			)
			.unwrap();
		}
		let file = dir.join("p.niluji").to_string_lossy().to_string();
		assert!(simpan(&db_ini, &dir, &dir.join("uploads"), &file).unwrap_err().contains("sedang ujian"));
		assert!(!Path::new(&file).exists());
		drop(db_ini);
		let _ = std::fs::remove_dir_all(dir);
	}
}

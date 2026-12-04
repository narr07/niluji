// Reset Semua Data: mengosongkan data ujian sekolah (siswa, soal, jadwal, hasil, kelas, mapel)
// supaya aplikasi bisa dipakai dari awal, misalnya untuk tahun ajaran baru.
//
// Pengaman:
// - konfirmasi kedua diperiksa di sini juga, bukan hanya di UI (frasa RESET harus diketik);
// - ditolak bila masih ada siswa yang sedang ujian;
// - backup lengkap dibuat lebih dulu, dan bila backup gagal reset dibatalkan;
// - semua penghapusan dalam satu transaksi, jadi tidak ada reset setengah jalan.
//
// Yang tidak disentuh: Data Sekolah, daftar sekolah per gugus, pengaturan/token, file gambar soal,
// dan folder backup. Kelas dan mapel bawaan langsung diisi ulang oleh migrasi.
use crate::backup;
use crate::db::{self, Db};
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;

pub const CONFIRM_PHRASE: &str = "RESET";

// Urutan anak dulu, induk belakangan, supaya tidak bergantung pada ON DELETE CASCADE.
const TABLES: [&str; 11] = [
	"exam_session_events",
	"exam_session_questions",
	"exam_answers",
	"exam_sessions",
	"exams",
	"question_options",
	"questions",
	"question_types",
	"students",
	"classes",
	"subjects"
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetSummary {
	pub students: i64,
	pub questions: i64,
	pub question_types: i64,
	pub exams: i64,
	pub sessions: i64,
	pub classes: i64,
	pub subjects: i64
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetResult {
	pub backup_file: String,
	pub removed: ResetSummary
}

fn count(conn: &Connection, table: &str) -> Result<i64, String> {
	conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0)).map_err(|e| e.to_string())
}

fn summarize(conn: &Connection) -> Result<ResetSummary, String> {
	Ok(ResetSummary {
		students: count(conn, "students")?,
		questions: count(conn, "questions")?,
		question_types: count(conn, "question_types")?,
		exams: count(conn, "exams")?,
		sessions: count(conn, "exam_sessions")?,
		classes: count(conn, "classes")?,
		subjects: count(conn, "subjects")?
	})
}

/// Jumlah data yang akan dihapus, untuk ditampilkan di konfirmasi.
pub fn summary(db: &Db) -> Result<ResetSummary, String> {
	summarize(&db.lock().unwrap())
}

pub fn reset_all(db: &Db, data_dir: &Path, confirm: &str) -> Result<ResetResult, String> {
	if confirm.trim() != CONFIRM_PHRASE {
		return Err(format!("Ketik {CONFIRM_PHRASE} dengan huruf besar untuk mengonfirmasi reset."));
	}
	let active = backup::active_session_count(&db.lock().unwrap())?;
	if active > 0 {
		return Err(format!("Masih ada {active} siswa yang sedang ujian. Tunggu sampai selesai sebelum mereset data."));
	}

	let removed = summary(db)?;
	let backup_path = backup::backup_before_reset(db, data_dir).map_err(|e| format!("Reset dibatalkan karena backup gagal: {e}"))?;

	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	for table in TABLES {
		tx.execute(&format!("DELETE FROM {table}"), []).map_err(|e| format!("Reset gagal di tabel {table}: {e}"))?;
	}
	tx.commit().map_err(|e| format!("Reset gagal disimpan: {e}"))?;
	db::migrate(&conn).map_err(|e| format!("Data terhapus, tetapi kelas dan mapel bawaan gagal diisi ulang: {e}"))?;

	Ok(ResetResult {
		backup_file: backup_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
		removed
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use rusqlite::params;
	use std::path::PathBuf;
	use std::time::{SystemTime, UNIX_EPOCH};

	struct Fixture {
		db: Db,
		dir: PathBuf
	}

	impl Drop for Fixture {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.dir);
		}
	}

	fn setup(tag: &str) -> Fixture {
		static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
		let seq = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("niluji_reset_{tag}_{}_{seq}_{nanos}", std::process::id()));
		let db = db::open(&dir);
		{
			let conn = db.lock().unwrap();
			conn.execute("UPDATE school SET name = 'SDN Uji', npsn = '12345678' WHERE id = 1", []).unwrap();
			conn.execute("INSERT INTO sekolah_gugus (sekolah, kecamatan, gugus) VALUES ('SDN Uji', 'k', 'g')", []).unwrap();
			conn.execute("INSERT INTO students (nisn, name, class, pin) VALUES ('111', 'Siswa', '6', '111111')", []).unwrap();
			conn.execute("INSERT INTO classes (title) VALUES ('6B')", []).unwrap();
			conn.execute("INSERT INTO subjects (name) VALUES ('Mapel Tambahan')", []).unwrap();
			let subject: i64 = conn.query_row("SELECT id FROM subjects WHERE name = 'Matematika'", [], |r| r.get(0)).unwrap();
			conn.execute("INSERT INTO questions (subject_id, class, question_text, answer_key) VALUES (?1, '6', 'Soal', 'A')", params![subject])
				.unwrap();
			let q = conn.last_insert_rowid();
			conn.execute("INSERT INTO question_options (question_id, option_key, option_text) VALUES (?1, 'A', 'x')", params![q]).unwrap();
			conn.execute("INSERT INTO exams (subject_id, class, title, token) VALUES (?1, '6', 'Ujian', 'TOK1')", params![subject]).unwrap();
			let exam = conn.last_insert_rowid();
			conn.execute(
				"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at, submitted_at, score)
				 VALUES (?1, '111', 'Siswa', '[]', 1, 2, 80)",
				params![exam]
			)
			.unwrap();
		}
		Fixture { db, dir }
	}

	fn scalar(f: &Fixture, sql: &str) -> i64 {
		f.db.lock().unwrap().query_row(sql, [], |r| r.get(0)).unwrap()
	}

	#[test]
	fn wrong_confirmation_changes_nothing_and_makes_no_backup() {
		let f = setup("salah");
		for phrase in ["", "reset", "HAPUS"] {
			assert!(reset_all(&f.db, &f.dir, phrase).is_err());
		}
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM students"), 1);
		assert!(!backup::list_backups(&f.dir).unwrap().iter().any(|b| b.kind == "sebelum-reset"));
	}

	#[test]
	fn reset_clears_exam_data_keeps_school_and_reseeds_defaults() {
		let f = setup("hapus");
		let before = summary(&f.db).unwrap();
		let result = reset_all(&f.db, &f.dir, " RESET ").unwrap();

		assert_eq!(result.removed, before);
		for table in TABLES.iter().filter(|t| **t != "classes" && **t != "subjects") {
			assert_eq!(scalar(&f, &format!("SELECT COUNT(*) FROM {table}")), 0, "{table} harus kosong");
		}
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM classes"), 3, "kelas bawaan 4, 5, 6 diisi ulang");
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM subjects WHERE name = 'Mapel Tambahan'"), 0);
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM subjects WHERE name = 'Matematika'"), 1, "mapel bawaan diisi ulang");
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM school WHERE npsn = '12345678'"), 1, "Data Sekolah tetap");
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM sekolah_gugus"), 1, "daftar gugus tetap");
	}

	#[test]
	fn reset_backup_restores_everything() {
		let f = setup("pulih");
		let result = reset_all(&f.db, &f.dir, CONFIRM_PHRASE).unwrap();
		let listed = backup::list_backups(&f.dir).unwrap();
		assert!(listed.iter().any(|b| b.file_name == result.backup_file && b.kind == "sebelum-reset"));

		backup::restore_backup(&f.db, &f.dir, &result.backup_file).unwrap();
		assert_eq!(summary(&f.db).unwrap(), result.removed);
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM exam_sessions WHERE score = 80"), 1);
	}

	#[test]
	fn reset_is_refused_while_students_are_taking_an_exam() {
		let f = setup("aktif");
		{
			let conn = f.db.lock().unwrap();
			let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
			conn.execute("UPDATE exam_sessions SET submitted_at = NULL, started_at = ?1", params![now]).unwrap();
		}
		let err = reset_all(&f.db, &f.dir, CONFIRM_PHRASE).unwrap_err();
		assert!(err.contains("sedang ujian"), "{err}");
		assert_eq!(scalar(&f, "SELECT COUNT(*) FROM students"), 1);
	}
}

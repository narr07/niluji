use crate::db::Db;
use rusqlite::params;
use serde::{Deserialize, Serialize};

// Rentang nilai esai yang dipakai guru saat menilai. "awal" langsung terisi di kolom nilai.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NilaiEsai {
	pub min: f64,
	pub max: f64,
	pub awal: f64
}

impl NilaiEsai {
	pub const BAWAAN: NilaiEsai = NilaiEsai { min: 0.0, max: 3.0, awal: 2.0 };

	fn validate(self) -> Result<Self, String> {
		let NilaiEsai { min, max, awal } = self;
		if ![min, max, awal].iter().all(|v| v.is_finite()) || min < 0.0 || max > 1000.0 {
			return Err("Nilai esai harus antara 0 sampai 1000.".to_string());
		}
		if max <= min {
			return Err("Nilai maksimal esai harus lebih besar dari nilai minimal.".to_string());
		}
		if awal < min || awal > max {
			return Err(format!("Nilai awal esai harus di antara {min} dan {max}."));
		}
		Ok(self)
	}
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectSummary {
	pub id: i64,
	pub name: String,
	pub code: Option<String>
}

pub fn list_subjects(db: &Db) -> Result<Vec<SubjectSummary>, String> {
	let conn = db.lock().unwrap();
	let mut stmt = conn.prepare("SELECT id, name, code FROM subjects ORDER BY sort_order, name").map_err(|e| e.to_string())?;
	let rows = stmt
		.query_map([], |r| Ok(SubjectSummary { id: r.get(0)?, name: r.get(1)?, code: r.get(2)? }))
		.map_err(|e| e.to_string())?;
	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn create_subject(db: &Db, name: String, code: Option<String>) -> Result<i64, String> {
	let conn = db.lock().unwrap();
	// Mata pelajaran baru selalu masuk ke urutan paling akhir; guru bisa geser lewat
	// reorder_subjects kalau mau ditaruh di posisi lain.
	let next_order: i64 =
		conn.query_row("SELECT COALESCE(MAX(sort_order), 0) + 1 FROM subjects", [], |r| r.get(0)).map_err(|e| e.to_string())?;
	conn.execute(
		"INSERT INTO subjects (name, code, sort_order) VALUES (?1, ?2, ?3)",
		params![name.trim(), code, next_order]
	)
	.map_err(|e| e.to_string())?;
	Ok(conn.last_insert_rowid())
}

pub fn update_subject(db: &Db, id: i64, name: String, code: Option<String>) -> Result<(), String> {
	db.lock()
		.unwrap()
		.execute("UPDATE subjects SET name = ?1, code = ?2 WHERE id = ?3", params![name.trim(), code, id])
		.map_err(|e| e.to_string())?;
	Ok(())
}

pub fn delete_subject(db: &Db, id: i64) -> Result<(), String> {
	let conn = db.lock().unwrap();
	let sessions: i64 = conn
		.query_row(
			"SELECT COUNT(*) FROM exam_sessions es JOIN exams e ON e.id = es.exam_id WHERE e.subject_id = ?1",
			params![id],
			|r| r.get(0)
		)
		.map_err(|e| e.to_string())?;
	if sessions > 0 {
		return Err(format!(
			"Mata pelajaran ini sudah punya {sessions} hasil ujian siswa, jadi tidak bisa dihapus. Hasilnya harus di-reset lebih dulu di menu Hasil Ujian."
		));
	}
	conn.execute("DELETE FROM subjects WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
	Ok(())
}

// Dipanggil dengan daftar id LENGKAP dalam urutan baru yang diinginkan (misal setelah geser
// naik/turun di UI) — posisinya di array jadi nilai sort_order barunya.
pub fn reorder_subjects(db: &Db, ordered_ids: Vec<i64>) -> Result<(), String> {
	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	for (index, id) in ordered_ids.iter().enumerate() {
		tx.execute("UPDATE subjects SET sort_order = ?1 WHERE id = ?2", params![index as i64, id]).map_err(|e| e.to_string())?;
	}
	tx.commit().map_err(|e| e.to_string())?;
	Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamSummary {
	pub id: i64,
	pub subject: String,
	pub class: Option<String>,
	pub jenis: Option<String>,
	pub title: String,
	pub duration: i64,
	pub scheduled_at: Option<i64>,
	pub window_end: Option<i64>,
	pub token: String,
	pub randomize_pg: bool,
	pub randomize_essay: bool,
	pub randomize_options: bool,
	pub require_pin: bool,
	pub pg_weight: f64,
	// Kosong pada ujian lama: tiap esai dinilai sampai skor soalnya.
	pub nilai_esai: Option<NilaiEsai>
}

pub fn list_exams(db: &Db) -> Result<Vec<ExamSummary>, String> {
	let conn = db.lock().unwrap();
	let mut stmt = conn
		.prepare(
			"SELECT e.id, s.name, e.class, e.jenis, e.title, e.duration, e.scheduled_at, e.window_end, e.token,
			        e.randomize_pg, e.randomize_essay, e.randomize_options, e.require_pin, e.pg_weight,
			        e.essay_min, e.essay_max, e.essay_default
			 FROM exams e
			 JOIN subjects s ON s.id = e.subject_id
			 ORDER BY e.id DESC",
		)
		.map_err(|e| e.to_string())?;

	let rows = stmt
		.query_map([], |r| {
			Ok(ExamSummary {
				id: r.get(0)?,
				subject: r.get(1)?,
				class: r.get(2)?,
				jenis: r.get(3)?,
				title: r.get(4)?,
				duration: r.get(5)?,
				scheduled_at: r.get(6)?,
				window_end: r.get(7)?,
				token: r.get(8)?,
				randomize_pg: r.get::<_, Option<i64>>(9)?.unwrap_or(1) != 0,
				randomize_essay: r.get::<_, Option<i64>>(10)?.unwrap_or(1) != 0,
				randomize_options: r.get::<_, Option<i64>>(11)?.unwrap_or(1) != 0,
				require_pin: r.get::<_, Option<i64>>(12)?.unwrap_or(0) != 0,
				pg_weight: r.get::<_, Option<f64>>(13)?.unwrap_or(100.0),
				nilai_esai: match (r.get::<_, Option<f64>>(14)?, r.get::<_, Option<f64>>(15)?, r.get::<_, Option<f64>>(16)?) {
					(Some(min), Some(max), Some(awal)) => Some(NilaiEsai { min, max, awal }),
					_ => None
				}
			})
		})
		.map_err(|e| e.to_string())?;

	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

// Dipanggil di awal create_exam/update_exam supaya guru tidak bisa menyimpan jadwal yang
// mustahil (durasi negatif/nol, atau ujian "selesai" sebelum "mulai").
fn normalize_token(token: &str) -> Result<String, String> {
	let token = token.trim().to_uppercase();
	if token.chars().count() < 4 {
		return Err("Token ujian minimal 4 karakter.".to_string());
	}
	Ok(token)
}

fn validate_schedule(duration: i64, scheduled_at: i64, window_end: i64, pg_weight: f64) -> Result<(), String> {
	if duration <= 0 {
		return Err("Durasi ujian harus lebih dari 0 menit.".to_string());
	}
	if window_end < scheduled_at {
		return Err("Jam selesai tidak boleh sebelum jam mulai.".to_string());
	}
	if !(0.0..=100.0).contains(&pg_weight) {
		return Err("Bobot nilai PG harus antara 0% sampai 100%.".to_string());
	}
	Ok(())
}

// `token UNIQUE` di database sudah mencegah dua ujian pakai token sama, tapi pesan error
// mentahnya ("UNIQUE constraint failed: exams.token") membingungkan buat guru — diganti pesan
// yang jelas begitu terdeteksi.
fn friendly_db_error(e: rusqlite::Error) -> String {
	if e.to_string().contains("UNIQUE constraint failed: exams.token") {
		"Token ujian ini sudah dipakai ujian lain — pakai token yang berbeda.".to_string()
	} else {
		e.to_string()
	}
}

#[allow(clippy::too_many_arguments)]
pub fn create_exam(
	db: &Db,
	subject_id: i64,
	class: Option<String>,
	jenis: Option<String>,
	title: String,
	duration: i64,
	scheduled_at: i64,
	window_end: i64,
	token: String,
	randomize_pg: bool,
	randomize_essay: bool,
	randomize_options: Option<bool>,
	require_pin: Option<bool>,
	pg_weight: Option<f64>,
	nilai_esai: Option<NilaiEsai>
) -> Result<i64, String> {
	let rand_opts = randomize_options.unwrap_or(true);
	let req_pin = require_pin.unwrap_or(false);
	let weight = pg_weight.unwrap_or(100.0);
	validate_schedule(duration, scheduled_at, window_end, weight)?;
	let esai = nilai_esai.unwrap_or(NilaiEsai::BAWAAN).validate()?;
	let token = normalize_token(&token)?;

	let conn = db.lock().unwrap();
	conn.execute(
		"INSERT INTO exams (subject_id, class, jenis, title, duration, scheduled_at, window_end, token, randomize_pg, randomize_essay, randomize_options, require_pin, pg_weight,
		                    essay_min, essay_max, essay_default)
		 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
		params![
			subject_id,
			class,
			jenis,
			title.trim(),
			duration,
			scheduled_at,
			window_end,
			token,
			randomize_pg as i64,
			randomize_essay as i64,
			rand_opts as i64,
			req_pin as i64,
			weight,
			esai.min,
			esai.max,
			esai.awal
		]
	)
	.map_err(friendly_db_error)?;
	Ok(conn.last_insert_rowid())
}

#[allow(clippy::too_many_arguments)]
pub fn update_exam(
	db: &Db,
	id: i64,
	subject_id: i64,
	class: Option<String>,
	jenis: Option<String>,
	title: String,
	duration: i64,
	scheduled_at: i64,
	window_end: i64,
	token: String,
	randomize_pg: bool,
	randomize_essay: bool,
	randomize_options: Option<bool>,
	require_pin: Option<bool>,
	pg_weight: Option<f64>,
	nilai_esai: Option<NilaiEsai>
) -> Result<(), String> {
	let rand_opts = randomize_options.unwrap_or(true);
	let req_pin = require_pin.unwrap_or(false);
	let weight = pg_weight.unwrap_or(100.0);
	validate_schedule(duration, scheduled_at, window_end, weight)?;
	let esai = nilai_esai.map(NilaiEsai::validate).transpose()?;
	let token = normalize_token(&token)?;

	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	tx
		.execute(
			"UPDATE exams SET subject_id = ?1, class = ?2, jenis = ?3, title = ?4, duration = ?5, scheduled_at = ?6, window_end = ?7,
			 token = ?8, randomize_pg = ?9, randomize_essay = ?10, randomize_options = ?11, require_pin = ?12, pg_weight = ?13 WHERE id = ?14",
			params![
				subject_id,
				class,
				jenis,
				title.trim(),
				duration,
				scheduled_at,
				window_end,
				token,
				randomize_pg as i64,
				randomize_essay as i64,
				rand_opts as i64,
				req_pin as i64,
				weight,
				id
			]
		)
		.map_err(friendly_db_error)?;

	if let Some(esai) = esai {
		tx.execute(
			"UPDATE exams SET essay_min = ?1, essay_max = ?2, essay_default = ?3 WHERE id = ?4",
			params![esai.min, esai.max, esai.awal, id]
		)
		.map_err(|e| e.to_string())?;
		// Nilai esai yang sudah diberikan ikut masuk ke rentang baru supaya nilai akhir tetap masuk akal.
		tx.execute(
			"UPDATE exam_answers SET essay_score = MIN(MAX(essay_score, ?1), ?2)
			 WHERE essay_score IS NOT NULL AND session_id IN (SELECT id FROM exam_sessions WHERE exam_id = ?3)",
			params![esai.min, esai.max, id]
		)
		.map_err(|e| e.to_string())?;
	}
	tx.commit().map_err(|e| e.to_string())?;
	Ok(())
}

pub fn delete_exam(db: &Db, id: i64) -> Result<(), String> {
	let conn = db.lock().unwrap();
	let sessions: i64 =
		conn.query_row("SELECT COUNT(*) FROM exam_sessions WHERE exam_id = ?1", params![id], |r| r.get(0)).map_err(|e| e.to_string())?;
	if sessions > 0 {
		return Err(format!(
			"Ujian ini sudah punya {sessions} hasil siswa, jadi tidak bisa dihapus. Hasilnya harus di-reset lebih dulu di menu Hasil Ujian."
		));
	}
	conn.execute("DELETE FROM exams WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn creates_and_lists_exam() {
		let dir = std::env::temp_dir().join(format!("nuxtor_cbt_exams_test_{}", std::process::id()));
		let db = crate::db::open(&dir);

		db.lock().unwrap().execute("INSERT INTO subjects (name) VALUES ('Test Subject')", []).unwrap();
		let subject_id = db.lock().unwrap().last_insert_rowid();

		let exam_id = create_exam(
			&db,
			subject_id,
			Some("4".into()),
			Some("UTS Ganjil".into()),
			"UTS Matematika".into(),
			60,
			1_700_000_000,
			1_700_007_200,
			"UTS2026".into(),
			true,
			true,
			Some(true),
			Some(true),
			Some(70.0),
			None
		)
		.unwrap();
		assert!(exam_id > 0);

		let exams = list_exams(&db).unwrap();
		assert_eq!(exams.len(), 1);
		assert_eq!(exams[0].subject, "Test Subject");
		assert_eq!(exams[0].class.as_deref(), Some("4"));
		assert_eq!(exams[0].scheduled_at, Some(1_700_000_000));
		assert_eq!(exams[0].window_end, Some(1_700_007_200));
		assert_eq!(exams[0].token, "UTS2026");
		assert!(exams[0].randomize_options);
		assert!(exams[0].require_pin);
		assert_eq!(exams[0].pg_weight, 70.0);
		assert_eq!(exams[0].nilai_esai, Some(NilaiEsai::BAWAAN), "ujian baru: esai 0 sampai 3, terisi 2");

		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn exam_and_subject_with_results_cannot_be_deleted() {
		let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("niluji_exam_delete_test_{}_{nanos}", std::process::id()));
		let db = crate::db::open(&dir);
		let subject = create_subject(&db, "Uji Hapus".into(), None).unwrap();
		let exam = create_exam(&db, subject, None, None, "U".into(), 30, 1, 2, "abcd12".into(), true, true, None, None, None, None).unwrap();
		assert_eq!(list_exams(&db).unwrap()[0].token, "ABCD12");
		assert!(!list_exams(&db).unwrap()[0].require_pin, "ujian baru cukup NISN dan token secara bawaan");
		db.lock()
			.unwrap()
			.execute(
				"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at) VALUES (?1, '1', 'A', '', 1)",
				params![exam]
			)
			.unwrap();

		assert!(delete_exam(&db, exam).unwrap_err().contains("hasil siswa"));
		assert!(delete_subject(&db, subject).unwrap_err().contains("hasil ujian"));
		db.lock().unwrap().execute("DELETE FROM exam_sessions", []).unwrap();
		delete_exam(&db, exam).unwrap();
		delete_subject(&db, subject).unwrap();
		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn short_tokens_are_rejected() {
		assert!(normalize_token(" abc ").is_err());
		assert_eq!(normalize_token(" abcd ").unwrap(), "ABCD");
	}

	#[test]
	fn reorders_subjects() {
		let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("nuxtor_cbt_reorder_test_{}_{nanos}", std::process::id()));
		let db = crate::db::open(&dir);

		let a = create_subject(&db, "Uji A".into(), None).unwrap();
		let b = create_subject(&db, "Uji B".into(), None).unwrap();
		let c = create_subject(&db, "Uji C".into(), None).unwrap();

		let uji_names = |db: &Db| -> Vec<String> {
			list_subjects(db).unwrap().into_iter().filter(|s| s.name.starts_with("Uji ")).map(|s| s.name).collect()
		};

		assert_eq!(uji_names(&db), vec!["Uji A", "Uji B", "Uji C"]);

		reorder_subjects(&db, vec![c, a, b]).unwrap();
		assert_eq!(uji_names(&db), vec!["Uji C", "Uji A", "Uji B"]);

		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}
}

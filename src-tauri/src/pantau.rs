// Pantau Langsung: pengawas memantau ujian dari aplikasi tanpa mendatangi perangkat siswa.
// - pantau_ujian: daftar ringkas semua siswa (status, soal yang sedang dibuka, jumlah terjawab,
//   sisa waktu) dan siswa kelas itu yang belum masuk.
// - layar_siswa: semua soal satu siswa persis seperti di layarnya, yaitu urutan nomor dan urutan
//   pilihan yang sudah diacak untuk siswa itu, beserta jawabannya. Dipakai guru untuk memeriksa
//   atau menjawab pertanyaan siswa ("nomor 7 pilihan C maksudnya apa?").
// Semua di sini hanya membaca; tindakan pengawas tetap lewat perintah sesi yang sudah ada.
use crate::db::Db;
use crate::exam_session::{now_secs, shuffle_weight, OptionView};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PesertaLive {
	pub session_id: i64,
	pub student_name: String,
	pub student_nisn: String,
	pub started_at: i64,
	pub pg_submitted_at: Option<i64>,
	pub submitted_at: Option<i64>,
	pub auto_submitted: bool,
	// Kosong bila ujian siswa ini sudah dikumpulkan.
	pub remaining_seconds: Option<i64>,
	pub extra_minutes: i64,
	pub leave_count: i64,
	pub away_since: Option<i64>,
	pub last_seen_at: Option<i64>,
	pub device_locked: bool,
	pub answered: i64,
	pub doubtful: i64,
	pub total: i64,
	// Soal yang sedang dibuka, dengan nomor seperti di layar siswa (PG dan esai bernomor sendiri).
	pub sedang_dibuka: Option<NomorSoal>
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NomorSoal {
	pub essay: bool,
	pub nomor: i64,
	pub jumlah: i64
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiswaBelumMasuk {
	pub nisn: String,
	pub name: String,
	pub rombel: Option<String>
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PantauUjian {
	pub exam_id: i64,
	pub title: String,
	pub subject: String,
	pub class: Option<String>,
	pub jenis: Option<String>,
	pub duration: i64,
	pub now: i64,
	pub peserta: Vec<PesertaLive>,
	pub belum_masuk: Vec<SiswaBelumMasuk>
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoalLayar {
	pub question_id: i64,
	pub essay: bool,
	pub nomor: i64,
	pub question_text: String,
	pub image: Option<String>,
	// Urutan pilihan sama dengan di layar siswa; huruf yang dilihat siswa = urutan di daftar ini.
	pub options: Vec<OptionView>,
	pub jawaban: Option<String>,
	pub ragu: bool,
	pub kunci: Option<String>
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayarSiswa {
	pub session_id: i64,
	pub student_name: String,
	pub student_nisn: String,
	pub pg_submitted_at: Option<i64>,
	pub submitted_at: Option<i64>,
	pub current_question_id: Option<i64>,
	pub soal: Vec<SoalLayar>
}

type Jawaban = HashMap<i64, (String, bool)>;

fn jawaban_sesi(conn: &Connection, session_id: i64) -> Result<Jawaban, String> {
	let mut stmt = conn
		.prepare_cached("SELECT question_id, option_key, COALESCE(is_doubtful, 0) FROM exam_answers WHERE session_id = ?1")
		.map_err(|e| e.to_string())?;
	let rows = stmt
		.query_map(params![session_id], |r| Ok((r.get::<_, i64>(0)?, (r.get::<_, String>(1)?, r.get::<_, i64>(2)? != 0))))
		.map_err(|e| e.to_string())?;
	rows.collect::<Result<HashMap<_, _>, _>>().map_err(|e| e.to_string())
}

// (question_id, esai?) dalam urutan yang dilihat siswa.
fn urutan_soal(conn: &Connection, session_id: i64) -> Result<Vec<(i64, bool)>, String> {
	let mut stmt = conn
		.prepare_cached("SELECT question_id, question_type = 'essay' FROM exam_session_questions WHERE session_id = ?1 ORDER BY position")
		.map_err(|e| e.to_string())?;
	let rows = stmt.query_map(params![session_id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

fn nomor_soal(urutan: &[(i64, bool)], question_id: i64) -> Option<NomorSoal> {
	let essay = urutan.iter().find(|(q, _)| *q == question_id)?.1;
	let sejenis: Vec<i64> = urutan.iter().filter(|(_, e)| *e == essay).map(|(q, _)| *q).collect();
	let nomor = sejenis.iter().position(|q| *q == question_id)? as i64 + 1;
	Some(NomorSoal { essay, nomor, jumlah: sejenis.len() as i64 })
}

pub fn pantau_ujian(db: &Db, exam_id: i64) -> Result<PantauUjian, String> {
	let conn = db.lock().unwrap();
	let (title, subject, class, jenis, duration): (String, String, Option<String>, Option<String>, i64) = conn
		.query_row(
			"SELECT e.title, COALESCE(s.name, ''), e.class, e.jenis, e.duration
			 FROM exams e LEFT JOIN subjects s ON s.id = e.subject_id WHERE e.id = ?1",
			params![exam_id],
			|r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
		)
		.optional()
		.map_err(|e| e.to_string())?
		.ok_or("Ujian tidak ditemukan. Mungkin sudah dihapus.")?;

	let now = now_secs();
	#[allow(clippy::type_complexity)]
	let sesi: Vec<(i64, String, String, i64, Option<i64>, Option<i64>, i64, i64, i64, Option<i64>, Option<i64>, Option<String>, Option<i64>)> = {
		let mut stmt = conn
			.prepare_cached(
				"SELECT id, student_name, student_nisn, started_at, pg_submitted_at, submitted_at,
				        COALESCE(auto_submitted, 0), COALESCE(extra_minutes, 0), COALESCE(leave_count, 0),
				        away_since, last_seen_at, device_token, current_question_id
				 FROM exam_sessions WHERE exam_id = ?1 ORDER BY student_name COLLATE NOCASE"
			)
			.map_err(|e| e.to_string())?;
		let rows = stmt
			.query_map(params![exam_id], |r| {
				Ok((
					r.get(0)?,
					r.get(1)?,
					r.get(2)?,
					r.get(3)?,
					r.get(4)?,
					r.get(5)?,
					r.get(6)?,
					r.get(7)?,
					r.get(8)?,
					r.get(9)?,
					r.get(10)?,
					r.get(11)?,
					r.get(12)?
				))
			})
			.map_err(|e| e.to_string())?;
		rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
	};

	let mut peserta = Vec::with_capacity(sesi.len());
	for (id, name, nisn, started_at, pg_submitted_at, submitted_at, auto, extra, leave, away, seen, device, current) in sesi {
		let jawaban = jawaban_sesi(&conn, id)?;
		let urutan = urutan_soal(&conn, id)?;
		let terisi = |q: &i64| jawaban.get(q).is_some_and(|(k, _)| !k.trim().is_empty());
		let remaining_seconds = submitted_at.is_none().then(|| ((duration + extra) * 60 - (now - started_at).max(0)).max(0));
		peserta.push(PesertaLive {
			session_id: id,
			student_name: name,
			student_nisn: nisn,
			started_at,
			pg_submitted_at,
			submitted_at,
			auto_submitted: auto != 0,
			remaining_seconds,
			extra_minutes: extra,
			leave_count: leave,
			away_since: away,
			last_seen_at: seen,
			device_locked: device.is_some_and(|t| !t.trim().is_empty()),
			answered: urutan.iter().filter(|(q, _)| terisi(q)).count() as i64,
			doubtful: urutan.iter().filter(|(q, _)| jawaban.get(q).is_some_and(|(_, r)| *r)).count() as i64,
			total: urutan.len() as i64,
			sedang_dibuka: current.and_then(|q| nomor_soal(&urutan, q))
		});
	}

	// Siswa kelas ini yang belum membuka ujian. Ujian tanpa kelas tidak punya daftar ini.
	let belum_masuk = match class.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
		Some(kelas) => {
			let mut stmt = conn
				.prepare_cached(
					"SELECT nisn, name, rombel FROM students
					 WHERE LOWER(TRIM(class)) = LOWER(?1)
					   AND nisn NOT IN (SELECT student_nisn FROM exam_sessions WHERE exam_id = ?2)
					 ORDER BY rombel, name COLLATE NOCASE"
				)
				.map_err(|e| e.to_string())?;
			let rows = stmt
				.query_map(params![kelas, exam_id], |r| Ok(SiswaBelumMasuk { nisn: r.get(0)?, name: r.get(1)?, rombel: r.get(2)? }))
				.map_err(|e| e.to_string())?;
			rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
		}
		None => Vec::new()
	};

	Ok(PantauUjian { exam_id, title, subject, class, jenis, duration, now, peserta, belum_masuk })
}

// Semua soal satu siswa seperti yang tampak di layarnya: nomor sesuai urutan acak siswa itu,
// pilihan dalam urutan acaknya, dan jawaban serta tanda ragu-ragunya.
pub fn layar_siswa(db: &Db, session_id: i64) -> Result<LayarSiswa, String> {
	let conn = db.lock().unwrap();
	#[allow(clippy::type_complexity)]
	let (student_name, student_nisn, current, randomize, pg_submitted_at, submitted_at): (String, String, Option<i64>, bool, Option<i64>, Option<i64>) = conn
		.query_row(
			"SELECT es.student_name, es.student_nisn, es.current_question_id, COALESCE(e.randomize_options, 1) != 0,
			        es.pg_submitted_at, es.submitted_at
			 FROM exam_sessions es JOIN exams e ON e.id = es.exam_id WHERE es.id = ?1",
			params![session_id],
			|r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
		)
		.optional()
		.map_err(|e| e.to_string())?
		.ok_or("Sesi siswa tidak ditemukan. Mungkin sudah direset.")?;

	let mut jawaban = jawaban_sesi(&conn, session_id)?;
	let mut stmt = conn
		.prepare_cached(
			"SELECT question_id, question_type = 'essay', question_text, image, options_json, answer_key
			 FROM exam_session_questions WHERE session_id = ?1 ORDER BY position"
		)
		.map_err(|e| e.to_string())?;
	#[allow(clippy::type_complexity)]
	let baris: Vec<(i64, bool, String, Option<String>, String, Option<String>)> = stmt
		.query_map(params![session_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
		.map_err(|e| e.to_string())?
		.collect::<Result<Vec<_>, _>>()
		.map_err(|e| e.to_string())?;

	let (mut no_pg, mut no_esai) = (0, 0);
	let soal = baris
		.into_iter()
		.map(|(question_id, essay, question_text, image, options_json, kunci)| {
			let nomor = if essay {
				no_esai += 1;
				no_esai
			} else {
				no_pg += 1;
				no_pg
			};
			let mut options: Vec<OptionView> = serde_json::from_str(&options_json).unwrap_or_default();
			if randomize && !essay && options.len() > 1 {
				options.sort_by_key(|opt| shuffle_weight(session_id, question_id, &opt.key));
			}
			let (key, ragu) = jawaban.remove(&question_id).unwrap_or_default();
			SoalLayar {
				question_id,
				essay,
				nomor,
				question_text,
				image,
				options,
				jawaban: Some(key).filter(|k| !k.trim().is_empty()),
				ragu,
				kunci: kunci.filter(|k| !essay && !k.trim().is_empty())
			}
		})
		.collect();

	Ok(LayarSiswa { session_id, student_name, student_nisn, pg_submitted_at, submitted_at, current_question_id: current, soal })
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::db;
	use crate::exam_session::{answer, join, presence_at, JoinResponse};
	use std::path::PathBuf;

	struct Fixture {
		db: Db,
		dir: PathBuf,
		exam: i64
	}

	impl Drop for Fixture {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.dir);
		}
	}

	fn setup(tag: &str) -> Fixture {
		static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
		let seq = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		let dir = std::env::temp_dir().join(format!("niluji_pantau_{tag}_{}_{seq}", std::process::id()));
		let _ = std::fs::remove_dir_all(&dir);
		let db = db::open(&dir);
		let exam = {
			let conn = db.lock().unwrap();
			let subject: i64 = conn.query_row("SELECT id FROM subjects WHERE name = 'Matematika'", [], |r| r.get(0)).unwrap();
			for (nisn, name) in [("111", "Ani"), ("222", "Budi"), ("333", "Cici")] {
				conn.execute("INSERT INTO students (nisn, name, class, pin) VALUES (?1, ?2, '6', '123456')", params![nisn, name]).unwrap();
			}
			conn.execute("INSERT INTO students (nisn, name, class, pin) VALUES ('999', 'Kelas Lain', '5', '123456')", []).unwrap();
			for (i, t) in ["multiple_choice", "multiple_choice", "essay"].iter().enumerate() {
				conn.execute(
					"INSERT INTO questions (subject_id, class, question_text, question_type, answer_key, jenis) VALUES (?1, '6', ?2, ?3, ?4, 'SAS')",
					params![subject, format!("Soal {}", i + 1), t, if *t == "essay" { "" } else { "B" }]
				)
				.unwrap();
				let q = conn.last_insert_rowid();
				if *t != "essay" {
					for k in ["A", "B", "C", "D"] {
						conn.execute("INSERT INTO question_options (question_id, option_key, option_text) VALUES (?1, ?2, ?3)", params![q, k, format!("pilihan {k}")])
							.unwrap();
					}
				}
			}
			conn.execute(
				"INSERT INTO exams (subject_id, class, title, token, duration, question_count, jenis, randomize_pg, randomize_essay)
				 VALUES (?1, '6', 'MTK', 'TOK1', 60, 3, 'SAS', 0, 0)",
				params![subject]
			)
			.unwrap();
			conn.last_insert_rowid()
		};
		Fixture { db, dir, exam }
	}

	fn masuk(f: &Fixture, nisn: &str) -> JoinResponse {
		join(&f.db, "TOK1", nisn, Some("123456"), Some(&format!("dev-{nisn}"))).unwrap()
	}

	#[test]
	fn list_shows_progress_open_question_and_who_has_not_joined() {
		let f = setup("pantau");
		let ani = masuk(&f, "111");
		masuk(&f, "222");
		let q2 = ani.questions[1].id;
		answer(&f.db, ani.session_id, &ani.session_token, ani.questions[0].id, "B", Some(true)).unwrap();
		presence_at(&f.db, ani.session_id, &ani.session_token, "aktif", Some(q2)).unwrap();

		let p = pantau_ujian(&f.db, f.exam).unwrap();
		assert_eq!(p.peserta.len(), 2);
		let a = p.peserta.iter().find(|s| s.student_nisn == "111").unwrap();
		assert_eq!(a.sedang_dibuka, Some(NomorSoal { essay: false, nomor: 2, jumlah: 2 }));
		assert_eq!((a.answered, a.doubtful, a.total), (1, 1, 3));
		assert!(a.remaining_seconds.unwrap() > 59 * 60);
		let belum: Vec<_> = p.belum_masuk.iter().map(|s| s.nisn.as_str()).collect();
		assert_eq!(belum, ["333"], "hanya siswa Kelas 6 yang belum masuk");
	}

	#[test]
	fn question_from_another_session_is_ignored() {
		let f = setup("asing");
		let ani = masuk(&f, "111");
		presence_at(&f.db, ani.session_id, &ani.session_token, "aktif", Some(987_654)).unwrap();
		assert_eq!(pantau_ujian(&f.db, f.exam).unwrap().peserta[0].sedang_dibuka, None);
	}

	#[test]
	fn student_screen_matches_what_the_student_sees() {
		let f = setup("layar");
		let ani = masuk(&f, "111");
		answer(&f.db, ani.session_id, &ani.session_token, ani.questions[1].id, "C", None).unwrap();

		let l = layar_siswa(&f.db, ani.session_id).unwrap();
		// Urutan soal dan urutan pilihan sama persis dengan yang diterima halaman siswa.
		assert_eq!(l.soal.iter().map(|s| s.question_id).collect::<Vec<_>>(), ani.questions.iter().map(|q| q.id).collect::<Vec<_>>());
		for (s, q) in l.soal.iter().zip(&ani.questions) {
			assert_eq!(s.options.iter().map(|o| &o.key).collect::<Vec<_>>(), q.options.iter().map(|o| &o.key).collect::<Vec<_>>());
		}
		assert_eq!(l.soal.iter().map(|s| (s.essay, s.nomor)).collect::<Vec<_>>(), [(false, 1), (false, 2), (true, 1)]);
		assert_eq!((l.soal[1].jawaban.as_deref(), l.soal[1].kunci.as_deref()), (Some("C"), Some("B")));
		assert_eq!(l.soal[2].kunci, None, "esai tidak punya kunci pilihan");
	}
}

// Menggabungkan hasil ujian dari database NILUJI laptop lain ke laptop ini, misalnya saat sebuah
// kelas harus pindah laptop di tengah minggu ujian: hasil hari pertama ada di laptop lama,
// hari berikutnya dikerjakan di laptop baru yang mungkin sudah berisi kelas lain.
//
// Yang ditambahkan hanya sesi ujian (jawaban, salinan soal, nilai esai, riwayat keluar halaman)
// dan siswa yang belum ada. Bank soal, jadwal, dan pengaturan laptop ini tidak diubah, dan sesi
// yang sudah ada di laptop ini (ujian + NISN sama) tidak pernah ditimpa.
//
// Ujian dicocokkan lewat token + nama mapel (jadwal dari Paket Sekolah yang sama), atau mapel,
// kelas, jenis, dan judul yang sama. ID soal berbeda di setiap laptop, jadi soal dicocokkan lewat
// isinya dengan Bank Soal laptop ini. Ujian yang jadwal atau soalnya tidak ditemukan dilewati
// seluruhnya dan alasannya dilaporkan.
//
// Pratinjau dan penggabungan memakai jalur yang sama di dalam satu transaksi; pratinjau
// membatalkan transaksinya, jadi isi pratinjau sama persis dengan yang akan ditulis.

use crate::db::{self, Db};
use rusqlite::types::Value as SqlValue;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UjianGabung {
	pub judul: String,
	pub mapel: String,
	pub kelas: Option<String>,
	pub jenis: Option<String>,
	pub sesi_sumber: usize,
	pub sesi_baru: usize,
	pub sesi_sudah_ada: usize,
	// Alasan ujian ini tidak bisa digabung; kosong bila bisa.
	pub masalah: Option<String>
}

// Ringkasan isi satu database, untuk ditampilkan sebelum menggabung atau mengganti data.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IsiData {
	pub sekolah: String,
	pub siswa: i64,
	pub soal: i64,
	pub ujian: i64,
	pub sesi: i64
}

#[cfg(test)]
impl IsiData {
	pub fn kosong(&self) -> bool {
		self.siswa == 0 && self.soal == 0 && self.ujian == 0 && self.sesi == 0
	}
}

pub(crate) fn isi_data(conn: &Connection) -> Result<IsiData, String> {
	let hitung = |table: &str| conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string());
	Ok(IsiData {
		sekolah: conn.query_row("SELECT name FROM school WHERE id = 1", [], |r| r.get(0)).optional().map_err(|e| e.to_string())?.unwrap_or_default(),
		siswa: hitung("students")?,
		soal: hitung("questions")?,
		ujian: hitung("exams")?,
		sesi: hitung("exam_sessions")?
	})
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HasilGabung {
	pub file: String,
	pub isi_file: IsiData,
	pub isi_laptop: IsiData,
	pub ujian: Vec<UjianGabung>,
	pub sesi_baru: usize,
	pub sesi_sudah_ada: usize,
	pub siswa_baru: usize,
	pub gambar_disalin: usize,
	pub gambar_diganti: usize,
	pub gambar_hilang: usize,
	pub peringatan: Vec<String>,
	pub ditulis: bool
}

// Tabel tambahan di file pindahan (.niluji): gambar soal disimpan di dalam file, supaya guru
// cukup memindahkan satu file. Lihat pindah.rs.
pub(crate) const TABEL_GAMBAR: &str = "pindahan_gambar";

// Salinan sementara database sumber. File yang dipilih tidak pernah dibuka langsung, supaya
// file di flashdisk tidak ikut diubah (migrasi struktur, berkas WAL).
pub(crate) struct Sumber {
	conn: Option<Connection>,
	temp_dir: PathBuf,
	pub(crate) uploads: Option<PathBuf>,
	nama: String
}

impl Sumber {
	pub(crate) fn conn(&self) -> &Connection {
		self.conn.as_ref().expect("koneksi sumber sudah ditutup")
	}
}

impl Drop for Sumber {
	fn drop(&mut self) {
		drop(self.conn.take());
		let _ = std::fs::remove_dir_all(&self.temp_dir);
	}
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
	let mut s = path.as_os_str().to_os_string();
	s.push(suffix);
	PathBuf::from(s)
}

pub(crate) fn buka_sumber(data_dir: &Path, path: &str) -> Result<Sumber, String> {
	let p = Path::new(path);
	if p.components().any(|c| matches!(c, Component::ParentDir)) {
		return Err("Lokasi file tidak diizinkan.".to_string());
	}
	if !p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("sqlite") || e.eq_ignore_ascii_case("niluji")) {
		return Err("Pilih file pindahan NILUJI (.niluji), atau cbt.sqlite / file backup dari laptop lain.".to_string());
	}
	if !p.is_file() {
		return Err("File database tidak ditemukan.".to_string());
	}
	let milik_sendiri = data_dir.join("cbt.sqlite");
	if let (Ok(a), Ok(b)) = (p.canonicalize(), milik_sendiri.canonicalize()) {
		if a == b {
			return Err("Itu database laptop ini sendiri. Pilih file dari laptop lain.".to_string());
		}
	}

	let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
	let temp_dir = data_dir.join(format!("gabung-sementara-{nanos}"));
	std::fs::create_dir_all(&temp_dir).map_err(|e| format!("Gagal menyiapkan folder sementara: {e}"))?;
	let mut sumber = Sumber {
		conn: None,
		temp_dir: temp_dir.clone(),
		uploads: p.parent().map(|d| d.join("uploads")).filter(|d| d.is_dir()),
		nama: p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
	};
	let salinan = temp_dir.join("sumber.sqlite");
	std::fs::copy(p, &salinan).map_err(|e| format!("Gagal membaca file: {e}"))?;
	// Database yang disalin saat NILUJI masih terbuka menyimpan perubahan terakhir di berkas -wal.
	let wal = with_suffix(p, "-wal");
	if wal.is_file() {
		std::fs::copy(&wal, with_suffix(&salinan, "-wal")).map_err(|e| format!("Gagal membaca file: {e}"))?;
	}

	let conn = Connection::open(&salinan).map_err(|e| format!("File tidak bisa dibuka: {e}"))?;
	let integrity: String =
		conn.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(|_| "File ini bukan database NILUJI yang valid.".to_string())?;
	if integrity != "ok" {
		return Err("File database rusak, penggabungan dibatalkan.".to_string());
	}
	conn.query_row("SELECT COUNT(*) FROM exam_sessions", [], |r| r.get::<_, i64>(0))
		.map_err(|_| "File ini bukan database NILUJI yang valid.".to_string())?;
	// Samakan struktur dengan versi aplikasi ini (file dari versi lama mungkin belum punya kolom baru).
	db::migrate(&conn).map_err(|e| format!("Gagal menyesuaikan struktur file: {e}"))?;
	let ada_gambar: bool = conn
		.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)", [TABEL_GAMBAR], |r| r.get(0))
		.map_err(|e| e.to_string())?;
	if ada_gambar {
		let uploads = temp_dir.join("uploads");
		std::fs::create_dir_all(&uploads).map_err(|e| format!("Gagal menyiapkan folder sementara: {e}"))?;
		let mut stmt = conn.prepare(&format!("SELECT nama, isi FROM {TABEL_GAMBAR}")).map_err(|e| e.to_string())?;
		let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))).map_err(|e| e.to_string())?;
		for row in rows {
			let (nama, isi) = row.map_err(|e| e.to_string())?;
			// Hanya nama file polos; isi file pindahan tidak boleh menulis di luar folder sementara.
			if nama.is_empty() || nama.contains(['/', '\\', ':']) || nama.contains("..") {
				continue;
			}
			std::fs::write(uploads.join(&nama), isi).map_err(|e| format!("Gagal membaca gambar dari file: {e}"))?;
		}
		drop(stmt);
		sumber.uploads = Some(uploads);
	}
	sumber.conn = Some(conn);
	Ok(sumber)
}

fn kolom(conn: &Connection, table: &str) -> Result<Vec<String>, String> {
	let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})")).map_err(|e| e.to_string())?;
	let cols = stmt.query_map([], |r| r.get::<_, String>(1)).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>();
	cols.map_err(|e| e.to_string())
}

// Kolom yang ada di kedua database, tanpa kolom yang dikecualikan (mis. id otomatis).
fn kolom_bersama(src: &Connection, dst: &Connection, table: &str, kecuali: &[&str]) -> Result<Vec<String>, String> {
	let dst_cols: HashSet<String> = kolom(dst, table)?.into_iter().collect();
	Ok(kolom(src, table)?.into_iter().filter(|c| dst_cols.contains(c) && !kecuali.contains(&c.as_str())).collect())
}

fn baca_baris(conn: &Connection, table: &str, cols: &[String], filter: &str, arg: i64) -> Result<Vec<Vec<SqlValue>>, String> {
	let sql = format!("SELECT {} FROM {table} WHERE {filter} = ?1", cols.join(", "));
	let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
	let rows = stmt
		.query_map([arg], |r| (0..cols.len()).map(|i| r.get::<_, SqlValue>(i)).collect::<rusqlite::Result<Vec<_>>>())
		.map_err(|e| e.to_string())?
		.collect::<Result<Vec<_>, _>>();
	rows.map_err(|e| e.to_string())
}

fn sisipkan(conn: &Connection, table: &str, cols: &[String], values: Vec<SqlValue>) -> Result<i64, String> {
	let tanda = vec!["?"; cols.len()].join(", ");
	conn.execute(&format!("INSERT INTO {table} ({}) VALUES ({tanda})", cols.join(", ")), params_from_iter(values))
		.map_err(|e| format!("Gagal menulis {table}: {e}"))?;
	Ok(conn.last_insert_rowid())
}

fn idx(cols: &[String], name: &str) -> Option<usize> {
	cols.iter().position(|c| c == name)
}

fn as_i64(v: &SqlValue) -> Option<i64> {
	match v {
		SqlValue::Integer(i) => Some(*i),
		SqlValue::Text(t) => t.trim().parse().ok(),
		_ => None
	}
}

fn parse_ids(text: &str) -> Vec<i64> {
	text.split(',').filter_map(|s| s.trim().parse().ok()).collect()
}

struct UjianSumber {
	id: i64,
	judul: String,
	mapel: String,
	kelas: Option<String>,
	jenis: Option<String>,
	token: String,
	sesi: usize
}

struct SoalSumber {
	text: String,
	question_type: String,
	answer_key: Option<String>
}

fn cari_ujian_tujuan(dst: &Connection, u: &UjianSumber) -> Result<Result<(i64, i64), String>, String> {
	let by_token: Option<(i64, i64)> = dst
		.query_row(
			"SELECT e.id, e.subject_id FROM exams e JOIN subjects s ON s.id = e.subject_id WHERE e.token = ?1 AND s.name = ?2",
			params![u.token, u.mapel],
			|r| Ok((r.get(0)?, r.get(1)?))
		)
		.optional()
		.map_err(|e| e.to_string())?;
	if let Some(found) = by_token {
		return Ok(Ok(found));
	}
	let mut stmt = dst
		.prepare(
			"SELECT e.id, e.subject_id FROM exams e JOIN subjects s ON s.id = e.subject_id
			 WHERE s.name = ?1 AND COALESCE(e.class, '') = COALESCE(?2, '') AND COALESCE(e.jenis, '') = COALESCE(?3, '') AND e.title = ?4"
		)
		.map_err(|e| e.to_string())?;
	let found = stmt
		.query_map(params![u.mapel, u.kelas, u.jenis, u.judul], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
		.map_err(|e| e.to_string())?
		.collect::<Result<Vec<_>, _>>()
		.map_err(|e| e.to_string())?;
	Ok(match found.as_slice() {
		[one] => Ok(*one),
		[] => Err("Jadwal ujian ini belum ada di laptop ini. Tarik Paket Sekolah kelas ini (atau buat jadwal yang sama) dulu.".to_string()),
		_ => Err("Ada lebih dari satu jadwal yang cocok di laptop ini, jadi tujuannya tidak bisa dipastikan.".to_string())
	})
}

// Isi soal sumber: dari salinan soal di sesi (yang dikerjakan siswa), atau dari Bank Soal sumber.
fn soal_sumber(src: &Connection, exam_id: i64, question_id: i64) -> Result<Option<SoalSumber>, String> {
	let snapshot = src
		.query_row(
			"SELECT q.question_text, q.question_type, q.answer_key FROM exam_session_questions q
			 JOIN exam_sessions es ON es.id = q.session_id WHERE es.exam_id = ?1 AND q.question_id = ?2 LIMIT 1",
			params![exam_id, question_id],
			|r| Ok(SoalSumber { text: r.get(0)?, question_type: r.get(1)?, answer_key: r.get(2)? })
		)
		.optional()
		.map_err(|e| e.to_string())?;
	if snapshot.is_some() {
		return Ok(snapshot);
	}
	src.query_row(
		"SELECT question_text, question_type, answer_key FROM questions WHERE id = ?1",
		[question_id],
		|r| Ok(SoalSumber { text: r.get(0)?, question_type: r.get(1)?, answer_key: r.get(2)? })
	)
	.optional()
	.map_err(|e| e.to_string())
}

// Memetakan setiap soal sumber ke soal di Bank Soal laptop ini yang isinya sama. Soal kembar
// (teks sama persis) dipasangkan satu-satu sesuai urutan, supaya tidak menumpuk di satu soal.
fn petakan_soal(
	src: &Connection,
	dst: &Connection,
	exam_src: &UjianSumber,
	subject_dst: i64
) -> Result<Result<HashMap<i64, i64>, String>, String> {
	let mut ids: BTreeSet<i64> = BTreeSet::new();
	{
		let mut stmt = src
			.prepare(
				"SELECT q.question_id FROM exam_session_questions q JOIN exam_sessions es ON es.id = q.session_id WHERE es.exam_id = ?1
				 UNION SELECT a.question_id FROM exam_answers a JOIN exam_sessions es ON es.id = a.session_id WHERE es.exam_id = ?1"
			)
			.map_err(|e| e.to_string())?;
		for id in stmt.query_map([exam_src.id], |r| r.get::<_, i64>(0)).map_err(|e| e.to_string())? {
			ids.insert(id.map_err(|e| e.to_string())?);
		}
		let mut stmt = src.prepare("SELECT question_ids FROM exam_sessions WHERE exam_id = ?1").map_err(|e| e.to_string())?;
		for text in stmt.query_map([exam_src.id], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())? {
			ids.extend(parse_ids(&text.map_err(|e| e.to_string())?));
		}
	}

	let mut stmt = dst
		.prepare("SELECT id, class, jenis, answer_key FROM questions WHERE subject_id = ?1 AND question_type = ?2 AND TRIM(question_text) = TRIM(?3) ORDER BY id")
		.map_err(|e| e.to_string())?;
	let mut peta = HashMap::new();
	let mut terpakai = HashSet::new();
	let mut hilang = 0;
	for id in ids {
		let Some(soal) = soal_sumber(src, exam_src.id, id)? else {
			hilang += 1;
			continue;
		};
		let kandidat = stmt
			.query_map(params![subject_dst, soal.question_type, soal.text], |r| {
				Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?))
			})
			.map_err(|e| e.to_string())?
			.collect::<Result<Vec<_>, _>>()
			.map_err(|e| e.to_string())?;
		let nilai = |k: &&(i64, Option<String>, Option<String>, Option<String>)| {
			let (_, kelas, jenis, kunci) = *k;
			2 * u8::from(kelas.as_deref().unwrap_or("") == exam_src.kelas.as_deref().unwrap_or(""))
				+ 2 * u8::from(jenis.as_deref().unwrap_or("") == exam_src.jenis.as_deref().unwrap_or(""))
				+ u8::from(kunci.as_deref().unwrap_or("").trim() == soal.answer_key.as_deref().unwrap_or("").trim())
		};
		let terbaik = kandidat
			.iter()
			.filter(|k| !terpakai.contains(&k.0))
			.max_by_key(|k| (nilai(k), std::cmp::Reverse(k.0)))
			.or_else(|| kandidat.iter().max_by_key(|k| (nilai(k), std::cmp::Reverse(k.0))));
		match terbaik {
			Some(k) => {
				terpakai.insert(k.0);
				peta.insert(id, k.0);
			}
			None => hilang += 1
		}
	}
	if hilang > 0 {
		return Ok(Err(format!(
			"{hilang} soal tidak ditemukan di Bank Soal laptop ini (soalnya berbeda). Tarik paket soal yang sama dengan laptop asal dulu."
		)));
	}
	Ok(Ok(peta))
}

#[derive(Default)]
struct Gambar {
	salin: HashMap<String, PathBuf>,
	diganti: HashSet<String>,
	hilang: HashSet<String>
}

impl Gambar {
	// Gambar di salinan soal sesi memakai nama file laptop asal. Bila file itu tidak ada di laptop
	// ini, salin dari folder `uploads` di samping file sumber; bila tidak ada juga, pakai gambar
	// soal yang sama di Bank Soal laptop ini.
	fn atur(&mut self, nama: Option<String>, uploads_dst: &Path, uploads_src: Option<&Path>, pengganti: Option<String>) -> Option<String> {
		let nama = nama.filter(|n| !n.trim().is_empty())?;
		let file = nama.strip_prefix("uploads/").unwrap_or(&nama).to_string();
		if file.contains(['/', '\\', ':']) {
			self.hilang.insert(nama.clone());
			return Some(nama);
		}
		if uploads_dst.join(&file).is_file() || self.salin.contains_key(&file) {
			return Some(nama);
		}
		if let Some(src) = uploads_src.map(|d| d.join(&file)).filter(|p| p.is_file()) {
			self.salin.insert(file, src);
			return Some(nama);
		}
		if let Some(p) = pengganti.filter(|p| !p.trim().is_empty()) {
			self.diganti.insert(nama);
			return Some(p);
		}
		self.hilang.insert(nama.clone());
		Some(nama)
	}
}

fn text_of(v: &SqlValue) -> Option<String> {
	match v {
		SqlValue::Text(t) => Some(t.clone()),
		_ => None
	}
}

fn proses(src: &Sumber, dst: &Connection, uploads_dst: &Path) -> Result<(HasilGabung, Gambar), String> {
	let s = src.conn();
	let mut hasil = HasilGabung {
		file: src.nama.clone(),
		isi_file: isi_data(s)?,
		isi_laptop: isi_data(dst)?,
		ujian: Vec::new(),
		sesi_baru: 0,
		sesi_sudah_ada: 0,
		siswa_baru: 0,
		gambar_disalin: 0,
		gambar_diganti: 0,
		gambar_hilang: 0,
		peringatan: Vec::new(),
		ditulis: false
	};
	let mut gambar = Gambar::default();

	let col_sesi = kolom_bersama(s, dst, "exam_sessions", &["id"])?;
	let col_soal = kolom_bersama(s, dst, "exam_session_questions", &[])?;
	let col_jawab = kolom_bersama(s, dst, "exam_answers", &[])?;
	let col_event = kolom_bersama(s, dst, "exam_session_events", &["id"])?;
	let col_siswa = kolom_bersama(s, dst, "students", &["id"])?;
	let (Some(i_exam), Some(i_nisn), Some(i_name), Some(i_qids), Some(i_submitted)) = (
		idx(&col_sesi, "exam_id"),
		idx(&col_sesi, "student_nisn"),
		idx(&col_sesi, "student_name"),
		idx(&col_sesi, "question_ids"),
		idx(&col_sesi, "submitted_at")
	) else {
		return Err("Struktur tabel sesi ujian tidak dikenali.".to_string());
	};
	let i_current = idx(&col_sesi, "current_question_id");
	let (Some(q_session), Some(q_question)) = (idx(&col_soal, "session_id"), idx(&col_soal, "question_id")) else {
		return Err("Struktur tabel salinan soal tidak dikenali.".to_string());
	};
	let (q_image, q_options) = (idx(&col_soal, "image"), idx(&col_soal, "options_json"));
	let (Some(a_session), Some(a_question)) = (idx(&col_jawab, "session_id"), idx(&col_jawab, "question_id")) else {
		return Err("Struktur tabel jawaban tidak dikenali.".to_string());
	};
	let e_session = idx(&col_event, "session_id");

	let ujian: Vec<UjianSumber> = {
		let mut stmt = s
			.prepare(
				"SELECT e.id, e.title, sub.name, e.class, e.jenis, e.token, COUNT(es.id) FROM exams e
				 JOIN subjects sub ON sub.id = e.subject_id JOIN exam_sessions es ON es.exam_id = e.id
				 GROUP BY e.id ORDER BY e.class, sub.name, e.title"
			)
			.map_err(|e| e.to_string())?;
		let rows = stmt
			.query_map([], |r| {
				Ok(UjianSumber {
					id: r.get(0)?,
					judul: r.get(1)?,
					mapel: r.get(2)?,
					kelas: r.get(3)?,
					jenis: r.get(4)?,
					token: r.get(5)?,
					sesi: r.get::<_, i64>(6)? as usize
				})
			})
			.map_err(|e| e.to_string())?
			.collect::<Result<Vec<_>, _>>();
		rows.map_err(|e| e.to_string())?
	};

	for u in &ujian {
		let mut laporan = UjianGabung {
			judul: u.judul.clone(),
			mapel: u.mapel.clone(),
			kelas: u.kelas.clone(),
			jenis: u.jenis.clone(),
			sesi_sumber: u.sesi,
			sesi_baru: 0,
			sesi_sudah_ada: 0,
			masalah: None
		};
		let (exam_dst, subject_dst) = match cari_ujian_tujuan(dst, u)? {
			Ok(found) => found,
			Err(alasan) => {
				laporan.masalah = Some(alasan);
				hasil.ujian.push(laporan);
				continue;
			}
		};
		let peta = match petakan_soal(s, dst, u, subject_dst)? {
			Ok(peta) => peta,
			Err(alasan) => {
				laporan.masalah = Some(alasan);
				hasil.ujian.push(laporan);
				continue;
			}
		};
		let map_id = |v: &SqlValue| as_i64(v).and_then(|id| peta.get(&id).copied());

		let mut sesi_stmt = s.prepare("SELECT id FROM exam_sessions WHERE exam_id = ?1 ORDER BY id").map_err(|e| e.to_string())?;
		let sesi_ids = sesi_stmt
			.query_map([u.id], |r| r.get::<_, i64>(0))
			.map_err(|e| e.to_string())?
			.collect::<Result<Vec<_>, _>>()
			.map_err(|e| e.to_string())?;

		for sesi_id in sesi_ids {
			let Some(mut row) = baca_baris(s, "exam_sessions", &col_sesi, "id", sesi_id)?.pop() else {
				continue;
			};
			let nisn = text_of(&row[i_nisn]).unwrap_or_default();
			let nama = text_of(&row[i_name]).unwrap_or_default();
			let ada: Option<Option<i64>> = dst
				.query_row("SELECT submitted_at FROM exam_sessions WHERE exam_id = ?1 AND student_nisn = ?2", params![exam_dst, nisn], |r| r.get(0))
				.optional()
				.map_err(|e| e.to_string())?;
			if let Some(submitted_dst) = ada {
				laporan.sesi_sudah_ada += 1;
				let submitted_src = !matches!(row[i_submitted], SqlValue::Null);
				if submitted_src && submitted_dst.is_none() {
					hasil.peringatan.push(format!(
						"{nama} ({nisn}), {} kelas {}: sudah punya sesi yang belum selesai di laptop ini. Sesi dari file tidak dipakai; cek di Pantau atau Hasil.",
						u.mapel,
						u.kelas.as_deref().unwrap_or("-")
					));
				}
				continue;
			}

			row[i_exam] = SqlValue::Integer(exam_dst);
			let ids = text_of(&row[i_qids]).map(|t| parse_ids(&t)).unwrap_or_default();
			row[i_qids] = SqlValue::Text(ids.iter().filter_map(|id| peta.get(id)).map(i64::to_string).collect::<Vec<_>>().join(","));
			if let Some(i) = i_current {
				row[i] = map_id(&row[i]).map_or(SqlValue::Null, SqlValue::Integer);
			}
			let sesi_baru = sisipkan(dst, "exam_sessions", &col_sesi, row)?;

			for mut q in baca_baris(s, "exam_session_questions", &col_soal, "session_id", sesi_id)? {
				let Some(qid_dst) = map_id(&q[q_question]) else { continue };
				q[q_session] = SqlValue::Integer(sesi_baru);
				q[q_question] = SqlValue::Integer(qid_dst);
				if let Some(i) = q_image {
					let pengganti: Option<String> =
						dst.query_row("SELECT image FROM questions WHERE id = ?1", [qid_dst], |r| r.get(0)).optional().map_err(|e| e.to_string())?.flatten();
					q[i] = gambar.atur(text_of(&q[i]), uploads_dst, src.uploads.as_deref(), pengganti).map_or(SqlValue::Null, SqlValue::Text);
				}
				if let Some(i) = q_options {
					if let Some(mut opsi) = text_of(&q[i]).and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
						if let Some(list) = opsi.as_array_mut() {
							for o in list.iter_mut() {
								let key = o.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
								let nama = o.get("image").and_then(Value::as_str).map(str::to_string);
								if nama.is_none() {
									continue;
								}
								let pengganti: Option<String> = dst
									.query_row("SELECT image FROM question_options WHERE question_id = ?1 AND option_key = ?2", params![qid_dst, key], |r| r.get(0))
									.optional()
									.map_err(|e| e.to_string())?
									.flatten();
								if let Some(baru) = gambar.atur(nama, uploads_dst, src.uploads.as_deref(), pengganti) {
									o["image"] = Value::String(baru);
								}
							}
						}
						q[i] = SqlValue::Text(opsi.to_string());
					}
				}
				sisipkan(dst, "exam_session_questions", &col_soal, q)?;
			}
			for mut a in baca_baris(s, "exam_answers", &col_jawab, "session_id", sesi_id)? {
				let Some(qid_dst) = map_id(&a[a_question]) else { continue };
				a[a_session] = SqlValue::Integer(sesi_baru);
				a[a_question] = SqlValue::Integer(qid_dst);
				sisipkan(dst, "exam_answers", &col_jawab, a)?;
			}
			if let Some(i) = e_session {
				for mut ev in baca_baris(s, "exam_session_events", &col_event, "session_id", sesi_id)? {
					ev[i] = SqlValue::Integer(sesi_baru);
					sisipkan(dst, "exam_session_events", &col_event, ev)?;
				}
			}

			let siswa_ada: bool =
				dst.query_row("SELECT EXISTS(SELECT 1 FROM students WHERE nisn = ?1)", [&nisn], |r| r.get(0)).map_err(|e| e.to_string())?;
			if !siswa_ada {
				let sql = format!("SELECT {} FROM students WHERE nisn = ?1", col_siswa.join(", "));
				let baris: Option<Vec<SqlValue>> = s
					.query_row(&sql, [&nisn], |r| (0..col_siswa.len()).map(|i| r.get::<_, SqlValue>(i)).collect())
					.optional()
					.map_err(|e| e.to_string())?;
				if let Some(baris) = baris {
					sisipkan(dst, "students", &col_siswa, baris)?;
					hasil.siswa_baru += 1;
				}
			}
			laporan.sesi_baru += 1;
		}
		hasil.sesi_baru += laporan.sesi_baru;
		hasil.sesi_sudah_ada += laporan.sesi_sudah_ada;
		hasil.ujian.push(laporan);
	}

	hasil.gambar_disalin = gambar.salin.len();
	hasil.gambar_diganti = gambar.diganti.len();
	hasil.gambar_hilang = gambar.hilang.len();
	if hasil.gambar_hilang > 0 {
		hasil.peringatan.push(format!(
			"{} gambar soal tidak ikut terbawa. Nilai dan jawaban tetap utuh; hanya gambarnya tidak tampil di rincian jawaban. Agar ikut, pilih cbt.sqlite dari folder data yang disalin utuh (bersama folder uploads).",
			hasil.gambar_hilang
		));
	}
	Ok((hasil, gambar))
}

fn jalankan(db: &Db, data_dir: &Path, uploads_dir: &Path, path: &str, tulis: bool) -> Result<HasilGabung, String> {
	let sumber = buka_sumber(data_dir, path)?;
	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	let (mut hasil, gambar) = proses(&sumber, &tx, uploads_dir)?;
	if !tulis || hasil.sesi_baru == 0 {
		// Pratinjau: transaksi dibatalkan saat `tx` dilepas.
		return Ok(hasil);
	}
	if !gambar.salin.is_empty() {
		std::fs::create_dir_all(uploads_dir).map_err(|e| format!("Gagal membuat folder gambar: {e}"))?;
		for (file, src) in &gambar.salin {
			let dest = uploads_dir.join(file);
			if !dest.exists() {
				std::fs::copy(src, &dest).map_err(|e| format!("Gagal menyalin gambar {file}: {e}"))?;
			}
		}
	}
	tx.commit().map_err(|e| format!("Gagal menyimpan penggabungan: {e}"))?;
	hasil.ditulis = true;
	Ok(hasil)
}

// Pratinjau: apa yang akan ditambahkan, tanpa mengubah apa pun.
pub fn rencana(db: &Db, data_dir: &Path, uploads_dir: &Path, path: &str) -> Result<HasilGabung, String> {
	jalankan(db, data_dir, uploads_dir, path, false)
}

// Menggabungkan. Kondisi laptop ini dicadangkan lebih dulu, jadi penggabungan masih bisa
// dibatalkan lewat Pulihkan › "Sebelum perubahan".
pub fn gabungkan(db: &Db, data_dir: &Path, uploads_dir: &Path, path: &str) -> Result<HasilGabung, String> {
	let cek = rencana(db, data_dir, uploads_dir, path)?;
	if cek.sesi_baru == 0 {
		return Ok(cek);
	}
	crate::backup::backup_before_change(db, data_dir)?;
	jalankan(db, data_dir, uploads_dir, path, true)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn temp_dir(tag: &str) -> PathBuf {
		let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
		std::env::temp_dir().join(format!("niluji_gabung_{tag}_{}_{nanos}", std::process::id()))
	}

	// Satu laptop berisi mapel IPAS kelas 4 (2 soal, satu bergambar) dan jadwal SAS bertoken IPAS4A.
	// `geser` menambah soal lain lebih dulu supaya ID soal berbeda antarlaptop, seperti aslinya.
	fn laptop(tag: &str, geser: usize, teks_soal_2: &str) -> (Db, PathBuf) {
		let dir = temp_dir(tag);
		let db = db::open(&dir);
		{
			let conn = db.lock().unwrap();
			let sid: i64 = conn.query_row("SELECT id FROM subjects WHERE name = 'IPAS (Ilmu Pengetahuan Alam dan Sosial)'", [], |r| r.get(0)).unwrap();
			for i in 0..geser {
				conn.execute("INSERT INTO questions (subject_id, class, jenis, question_text, question_type, score) VALUES (?1, '5', 'SAS', ?2, 'essay', 1)", params![sid, format!("lain {i}")])
					.unwrap();
			}
			conn.execute(
				"INSERT INTO questions (subject_id, class, jenis, question_text, question_type, answer_key, score, image) VALUES (?1, '4', 'SAS', 'Hewan apa ini?', 'multiple_choice', 'A', 1, ?2)",
				params![sid, format!("uploads/{tag}-kucing.png")]
			)
			.unwrap();
			let q1 = conn.last_insert_rowid();
			conn.execute("INSERT INTO question_options (question_id, option_key, option_text, is_correct) VALUES (?1, 'A', 'Kucing', 1), (?1, 'B', 'Anjing', 0)", [q1]).unwrap();
			conn.execute("INSERT INTO questions (subject_id, class, jenis, question_text, question_type, score) VALUES (?1, '4', 'SAS', ?2, 'essay', 2)", params![sid, teks_soal_2])
				.unwrap();
			conn.execute(
				"INSERT INTO exams (subject_id, class, jenis, title, duration, question_count, token) VALUES (?1, '4', 'SAS', 'SAS IPAS 4', 90, 2, 'IPAS4A')",
				[sid]
			)
			.unwrap();
		}
		std::fs::create_dir_all(dir.join("uploads")).unwrap();
		std::fs::write(dir.join("uploads").join(format!("{tag}-kucing.png")), b"png").unwrap();
		(db, dir)
	}

	fn ids(db: &Db) -> (i64, i64, i64) {
		let conn = db.lock().unwrap();
		let exam: i64 = conn.query_row("SELECT id FROM exams WHERE token = 'IPAS4A'", [], |r| r.get(0)).unwrap();
		let q1: i64 = conn.query_row("SELECT id FROM questions WHERE question_text = 'Hewan apa ini?'", [], |r| r.get(0)).unwrap();
		let q2: i64 = conn.query_row("SELECT id FROM questions WHERE class = '4' AND question_type = 'essay'", [], |r| r.get(0)).unwrap();
		(exam, q1, q2)
	}

	// Satu siswa sudah mengerjakan dan dinilai di laptop asal.
	fn ujian_hari_pertama(db: &Db) {
		let (exam, q1, q2) = ids(db);
		let conn = db.lock().unwrap();
		conn.execute("INSERT INTO students (nisn, name, class, pin) VALUES ('111', 'Ani', '4', '123456')", []).unwrap();
		conn.execute(
			"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at, submitted_at, score, current_question_id) VALUES (?1, '111', 'Ani', ?2, 100, 200, 85.5, ?3)",
			params![exam, format!("{q2},{q1}"), q1]
		)
		.unwrap();
		let sesi = conn.last_insert_rowid();
		crate::exam_session::snapshot_session(&conn, sesi, &[q2, q1]).unwrap();
		conn.execute("INSERT INTO exam_answers (session_id, question_id, option_key) VALUES (?1, ?2, 'A')", params![sesi, q1]).unwrap();
		conn.execute("INSERT INTO exam_answers (session_id, question_id, option_key, essay_score) VALUES (?1, ?2, 'Fotosintesis', 2)", params![sesi, q2]).unwrap();
		conn.execute("INSERT INTO exam_session_events (session_id, kind, at, duration) VALUES (?1, 'leave', 150, 5)", [sesi]).unwrap();
	}

	fn hitung(db: &Db, sql: &str) -> i64 {
		db.lock().unwrap().query_row(sql, [], |r| r.get(0)).unwrap()
	}

	fn bersihkan(items: Vec<(Db, PathBuf)>) {
		for (db, dir) in items {
			drop(db);
			let _ = std::fs::remove_dir_all(dir);
		}
	}

	#[test]
	fn results_move_to_a_laptop_with_other_ids_and_twice_is_harmless() {
		let (asal, dir_asal) = laptop("asal", 0, "Apa itu fotosintesis?");
		ujian_hari_pertama(&asal);
		let (tujuan, dir_tujuan) = laptop("tujuan", 3, "Apa itu fotosintesis?");
		let file = dir_asal.join("cbt.sqlite").to_string_lossy().to_string();
		let uploads = dir_tujuan.join("uploads");

		let pratinjau = rencana(&tujuan, &dir_tujuan, &uploads, &file).unwrap();
		assert_eq!((pratinjau.sesi_baru, pratinjau.siswa_baru, pratinjau.ditulis), (1, 1, false));
		assert_eq!(pratinjau.gambar_disalin, 1);
		assert_eq!(hitung(&tujuan, "SELECT COUNT(*) FROM exam_sessions"), 0, "pratinjau tidak menulis apa pun");

		let hasil = gabungkan(&tujuan, &dir_tujuan, &uploads, &file).unwrap();
		assert!(hasil.ditulis);
		assert_eq!(hasil.sesi_baru, 1);
		let (exam, q1, q2) = ids(&tujuan);
		let (exam_id, qids, score, current): (i64, String, f64, i64) = tujuan
			.lock()
			.unwrap()
			.query_row("SELECT exam_id, question_ids, score, current_question_id FROM exam_sessions WHERE student_nisn = '111'", [], |r| {
				Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
			})
			.unwrap();
		assert_eq!((exam_id, qids, score, current), (exam, format!("{q2},{q1}"), 85.5, q1), "ID ujian dan soal dipetakan ke laptop tujuan");
		assert_eq!(hitung(&tujuan, &format!("SELECT CAST(essay_score AS INTEGER) FROM exam_answers WHERE question_id = {q2}")), 2);
		assert_eq!(hitung(&tujuan, &format!("SELECT COUNT(*) FROM exam_session_questions WHERE question_id IN ({q1}, {q2})")), 2);
		assert_eq!(hitung(&tujuan, "SELECT COUNT(*) FROM exam_session_events"), 1);
		assert_eq!(hitung(&tujuan, "SELECT COUNT(*) FROM students WHERE nisn = '111' AND pin = '123456'"), 1);
		assert!(uploads.join("asal-kucing.png").is_file(), "gambar dari folder uploads asal ikut disalin");
		assert!(crate::backup::list_backups(&dir_tujuan).unwrap().iter().any(|b| b.kind == "sebelum-perubahan"));

		let lagi = gabungkan(&tujuan, &dir_tujuan, &uploads, &file).unwrap();
		assert_eq!((lagi.sesi_baru, lagi.sesi_sudah_ada, lagi.ditulis), (0, 1, false));
		assert_eq!(hitung(&tujuan, "SELECT COUNT(*) FROM exam_sessions"), 1);
		bersihkan(vec![(asal, dir_asal), (tujuan, dir_tujuan)]);
	}

	#[test]
	fn missing_images_fall_back_to_the_same_question_on_this_laptop() {
		let (asal, dir_asal) = laptop("asal2", 0, "Apa itu fotosintesis?");
		ujian_hari_pertama(&asal);
		std::fs::remove_dir_all(dir_asal.join("uploads")).unwrap();
		let (tujuan, dir_tujuan) = laptop("tujuan2", 0, "Apa itu fotosintesis?");
		let file = dir_asal.join("cbt.sqlite").to_string_lossy().to_string();
		let hasil = gabungkan(&tujuan, &dir_tujuan, &dir_tujuan.join("uploads"), &file).unwrap();
		assert_eq!((hasil.gambar_disalin, hasil.gambar_diganti, hasil.gambar_hilang), (0, 1, 0));
		let image: String = tujuan.lock().unwrap().query_row("SELECT image FROM exam_session_questions WHERE image IS NOT NULL", [], |r| r.get(0)).unwrap();
		assert_eq!(image, "uploads/tujuan2-kucing.png");
		bersihkan(vec![(asal, dir_asal), (tujuan, dir_tujuan)]);
	}

	#[test]
	fn exams_without_a_schedule_or_with_different_questions_are_skipped_whole() {
		let (asal, dir_asal) = laptop("asal3", 0, "Apa itu fotosintesis?");
		ujian_hari_pertama(&asal);
		let file = dir_asal.join("cbt.sqlite").to_string_lossy().to_string();

		let (beda, dir_beda) = laptop("beda", 0, "Sebutkan bagian tumbuhan!");
		let hasil = gabungkan(&beda, &dir_beda, &dir_beda.join("uploads"), &file).unwrap();
		assert_eq!(hasil.sesi_baru, 0);
		assert!(hasil.ujian[0].masalah.as_deref().unwrap().starts_with("1 soal tidak ditemukan"));
		assert_eq!(hitung(&beda, "SELECT COUNT(*) FROM exam_sessions"), 0);

		let dir_kosong = temp_dir("kosong");
		let kosong = db::open(&dir_kosong);
		let hasil = gabungkan(&kosong, &dir_kosong, &dir_kosong.join("uploads"), &file).unwrap();
		assert!(hasil.ujian[0].masalah.as_deref().unwrap().starts_with("Jadwal ujian ini belum ada"));
		assert_eq!(hitung(&kosong, "SELECT COUNT(*) FROM exam_sessions"), 0);
		bersihkan(vec![(asal, dir_asal), (beda, dir_beda), (kosong, dir_kosong)]);
	}

	#[test]
	fn an_existing_session_on_this_laptop_is_never_overwritten() {
		let (asal, dir_asal) = laptop("asal4", 0, "Apa itu fotosintesis?");
		ujian_hari_pertama(&asal);
		let (tujuan, dir_tujuan) = laptop("tujuan4", 0, "Apa itu fotosintesis?");
		let (exam, q1, _) = ids(&tujuan);
		tujuan
			.lock()
			.unwrap()
			.execute("INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at) VALUES (?1, '111', 'Ani', ?2, 300)", params![exam, q1.to_string()])
			.unwrap();
		let file = dir_asal.join("cbt.sqlite").to_string_lossy().to_string();
		let hasil = gabungkan(&tujuan, &dir_tujuan, &dir_tujuan.join("uploads"), &file).unwrap();
		assert_eq!((hasil.sesi_baru, hasil.sesi_sudah_ada), (0, 1));
		assert_eq!(hasil.peringatan.len(), 1, "sesi yang belum selesai di laptop ini dilaporkan");
		assert_eq!(hitung(&tujuan, "SELECT started_at FROM exam_sessions"), 300);
		bersihkan(vec![(asal, dir_asal), (tujuan, dir_tujuan)]);
	}

	#[test]
	fn only_other_niluji_databases_are_accepted() {
		let (db_ini, dir) = laptop("sendiri", 0, "x");
		let uploads = dir.join("uploads");
		let sendiri = dir.join("cbt.sqlite").to_string_lossy().to_string();
		assert!(rencana(&db_ini, &dir, &uploads, &sendiri).unwrap_err().contains("laptop ini sendiri"));
		let bukan = dir.join("catatan.txt");
		std::fs::write(&bukan, "x").unwrap();
		assert!(rencana(&db_ini, &dir, &uploads, &bukan.to_string_lossy()).is_err());
		let palsu = dir.join("palsu.sqlite");
		std::fs::write(&palsu, "bukan database").unwrap();
		assert!(rencana(&db_ini, &dir, &uploads, &palsu.to_string_lossy()).is_err());
		assert!(!std::fs::read_dir(&dir).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("gabung-sementara")), "folder sementara dibersihkan");
		bersihkan(vec![(db_ini, dir)]);
	}
}

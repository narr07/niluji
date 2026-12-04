// Paket sekolah: semua yang dibutuhkan satu sekolah untuk satu kelas dan satu jenis ujian (mis.
// SAS): soal per mata pelajaran dan jadwal ujiannya, ditambah siswanya yang diambil langsung dari
// Google Sheet data siswa saat guru menarik paket. Admin mempublikasikan paket ke repo bank soal.
//
// Susunan di repo:
//   paket-sekolah/<kecamatan>/<gugus>/<sekolah>/kelas_<k>/<jenis>/
//     paket.json               sekolah, kelas, jenis, daftar mapel, dan jadwal ujian
//     soal/<mapel>/soal.md     soal per mapel, format sama dengan bank soal gugus
//     soal/<mapel>/gambar/     gambar soal
//
// Nama dan NISN siswa tidak pernah ditulis ke repo bank soal: siswa selalu dibaca dari Google
// Sheet sumbernya, baik oleh admin (untuk pratinjau) maupun oleh guru (saat menarik).

use crate::bank_soal::{now_secs, GitHub, Katalog, KATALOG_PATH, SEMUA_GUGUS};
use crate::db::Db;
use crate::exams::NilaiEsai;
use crate::export::{render_paket, slugify};
use crate::students::{baca_sumber_siswa, SiswaSumber};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const PAKET_SEKOLAH_DIR: &str = "paket-sekolah";
const INFO_FILE: &str = "paket.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PaketSekolahEntry {
	pub kecamatan: String,
	pub gugus: String,
	pub sekolah: String,
	pub kelas: String,
	pub jenis: String,
	pub folder: String,
	pub siswa: usize,
	pub mapel: usize,
	pub jadwal: usize,
	pub diperbarui: u64
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaketSekolahRequest {
	pub kecamatan: String,
	pub gugus: String,
	// Nama sekolah persis seperti di kolom sekolah data siswa admin.
	pub sekolah: String,
	pub kelas: String,
	pub jenis: String
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JadwalPaket {
	pub mapel_kode: String,
	pub mapel_nama: String,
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
	pub nilai_esai: Option<NilaiEsai>
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SiswaPaket {
	pub nisn: String,
	pub name: String,
	pub class: Option<String>,
	pub rombel: Option<String>
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MapelPaket {
	pub kode: String,
	pub nama: String,
	// Relatif terhadap folder paket, mis. "soal/ipas".
	pub folder: String,
	pub pg: usize,
	pub esai: usize,
	pub gambar: usize
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RencanaPaketSekolah {
	pub sekolah: String,
	pub kelas: String,
	pub folder: String,
	pub menggantikan: bool,
	pub mapel: Vec<MapelPaket>,
	pub jadwal: Vec<JadwalPaket>,
	pub siswa: Vec<SiswaPaket>,
	pub peringatan: Vec<String>
}

// Isi paket.json: hanya yang aman dibaca siapa saja.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PaketSekolahInfo<'a> {
	versi: u32,
	kecamatan: &'a str,
	gugus: &'a str,
	sekolah: &'a str,
	kelas: &'a str,
	jenis: &'a str,
	diperbarui: u64,
	mapel: &'a [MapelPaket],
	jumlah_siswa: usize,
	jadwal: &'a [JadwalPaket]
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HasilPublikasiPaket {
	pub paket: usize,
	pub menggantikan: usize,
	pub file: usize,
	pub commit: String
}

// Gugus tiap sekolah, diatur admin sekali. Disimpan hanya di komputer admin.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SekolahGugus {
	pub sekolah: String,
	pub kecamatan: String,
	pub gugus: String
}

pub fn paket_sekolah_folder(req: &PaketSekolahRequest) -> String {
	format!(
		"{PAKET_SEKOLAH_DIR}/{}/{}/{}/kelas_{}/{}",
		req.kecamatan,
		req.gugus,
		slugify(&req.sekolah),
		slugify(&req.kelas),
		slugify(&req.jenis)
	)
}

fn validate(katalog: &Katalog, req: &PaketSekolahRequest) -> Result<(), String> {
	for (nilai, nama) in [(&req.sekolah, "Sekolah"), (&req.kelas, "Kelas"), (&req.jenis, "Jenis ujian")] {
		if nilai.trim().is_empty() {
			return Err(format!("{nama} wajib dipilih."));
		}
	}
	if slugify(&req.sekolah).is_empty() {
		return Err("Nama sekolah tidak bisa dipakai sebagai nama folder.".to_string());
	}
	let kecamatan = katalog
		.kecamatan
		.iter()
		.find(|k| k.id == req.kecamatan)
		.ok_or("Kecamatan belum terdaftar. Simpan daftar gugus dulu di Publikasi Soal.")?;
	if req.gugus == SEMUA_GUGUS || !kecamatan.gugus.iter().any(|g| g.id == req.gugus) {
		return Err("Pilih satu gugus tujuan.".to_string());
	}
	Ok(())
}

// Siswa satu sekolah dan kelas dari Google Sheet. Mengembalikan juga jumlah siswa sekolah itu
// yang kelasnya tidak dikenali, supaya admin tahu ada yang tertinggal.
fn siswa_sekolah(sumber: &[SiswaSumber], sekolah: &str, kelas: &str) -> (Vec<SiswaPaket>, usize) {
	let sekolah = sekolah.trim();
	let mut seen = std::collections::HashSet::new();
	let mut siswa = Vec::new();
	let mut tak_dikenal = 0;
	for s in sumber.iter().filter(|s| s.school.eq_ignore_ascii_case(sekolah)) {
		match s.class.as_deref() {
			None => tak_dikenal += 1,
			Some(c) if c.trim() == kelas && !s.nisn.is_empty() && !s.name.is_empty() && seen.insert(s.nisn.clone()) => {
				siswa.push(SiswaPaket { nisn: s.nisn.clone(), name: s.name.clone(), class: s.class.clone(), rombel: s.rombel.clone() })
			}
			Some(_) => {}
		}
	}
	siswa.sort_by(|a, b| a.rombel.cmp(&b.rombel).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
	(siswa, tak_dikenal)
}

fn jadwal_kelas(conn: &Connection, kelas: &str, jenis: &str) -> Result<Vec<JadwalPaket>, String> {
	let mut stmt = conn
		.prepare(
			"SELECT COALESCE(NULLIF(TRIM(s.code), ''), s.name), s.name, e.title, e.duration, e.scheduled_at, e.window_end, e.token,
			        COALESCE(e.randomize_pg, 1), COALESCE(e.randomize_essay, 1), COALESCE(e.randomize_options, 1),
			        COALESCE(e.require_pin, 0), COALESCE(e.pg_weight, 100.0), e.essay_min, e.essay_max, e.essay_default
			 FROM exams e JOIN subjects s ON s.id = e.subject_id
			 WHERE TRIM(COALESCE(e.class, '')) = TRIM(?1) AND TRIM(COALESCE(e.jenis, '')) = TRIM(?2)
			 ORDER BY e.scheduled_at, s.sort_order, s.name"
		)
		.map_err(|e| e.to_string())?;
	let rows = stmt
		.query_map(params![kelas, jenis], |r| {
			Ok(JadwalPaket {
				mapel_kode: r.get(0)?,
				mapel_nama: r.get(1)?,
				title: r.get(2)?,
				duration: r.get(3)?,
				scheduled_at: r.get(4)?,
				window_end: r.get(5)?,
				token: r.get(6)?,
				randomize_pg: r.get::<_, i64>(7)? != 0,
				randomize_essay: r.get::<_, i64>(8)? != 0,
				randomize_options: r.get::<_, i64>(9)? != 0,
				require_pin: r.get::<_, i64>(10)? != 0,
				pg_weight: r.get(11)?,
				nilai_esai: match (r.get::<_, Option<f64>>(12)?, r.get::<_, Option<f64>>(13)?, r.get::<_, Option<f64>>(14)?) {
					(Some(min), Some(max), Some(awal)) => Some(NilaiEsai { min, max, awal }),
					_ => None
				}
			})
		})
		.map_err(|e| e.to_string())?;
	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

fn mapel_bersoal(conn: &Connection, kelas: &str, jenis: &str) -> Result<Vec<i64>, String> {
	let mut stmt = conn
		.prepare(
			"SELECT DISTINCT q.subject_id FROM questions q JOIN subjects s ON s.id = q.subject_id
			 WHERE q.class = ?1 AND q.jenis = ?2 ORDER BY s.sort_order, s.name"
		)
		.map_err(|e| e.to_string())?;
	let rows = stmt.query_map(params![kelas, jenis], |r| r.get(0)).map_err(|e| e.to_string())?;
	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

struct Disiapkan {
	rencana: RencanaPaketSekolah,
	// File soal dan gambar, relatif terhadap folder paket.
	files: Vec<(String, Vec<u8>)>
}

fn siapkan(db: &Db, uploads_dir: &Path, katalog: &Katalog, sumber: &[SiswaSumber], req: &PaketSekolahRequest) -> Result<Disiapkan, String> {
	validate(katalog, req)?;
	let kelas = req.kelas.trim();
	let jenis = req.jenis.trim();
	let (siswa, tak_dikenal) = siswa_sekolah(sumber, &req.sekolah, kelas);
	let conn = db.lock().unwrap();
	let jadwal = jadwal_kelas(&conn, kelas, jenis)?;

	let mut mapel = Vec::new();
	let mut files = Vec::new();
	for subject_id in mapel_bersoal(&conn, kelas, jenis)? {
		let paket = render_paket(&conn, uploads_dir, kelas, subject_id, jenis, jenis)?;
		let kode = paket.subject_code.clone().filter(|c| !c.trim().is_empty()).unwrap_or_else(|| paket.subject_name.clone());
		let folder = format!("soal/{}", paket.subject_slug());
		files.push((format!("{folder}/soal.md"), paket.markdown.clone().into_bytes()));
		for (name, source) in &paket.images {
			let bytes = std::fs::read(source).map_err(|e| format!("Gagal membaca gambar {name}: {e}"))?;
			files.push((format!("{folder}/gambar/{name}"), bytes));
		}
		mapel.push(MapelPaket { kode, nama: paket.subject_name, folder, pg: paket.pg, esai: paket.esai, gambar: paket.images.len() });
	}

	let mut peringatan = Vec::new();
	if siswa.is_empty() {
		peringatan.push(format!("Tidak ada siswa Kelas {kelas} untuk sekolah ini di Google Sheet."));
	}
	if tak_dikenal > 0 {
		peringatan.push(format!("{tak_dikenal} siswa sekolah ini di Google Sheet kelasnya tidak cocok dengan Data Kelas, jadi tidak ikut."));
	}
	if jadwal.is_empty() {
		peringatan.push(format!("Belum ada jadwal ujian Kelas {kelas} jenis {jenis} di Kelola Ujian."));
	}
	for j in jadwal.iter().filter(|j| !mapel.iter().any(|m| m.kode == j.mapel_kode)) {
		peringatan.push(format!("Jadwal {} tidak punya soal Kelas {kelas} jenis {jenis}.", j.mapel_nama));
	}
	for m in mapel.iter().filter(|m| !jadwal.iter().any(|j| j.mapel_kode == m.kode)) {
		peringatan.push(format!("Soal {} belum punya jadwal ujian.", m.nama));
	}

	let folder = paket_sekolah_folder(req);
	let rencana = RencanaPaketSekolah {
		sekolah: req.sekolah.trim().to_string(),
		kelas: kelas.to_string(),
		menggantikan: katalog.paket_sekolah.iter().any(|p| p.folder == folder),
		folder,
		mapel,
		jadwal,
		siswa,
		peringatan
	};
	Ok(Disiapkan { rencana, files })
}

pub fn upsert_paket_sekolah(katalog: &mut Katalog, entry: PaketSekolahEntry) -> bool {
	katalog.diperbarui = entry.diperbarui;
	match katalog.paket_sekolah.iter_mut().find(|p| p.folder == entry.folder) {
		Some(existing) => {
			*existing = entry;
			true
		}
		None => {
			katalog.paket_sekolah.push(entry);
			katalog
				.paket_sekolah
				.sort_by(|a, b| (&a.kecamatan, &a.gugus, &a.sekolah, &a.kelas, &a.jenis).cmp(&(&b.kecamatan, &b.gugus, &b.sekolah, &b.kelas, &b.jenis)));
			false
		}
	}
}

pub async fn rencana_banyak(
	db: &Db,
	uploads_dir: &Path,
	csv_url: &str,
	reqs: &[PaketSekolahRequest]
) -> Result<Vec<RencanaPaketSekolah>, String> {
	let katalog = GitHub::from_store()?.read_katalog().await?;
	let sumber = baca_sumber_siswa(db, csv_url, &[]).await?;
	reqs.iter().map(|req| Ok(siapkan(db, uploads_dir, &katalog, &sumber, req)?.rencana)).collect()
}

// Semua paket terkirim dalam satu commit. Paket kosong (tanpa siswa, soal, maupun jadwal) ditolak.
pub async fn publikasikan_banyak(
	db: &Db,
	uploads_dir: &Path,
	csv_url: &str,
	reqs: &[PaketSekolahRequest]
) -> Result<HasilPublikasiPaket, String> {
	if reqs.is_empty() {
		return Err("Pilih minimal satu paket.".to_string());
	}
	let gh = GitHub::from_store()?;
	let mut katalog = gh.read_katalog().await?;
	let sumber = baca_sumber_siswa(db, csv_url, &[]).await?;
	let diperbarui = now_secs();
	let mut semua: Vec<(String, Vec<u8>)> = Vec::new();
	let mut folders = Vec::new();
	let mut menggantikan = 0;

	for req in reqs {
		let Disiapkan { rencana, files } = siapkan(db, uploads_dir, &katalog, &sumber, req)?;
		if rencana.siswa.is_empty() && rencana.jadwal.is_empty() && rencana.mapel.is_empty() {
			return Err(format!("Paket {} Kelas {} masih kosong: belum ada siswa, soal, maupun jadwal.", rencana.sekolah, rencana.kelas));
		}
		if folders.contains(&rencana.folder) {
			return Err(format!("Paket {} Kelas {} terpilih dua kali.", rencana.sekolah, rencana.kelas));
		}
		let info = PaketSekolahInfo {
			versi: 1,
			kecamatan: &req.kecamatan,
			gugus: &req.gugus,
			sekolah: req.sekolah.trim(),
			kelas: req.kelas.trim(),
			jenis: req.jenis.trim(),
			diperbarui,
			mapel: &rencana.mapel,
			jumlah_siswa: rencana.siswa.len(),
			jadwal: &rencana.jadwal
		};
		let folder = rencana.folder.clone();
		semua.extend(files.into_iter().map(|(path, bytes)| (format!("{folder}/{path}"), bytes)));
		semua.push((format!("{folder}/{INFO_FILE}"), serde_json::to_vec_pretty(&info).map_err(|e| e.to_string())?));
		let diganti = upsert_paket_sekolah(
			&mut katalog,
			PaketSekolahEntry {
				kecamatan: req.kecamatan.clone(),
				gugus: req.gugus.clone(),
				sekolah: req.sekolah.trim().to_string(),
				kelas: req.kelas.trim().to_string(),
				jenis: req.jenis.trim().to_string(),
				folder: folder.clone(),
				siswa: rencana.siswa.len(),
				mapel: rencana.mapel.len(),
				jadwal: rencana.jadwal.len(),
				diperbarui
			}
		);
		menggantikan += usize::from(diganti);
		folders.push(folder);
	}

	semua.push((KATALOG_PATH.to_string(), serde_json::to_vec_pretty(&katalog).map_err(|e| e.to_string())?));
	let file = semua.len();
	let first = &reqs[0];
	let message = if reqs.len() == 1 {
		format!("Publikasikan paket {} kelas {} {}", first.jenis.trim(), first.kelas.trim(), first.sekolah.trim())
	} else {
		format!("Publikasikan {} paket {}", reqs.len(), first.jenis.trim())
	};
	let replace: Vec<&str> = folders.iter().map(String::as_str).collect();
	let commit = gh.commit(semua, &replace, &message).await?;
	Ok(HasilPublikasiPaket { paket: reqs.len(), menggantikan, file, commit })
}

pub async fn hapus(folder: &str) -> Result<Katalog, String> {
	let gh = GitHub::from_store()?;
	let mut katalog = gh.read_katalog().await?;
	let index = katalog
		.paket_sekolah
		.iter()
		.position(|p| p.folder == folder)
		.ok_or("Paket ini sudah tidak ada. Muat ulang daftarnya.")?;
	let entry = katalog.paket_sekolah.remove(index);
	katalog.diperbarui = now_secs();
	let json = serde_json::to_vec_pretty(&katalog).map_err(|e| e.to_string())?;
	let message = format!("Hapus paket {} kelas {} {}", entry.jenis, entry.kelas, entry.sekolah);
	gh.commit(vec![(KATALOG_PATH.to_string(), json)], &[entry.folder.as_str()], &message).await?;
	Ok(katalog)
}

pub fn daftar_sekolah_gugus(db: &Db) -> Result<Vec<SekolahGugus>, String> {
	let conn = db.lock().unwrap();
	let mut stmt = conn
		.prepare("SELECT sekolah, kecamatan, gugus FROM sekolah_gugus ORDER BY sekolah")
		.map_err(|e| e.to_string())?;
	let rows = stmt
		.query_map([], |r| Ok(SekolahGugus { sekolah: r.get(0)?, kecamatan: r.get(1)?, gugus: r.get(2)? }))
		.map_err(|e| e.to_string())?;
	rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

// Menyimpan gugus beberapa sekolah. Sekolah tanpa gugus dikeluarkan dari daftar.
pub fn simpan_sekolah_gugus(db: &Db, daftar: &[SekolahGugus]) -> Result<(), String> {
	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	for s in daftar.iter().filter(|s| !s.sekolah.trim().is_empty()) {
		if s.gugus.trim().is_empty() {
			tx.execute("DELETE FROM sekolah_gugus WHERE sekolah = ?1", params![s.sekolah.trim()]).map_err(|e| e.to_string())?;
		} else {
			tx.execute(
				"INSERT INTO sekolah_gugus (sekolah, kecamatan, gugus) VALUES (?1, ?2, ?3)
				 ON CONFLICT(sekolah) DO UPDATE SET kecamatan = excluded.kecamatan, gugus = excluded.gugus",
				params![s.sekolah.trim(), s.kecamatan.trim(), s.gugus.trim()]
			)
			.map_err(|e| e.to_string())?;
		}
	}
	tx.commit().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------------------------
// Sisi sekolah
// ---------------------------------------------------------------------------------------------

// Siswa satu sekolah dan kelas langsung dari Google Sheet. Kelas paket dianggap terdaftar walau
// belum ada di Data Kelas sekolah ini, karena kelas itu dibuat saat paket ditarik.
pub async fn lihat_siswa(db: &Db, csv_url: &str, sekolah: &str, kelas: &str) -> Result<Vec<SiswaPaket>, String> {
	let sumber = baca_sumber_siswa(db, csv_url, &[kelas.trim().to_string()]).await?;
	Ok(siswa_sekolah(&sumber, sekolah, kelas.trim()).0)
}

// Menyimpan siswa satu sekolah dan kelas dari Google Sheet. Siswa dengan NISN yang sama
// diperbarui; PIN kartu peserta yang sudah ada tidak berubah.
pub async fn simpan_siswa(db: &Db, csv_url: &str, sekolah: &str, kelas: &str) -> Result<usize, String> {
	let siswa = lihat_siswa(db, csv_url, sekolah, kelas).await?;
	simpan_siswa_paket(db, sekolah, &siswa)
}

fn simpan_siswa_paket(db: &Db, sekolah: &str, siswa: &[SiswaPaket]) -> Result<usize, String> {
	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	for s in siswa {
		tx.execute(
			"INSERT INTO students (nisn, name, class, rombel, school, pin) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
			 ON CONFLICT(nisn) DO UPDATE SET name = excluded.name, class = excluded.class, rombel = excluded.rombel,
			 school = excluded.school, pin = COALESCE(NULLIF(TRIM(students.pin), ''), excluded.pin)",
			params![s.nisn, s.name, s.class, s.rombel, sekolah.trim(), crate::db::generate_random_pin()]
		)
		.map_err(|e| e.to_string())?;
	}
	tx.commit().map_err(|e| e.to_string())?;
	Ok(siswa.len())
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GantiSoal {
	pub dihapus: usize,
	// Soal yang sudah dipakai sesi ujian tidak dihapus; soal paket untuk mapel ini tidak ditarik lagi.
	pub dipakai: usize
}

// Menyiapkan penarikan ulang soal satu mapel: soal lama yang belum pernah dipakai ujian dihapus
// supaya tidak dobel. Bila ada yang sudah dipakai, tidak ada yang dihapus.
pub fn siapkan_ganti_soal(db: &Db, subject_id: i64, kelas: &str, jenis: &str) -> Result<GantiSoal, String> {
	let mut conn = db.lock().unwrap();
	let tx = conn.transaction().map_err(|e| e.to_string())?;
	let dipakai: i64 = tx
		.query_row(
			"SELECT COUNT(DISTINCT q.id) FROM questions q JOIN exam_session_questions sq ON sq.question_id = q.id
			 WHERE q.subject_id = ?1 AND q.class = ?2 AND q.jenis = ?3",
			params![subject_id, kelas, jenis],
			|r| r.get(0)
		)
		.map_err(|e| e.to_string())?;
	if dipakai > 0 {
		return Ok(GantiSoal { dihapus: 0, dipakai: dipakai as usize });
	}
	let dihapus = tx
		.execute("DELETE FROM questions WHERE subject_id = ?1 AND class = ?2 AND jenis = ?3", params![subject_id, kelas, jenis])
		.map_err(|e| e.to_string())?;
	tx.commit().map_err(|e| e.to_string())?;
	Ok(GantiSoal { dihapus, dipakai: 0 })
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::bank_soal::{set_wilayah, Katalog};

	fn temp_db(tag: &str) -> (Db, std::path::PathBuf) {
		let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("niluji_paket_sekolah_{tag}_{}_{nanos}", std::process::id()));
		(crate::db::open(&dir), dir)
	}

	fn req() -> PaketSekolahRequest {
		PaketSekolahRequest {
			kecamatan: "rajagaluh".into(),
			gugus: "gugus-3".into(),
			sekolah: "SDN 1 Rajagaluh".into(),
			kelas: "4".into(),
			jenis: "SAS".into()
		}
	}

	fn sumber(nisn: &str, name: &str, class: Option<&str>, rombel: &str, school: &str) -> SiswaSumber {
		SiswaSumber {
			nisn: nisn.into(),
			name: name.into(),
			class: class.map(String::from),
			rombel: (!rombel.is_empty()).then(|| rombel.to_string()),
			school: school.into()
		}
	}

	fn katalog() -> Katalog {
		let mut k = Katalog::default();
		set_wilayah(&mut k, "Rajagaluh", &["Gugus 3".to_string()]).unwrap();
		k
	}

	#[test]
	fn folder_follows_kecamatan_gugus_sekolah_kelas_jenis() {
		assert_eq!(paket_sekolah_folder(&req()), "paket-sekolah/rajagaluh/gugus-3/sdn-1-rajagaluh/kelas_4/sas");
	}

	#[test]
	fn gathers_students_questions_and_schedule_of_one_school_and_class() {
		let (db, dir) = temp_db("kumpul");
		let (ipas, mtk) = {
			let conn = db.lock().unwrap();
			conn.execute("INSERT INTO subjects (name, code) VALUES ('Uji Paket IPAS', 'IPAS')", []).unwrap();
			let ipas = conn.last_insert_rowid();
			conn.execute("INSERT INTO subjects (name, code) VALUES ('Uji Paket Matematika', 'MTK')", []).unwrap();
			let mtk = conn.last_insert_rowid();
			conn.execute(
				"INSERT INTO questions (subject_id, class, jenis, question_text, question_type, answer_key, score) VALUES (?1, '4', 'SAS', 'Soal IPAS', 'essay', NULL, 1)",
				[ipas]
			)
			.unwrap();
			conn.execute(
				"INSERT INTO questions (subject_id, class, jenis, question_text, question_type, answer_key, score) VALUES (?1, '4', 'STS', 'Soal lain', 'essay', NULL, 1)",
				[mtk]
			)
			.unwrap();
			(ipas, mtk)
		};
		crate::exams::create_exam(&db, ipas, Some("4".into()), Some("SAS".into()), "SAS IPAS".into(), 90, 10, 20, "IPAS4A".into(), true, true, None, None, Some(70.0), None)
			.unwrap();
		crate::exams::create_exam(&db, mtk, Some("4".into()), Some("SAS".into()), "SAS MTK".into(), 90, 30, 40, "MTK4AA".into(), true, true, None, None, None, None)
			.unwrap();

		let sumber = vec![
			sumber("1", "Budi", Some("4"), "B", "SDN 1 RAJAGALUH"),
			sumber("2", "Ani", Some("4"), "A", "SDN 1 Rajagaluh"),
			sumber("2", "Ani Dobel", Some("4"), "A", "SDN 1 Rajagaluh"),
			sumber("3", "Cici", Some("5"), "A", "SDN 1 Rajagaluh"),
			sumber("4", "Dodi", Some("4"), "A", "SDN 2 Rajagaluh"),
			sumber("5", "Eka", None, "", "SDN 1 Rajagaluh")
		];
		let d = siapkan(&db, &dir, &katalog(), &sumber, &req()).unwrap();
		let names: Vec<_> = d.rencana.siswa.iter().map(|s| s.name.as_str()).collect();
		assert_eq!(names, ["Ani", "Budi"], "hanya siswa kelas 4 sekolah ini, NISN dobel dilewati, urut rombel");
		assert!(d.rencana.peringatan.iter().any(|p| p.starts_with("1 siswa")), "kelas tak dikenal diperingatkan");
		assert_eq!(d.rencana.mapel.len(), 1);
		assert_eq!(d.rencana.mapel[0].kode, "IPAS");
		assert_eq!(d.rencana.mapel[0].folder, "soal/ipas");
		assert_eq!(d.files[0].0, "soal/ipas/soal.md");
		assert_eq!(d.rencana.jadwal.len(), 2);
		assert_eq!(d.rencana.jadwal[0].token, "IPAS4A");
		assert_eq!(d.rencana.jadwal[0].nilai_esai, Some(NilaiEsai::BAWAAN));
		assert!(d.rencana.peringatan.iter().any(|p| p.contains("Uji Paket Matematika")), "jadwal tanpa soal diperingatkan");
		assert!(!d.rencana.menggantikan);

		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn target_must_be_a_registered_gugus_and_a_named_school() {
		let (db, dir) = temp_db("validasi");
		let k = katalog();
		assert!(siapkan(&db, &dir, &k, &[], &PaketSekolahRequest { gugus: SEMUA_GUGUS.into(), ..req() }).is_err());
		assert!(siapkan(&db, &dir, &k, &[], &PaketSekolahRequest { sekolah: " ".into(), ..req() }).is_err());
		assert!(siapkan(&db, &dir, &k, &[], &PaketSekolahRequest { kecamatan: "lain".into(), ..req() }).is_err());
		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn school_gugus_list_is_saved_updated_and_cleared() {
		let (db, dir) = temp_db("sekolah_gugus");
		let sg = |sekolah: &str, gugus: &str| SekolahGugus { sekolah: sekolah.into(), kecamatan: "rajagaluh".into(), gugus: gugus.into() };
		simpan_sekolah_gugus(&db, &[sg("SDN 1", "gugus-1"), sg("SDN 2", "gugus-1")]).unwrap();
		simpan_sekolah_gugus(&db, &[sg("sdn 1", "gugus-2"), sg("SDN 2", "")]).unwrap();
		let daftar = daftar_sekolah_gugus(&db).unwrap();
		assert_eq!(daftar.len(), 1, "sekolah tanpa gugus dikeluarkan");
		assert_eq!(daftar[0].gugus, "gugus-2", "nama sekolah tidak peka huruf besar");
		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn pulled_students_are_saved_with_their_school_and_keep_existing_pins() {
		let (db, dir) = temp_db("simpan_siswa");
		db.lock().unwrap().execute("INSERT INTO students (nisn, name, class, pin) VALUES ('1', 'Lama', '3', '111111')", []).unwrap();
		let siswa = vec![
			SiswaPaket { nisn: "1".into(), name: "Ani".into(), class: Some("4".into()), rombel: Some("A".into()) },
			SiswaPaket { nisn: "2".into(), name: "Budi".into(), class: Some("4".into()), rombel: None }
		];
		assert_eq!(simpan_siswa_paket(&db, " SDN 1 ", &siswa).unwrap(), 2);
		let (name, class, school, pin): (String, String, String, String) = db
			.lock()
			.unwrap()
			.query_row("SELECT name, class, school, pin FROM students WHERE nisn = '1'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
			.unwrap();
		assert_eq!((name.as_str(), class.as_str(), school.as_str(), pin.as_str()), ("Ani", "4", "SDN 1", "111111"));
		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn republishing_replaces_the_entry() {
		let mut k = katalog();
		let entry = PaketSekolahEntry {
			kecamatan: "rajagaluh".into(),
			gugus: "gugus-3".into(),
			sekolah: "SDN 1".into(),
			kelas: "4".into(),
			jenis: "SAS".into(),
			folder: "x".into(),
			siswa: 1,
			mapel: 1,
			jadwal: 1,
			diperbarui: 1
		};
		assert!(!upsert_paket_sekolah(&mut k, entry.clone()));
		assert!(upsert_paket_sekolah(&mut k, PaketSekolahEntry { siswa: 9, ..entry }));
		assert_eq!(k.paket_sekolah.len(), 1);
		assert_eq!(k.paket_sekolah[0].siswa, 9);
		let json = serde_json::to_string(&k).unwrap();
		assert!(json.contains("\"paketSekolah\""));
		assert_eq!(serde_json::from_str::<Katalog>(&json).unwrap(), k);
		// Katalog lama tanpa paketSekolah tetap terbaca.
		assert!(serde_json::from_str::<Katalog>(r#"{"versi":1,"diperbarui":0,"kecamatan":[],"paket":[]}"#).is_ok());
	}

	#[test]
	fn replacing_questions_keeps_ones_already_used_in_exams() {
		let (db, dir) = temp_db("ganti");
		let sid = {
			let conn = db.lock().unwrap();
			conn.execute("INSERT INTO subjects (name) VALUES ('Uji Ganti Soal')", []).unwrap();
			let sid = conn.last_insert_rowid();
			conn.execute(
				"INSERT INTO questions (subject_id, class, jenis, question_text, question_type, score) VALUES (?1, '4', 'SAS', 'a', 'essay', 1), (?1, '4', 'SAS', 'b', 'essay', 1), (?1, '5', 'SAS', 'c', 'essay', 1)",
				[sid]
			)
			.unwrap();
			sid
		};
		assert_eq!(siapkan_ganti_soal(&db, sid, "4", "SAS").unwrap(), GantiSoal { dihapus: 2, dipakai: 0 });
		let tersisa: i64 = db.lock().unwrap().query_row("SELECT COUNT(*) FROM questions", [], |r| r.get(0)).unwrap();
		assert_eq!(tersisa, 1, "kelas lain tidak tersentuh");

		{
			let conn = db.lock().unwrap();
			conn.execute(
				"INSERT INTO questions (subject_id, class, jenis, question_text, question_type, score) VALUES (?1, '4', 'SAS', 'd', 'essay', 1)",
				[sid]
			)
			.unwrap();
			let qid = conn.last_insert_rowid();
			conn.execute(
				"INSERT INTO exams (subject_id, title, duration, question_count, token) VALUES (?1, 'U', 30, 1, 'TOKX')",
				[sid]
			)
			.unwrap();
			conn.execute(
				"INSERT INTO exam_sessions (exam_id, student_nisn, student_name, question_ids, started_at) VALUES (?1, '1', 'A', '', 1)",
				[conn.last_insert_rowid()]
			)
			.unwrap();
			conn.execute(
				"INSERT INTO exam_session_questions (session_id, question_id, position, question_text, question_type, score) VALUES (?1, ?2, 1, 'd', 'essay', 1)",
				[conn.last_insert_rowid(), qid]
			)
			.unwrap();
		}
		assert_eq!(siapkan_ganti_soal(&db, sid, "4", "SAS").unwrap(), GantiSoal { dihapus: 0, dipakai: 1 });
		drop(db);
		let _ = std::fs::remove_dir_all(&dir);
	}
}

#[cfg(desktop)]
use tauri::{
	menu::{Menu, MenuItem},
	tray::TrayIconBuilder
};
use tauri::Manager;

mod backup;
mod bank_soal;
mod berkas_android;
mod db;
mod exam_session;
mod exams;
mod gabung;
mod export;
mod import;
mod kelas;
mod pantau;
mod perangkat;
mod pindah;
mod paket_sekolah;
mod rate_limit;
mod reset;
mod server;
mod settings;
mod students;
mod uploads;

fn validate_safe_user_file_path(path: &str) -> Result<std::path::PathBuf, String> {
	let p = std::path::Path::new(path);
	for comp in p.components() {
		if matches!(comp, std::path::Component::ParentDir) {
			return Err("Path file tidak diizinkan (mengandung '..').".into());
		}
	}
	let ext = p
		.extension()
		.and_then(|e| e.to_str())
		.map(|e| e.to_ascii_lowercase())
		.unwrap_or_default();
	// Setiap format yang bisa dipilih di jendela import harus ada di sini, termasuk naskah PDF.
	const ALLOWED: &[&str] = &[
		"docx", "pdf", "xlsx", "xls", "csv", "md", "zip", "jpg", "jpeg", "png", "gif", "webp"
	];
	if !ALLOWED.contains(&ext.as_str()) {
		return Err(format!("Ekstensi file '.{ext}' tidak diizinkan."));
	}
	Ok(p.to_path_buf())
}

#[tauri::command]
async fn get_server_info(
	port_state: tauri::State<'_, server::PortState>,
	db: tauri::State<'_, db::Db>
) -> Result<serde_json::Value, String> {
	let ips = server::local_lan_ips();
	let primary_ip = ips.first().cloned();
	Ok(serde_json::json!({
		"port": *port_state.lock().unwrap(),
		"lanIp": primary_ip,
		"lanIps": ips,
		"dbOk": db::ping(&db)
	}))
}

#[tauri::command]
async fn import_questions(
	path: String,
	mut opts: import::ImportOptions,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<import::ImportSummary, String> {
	for (name, file) in import::find_images_beside(&path, &opts.image_map)? {
		let saved = uploads::save_image(&uploads_dir.0, &file.to_string_lossy())?;
		opts.image_map.insert(name, saved.path);
	}
	import::import_questions(&db, &path, opts)
}

#[tauri::command]
async fn read_file_bytes(path: String) -> Result<Vec<u8>, String> {
	let safe_path = validate_safe_user_file_path(&path)?;
	std::fs::read(&safe_path).map_err(|e| format!("Gagal membaca file: {e}"))
}

#[tauri::command]
async fn write_file_bytes(path: String, bytes: Vec<u8>) -> Result<(), String> {
	let safe_path = validate_safe_user_file_path(&path)?;
	std::fs::write(&safe_path, bytes).map_err(|e| format!("Gagal menyimpan file: {e}"))
}

#[tauri::command]
async fn list_questions(db: tauri::State<'_, db::Db>) -> Result<Vec<import::QuestionSummary>, String> {
	import::list_questions(&db)
}

#[tauri::command]
async fn get_dashboard_stats(db: tauri::State<'_, db::Db>) -> Result<import::DashboardStats, String> {
	import::dashboard_stats(&db)
}

#[tauri::command]
async fn list_online_students(login_state: tauri::State<'_, server::LoginState>) -> Result<Vec<server::OnlineStudent>, String> {
	Ok(server::list_online(&login_state))
}

#[tauri::command]
async fn list_subjects(db: tauri::State<'_, db::Db>) -> Result<Vec<exams::SubjectSummary>, String> {
	exams::list_subjects(&db)
}

#[tauri::command]
async fn list_exams(db: tauri::State<'_, db::Db>) -> Result<Vec<exams::ExamSummary>, String> {
	exams::list_exams(&db)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn create_exam(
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
	nilai_esai: Option<exams::NilaiEsai>,
	db: tauri::State<'_, db::Db>
) -> Result<i64, String> {
	exams::create_exam(
		&db,
		subject_id,
		class,
		jenis,
		title,
		duration,
		scheduled_at,
		window_end,
		token,
		randomize_pg,
		randomize_essay,
		randomize_options,
		require_pin,
		pg_weight,
		nilai_esai
	)
}

#[tauri::command]
async fn list_classes(db: tauri::State<'_, db::Db>) -> Result<Vec<String>, String> {
	students::list_classes(&db)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn update_exam(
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
	nilai_esai: Option<exams::NilaiEsai>,
	db: tauri::State<'_, db::Db>
) -> Result<(), String> {
	exams::update_exam(
		&db,
		id,
		subject_id,
		class,
		jenis,
		title,
		duration,
		scheduled_at,
		window_end,
		token,
		randomize_pg,
		randomize_essay,
		randomize_options,
		require_pin,
		pg_weight,
		nilai_esai
	)
}

#[tauri::command]
async fn delete_exam(id: i64, db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<(), String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	exams::delete_exam(&db, id)
}

#[tauri::command]
async fn list_exam_sessions(db: tauri::State<'_, db::Db>) -> Result<Vec<exam_session::SessionProgress>, String> {
	exam_session::list_sessions(&db)
}

#[tauri::command]
async fn reset_exam_session(session_id: i64, db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<(), String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	exam_session::reset(&db, session_id)
}

#[tauri::command]
async fn regrade_exam_sessions(
	class: Option<String>,
	subject_id: i64,
	jenis: Option<String>,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>
) -> Result<usize, String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	exam_session::regrade(&db, class, subject_id, jenis)
}

#[tauri::command]
async fn unlock_exam_session_device(session_id: i64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	exam_session::unlock_device(&db, session_id)
}

#[tauri::command]
async fn add_exam_session_time(session_id: i64, minutes: i64, db: tauri::State<'_, db::Db>) -> Result<i64, String> {
	exam_session::add_extra_time(&db, session_id, minutes)
}

#[tauri::command]
async fn force_submit_exam_session(session_id: i64, db: tauri::State<'_, db::Db>) -> Result<exam_session::SubmitResponse, String> {
	exam_session::force_submit(&db, session_id)
}

#[tauri::command]
async fn get_exam_session_detail(session_id: i64, db: tauri::State<'_, db::Db>) -> Result<exam_session::SessionDetail, String> {
	exam_session::session_detail(&db, session_id)
}

// Pantau Langsung: keadaan setiap siswa pada satu ujian, dan soal yang sedang dibuka satu siswa.
#[tauri::command]
async fn pantau_ujian(exam_id: i64, db: tauri::State<'_, db::Db>) -> Result<pantau::PantauUjian, String> {
	pantau::pantau_ujian(&db, exam_id)
}

#[tauri::command]
async fn pantau_layar_siswa(session_id: i64, db: tauri::State<'_, db::Db>) -> Result<pantau::LayarSiswa, String> {
	pantau::layar_siswa(&db, session_id)
}

#[tauri::command]
async fn grade_essay_answer(session_id: i64, question_id: i64, score: f64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	exam_session::grade_essay_answer(&db, session_id, question_id, score)
}

#[tauri::command]
async fn get_exam_analytics(
	class: Option<String>,
	subject_id: i64,
	jenis: Option<String>,
	db: tauri::State<'_, db::Db>
) -> Result<exam_session::AnalyticsResponse, String> {
	exam_session::analytics(&db, class, subject_id, jenis)
}

#[tauri::command]
async fn get_item_analysis_data(
	class: Option<String>,
	subject_id: i64,
	jenis: Option<String>,
	db: tauri::State<'_, db::Db>
) -> Result<exam_session::ItemAnalysisData, String> {
	exam_session::item_analysis_data(&db, class, subject_id, jenis)
}

#[tauri::command]
async fn parse_students_file(path: String, db: tauri::State<'_, db::Db>) -> Result<Vec<students::StudentImportRow>, String> {
	students::parse_students_file(&db, &path)
}

// Mencocokkan ulang kelas siswa yang belum terdaftar ("IVA" -> kelas 4, rombel IVA) setelah
// database dicadangkan. Dipakai tombol di menu Siswa setelah guru menambah kelas baru.
#[tauri::command]
async fn fix_student_classes(db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<usize, String> {
	if students::count_pending_class_fixes(&db)? == 0 {
		return Ok(0);
	}
	backup::backup_before_change(&db, &data_dir.0)?;
	students::fix_student_classes(&db)
}

#[tauri::command]
async fn import_students_rows(
	rows: Vec<students::StudentImportRow>,
	db: tauri::State<'_, db::Db>
) -> Result<students::StudentImportSummary, String> {
	students::import_students_rows(&db, rows)
}

// ---------- Bank soal per gugus (lihat bank_soal.rs) ----------

#[tauri::command]
async fn bank_soal_status() -> Result<serde_json::Value, String> {
	Ok(serde_json::json!({
		"tokenTersimpan": bank_soal::has_token(),
		"repo": format!("{}/{}", bank_soal::REPO_OWNER, bank_soal::REPO_NAME),
		"semuaGugus": bank_soal::SEMUA_GUGUS
	}))
}

#[tauri::command]
async fn bank_soal_simpan_token(token: String) -> Result<(), String> {
	bank_soal::save_token(&token).await
}

#[tauri::command]
async fn bank_soal_hapus_token() -> Result<(), String> {
	bank_soal::clear_token()
}

#[tauri::command]
async fn bank_soal_katalog_terbaru() -> Result<bank_soal::Katalog, String> {
	bank_soal::katalog_terbaru().await
}

#[tauri::command]
async fn bank_soal_simpan_wilayah(kecamatan: String, gugus: Vec<String>) -> Result<bank_soal::Katalog, String> {
	bank_soal::simpan_wilayah(&kecamatan, &gugus).await
}

#[tauri::command]
async fn bank_soal_rencana(
	req: bank_soal::PublishRequest,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<bank_soal::PublishPlan, String> {
	bank_soal::rencana_publikasi(&db, &uploads_dir.0, &req).await
}

#[tauri::command]
async fn bank_soal_publikasikan(
	req: bank_soal::PublishRequest,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<bank_soal::PublishResult, String> {
	bank_soal::publikasikan(&db, &uploads_dir.0, &req).await
}

#[tauri::command]
async fn bank_soal_hapus_paket(folder: String) -> Result<bank_soal::Katalog, String> {
	bank_soal::hapus_paket(&folder).await
}

// ---------- Paket sekolah: siswa + soal + jadwal (lihat paket_sekolah.rs) ----------

#[tauri::command]
async fn paket_sekolah_rencana(
	csv_url: String,
	reqs: Vec<paket_sekolah::PaketSekolahRequest>,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<Vec<paket_sekolah::RencanaPaketSekolah>, String> {
	paket_sekolah::rencana_banyak(&db, &uploads_dir.0, &csv_url, &reqs).await
}

#[tauri::command]
async fn paket_sekolah_publikasikan(
	csv_url: String,
	reqs: Vec<paket_sekolah::PaketSekolahRequest>,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<paket_sekolah::HasilPublikasiPaket, String> {
	paket_sekolah::publikasikan_banyak(&db, &uploads_dir.0, &csv_url, &reqs).await
}

#[tauri::command]
async fn paket_sekolah_daftar_sekolah(db: tauri::State<'_, db::Db>) -> Result<Vec<paket_sekolah::SekolahGugus>, String> {
	paket_sekolah::daftar_sekolah_gugus(&db)
}

#[tauri::command]
async fn paket_sekolah_simpan_sekolah(daftar: Vec<paket_sekolah::SekolahGugus>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	paket_sekolah::simpan_sekolah_gugus(&db, &daftar)
}

#[tauri::command]
async fn paket_sekolah_hapus(folder: String) -> Result<bank_soal::Katalog, String> {
	paket_sekolah::hapus(&folder).await
}

#[tauri::command]
async fn paket_sekolah_lihat_siswa(
	csv_url: String,
	sekolah: String,
	kelas: String,
	db: tauri::State<'_, db::Db>
) -> Result<Vec<paket_sekolah::SiswaPaket>, String> {
	paket_sekolah::lihat_siswa(&db, &csv_url, &sekolah, &kelas).await
}

#[tauri::command]
async fn paket_sekolah_simpan_siswa(
	csv_url: String,
	sekolah: String,
	kelas: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>
) -> Result<usize, String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	paket_sekolah::simpan_siswa(&db, &csv_url, &sekolah, &kelas).await
}

#[tauri::command]
async fn paket_sekolah_siapkan_soal(
	subject_id: i64,
	kelas: String,
	jenis: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>
) -> Result<paket_sekolah::GantiSoal, String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	paket_sekolah::siapkan_ganti_soal(&db, subject_id, &kelas, &jenis)
}

#[tauri::command]
async fn bank_soal_pilihan_sekolah(db: tauri::State<'_, db::Db>) -> Result<bank_soal::PilihanSekolah, String> {
	bank_soal::pilihan_sekolah(&db)
}

#[tauri::command]
async fn bank_soal_simpan_pilihan(pilihan: bank_soal::PilihanSekolah, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	bank_soal::simpan_pilihan_sekolah(&db, &pilihan)
}

#[tauri::command]
async fn list_students(db: tauri::State<'_, db::Db>) -> Result<Vec<students::StudentRecord>, String> {
	students::list_students(&db)
}

#[tauri::command]
async fn create_student(
	nisn: String,
	name: String,
	class: Option<String>,
	rombel: Option<String>,
	db: tauri::State<'_, db::Db>
) -> Result<i64, String> {
	students::create_student(&db, nisn, name, class, rombel)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn update_student(
	id: i64,
	nisn: String,
	name: String,
	class: Option<String>,
	rombel: Option<String>,
	db: tauri::State<'_, db::Db>
) -> Result<(), String> {
	students::update_student(&db, id, nisn, name, class, rombel)
}

#[tauri::command]
async fn delete_student(id: i64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	students::delete_student(&db, id)
}

#[tauri::command]
async fn regenerate_student_pins(class: Option<String>, db: tauri::State<'_, db::Db>) -> Result<usize, String> {
	students::regenerate_student_pins(&db, class)
}

#[tauri::command]
async fn count_legacy_student_pins(db: tauri::State<'_, db::Db>) -> Result<usize, String> {
	db::count_legacy_pins(&db)
}

#[tauri::command]
async fn list_schools(db: tauri::State<'_, db::Db>) -> Result<Vec<String>, String> {
	students::list_schools(&db)
}

#[tauri::command]
async fn students_by_school(school: String, db: tauri::State<'_, db::Db>) -> Result<Vec<students::StudentRecord>, String> {
	students::students_by_school(&db, &school)
}

#[tauri::command]
async fn preview_tarik_siswa(csv_url: String, school: String, db: tauri::State<'_, db::Db>) -> Result<Vec<students::TarikPreviewRow>, String> {
	students::preview_tarik_siswa(&db, &csv_url, &school).await
}

#[tauri::command]
async fn simpan_tarik_siswa(
	csv_url: String,
	school: String,
	nisns: Vec<String>,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>
) -> Result<usize, String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	students::simpan_tarik_siswa(&db, &csv_url, &school, &nisns).await
}

#[tauri::command]
async fn list_schools_from_source(csv_url: String) -> Result<Vec<String>, String> {
	students::list_schools_from_source(&csv_url).await
}

#[tauri::command]
async fn get_question(id: i64, db: tauri::State<'_, db::Db>) -> Result<import::QuestionDetail, String> {
	import::get_question(&db, id)
}

#[tauri::command]
async fn create_question(input: import::QuestionInput, db: tauri::State<'_, db::Db>) -> Result<i64, String> {
	import::create_question(&db, input)
}

#[tauri::command]
async fn update_question(id: i64, input: import::QuestionInput, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	import::update_question(&db, id, input)
}

#[tauri::command]
async fn delete_question(id: i64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	import::delete_question(&db, id)
}

struct UploadsDir(std::path::PathBuf);
struct DataDir(std::path::PathBuf);

#[tauri::command]
async fn backup_now(db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<backup::BackupInfo, String> {
	let path = backup::backup_now(&db, &data_dir.0)?;
	backup::describe(&path)
}

#[tauri::command]
async fn restore_backup(file_name: String, db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<(), String> {
	backup::restore_backup(&db, &data_dir.0, &file_name)
}

// Gabung hasil ujian dari database NILUJI laptop lain (lihat gabung.rs). Pratinjau tidak menulis apa pun.
#[tauri::command]
async fn gabung_hasil_rencana(
	path: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<gabung::HasilGabung, String> {
	gabung::rencana(&db, &data_dir.0, &uploads_dir.0, &path)
}

#[tauri::command]
async fn gabung_hasil(
	path: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<gabung::HasilGabung, String> {
	gabung::gabungkan(&db, &data_dir.0, &uploads_dir.0, &path)
}

// Pindah laptop lewat satu file .niluji (lihat pindah.rs).
#[tauri::command]
async fn pindah_nama_file(db: tauri::State<'_, db::Db>) -> Result<String, String> {
	pindah::nama_file(&db)
}

#[tauri::command]
async fn pindah_simpan(
	path: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<pindah::FilePindahan, String> {
	pindah::simpan(&db, &data_dir.0, &uploads_dir.0, &path)
}

#[tauri::command]
async fn pindah_pulihkan(
	path: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<pindah::HasilPulihkan, String> {
	pindah::pulihkan(&db, &data_dir.0, &uploads_dir.0, &path)
}

#[tauri::command]
async fn pindah_tampilkan(path: String) -> Result<(), String> {
	pindah::tampilkan_di_folder(&path)
}

// Android: pemilih file memberi alamat content://, bukan path. File disalin lewat folder sementara
// aplikasi supaya Pindah Laptop/Cadangan memakai perintah yang sama dengan desktop.
// Lihat berkas_android.rs. Di desktop perintah ini tidak dipakai dan selalu menolak.
const HANYA_ANDROID: &str = "Perintah ini hanya untuk NILUJI Server di Android.";

#[tauri::command]
async fn android_path_sementara(app: tauri::AppHandle, nama: String) -> Result<String, String> {
	if !cfg!(target_os = "android") {
		return Err(HANYA_ANDROID.to_string());
	}
	berkas_android::path_sementara(&app, &nama).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
async fn android_salin_dari_uri(app: tauri::AppHandle, alamat: String, nama: String) -> Result<String, String> {
	if !cfg!(target_os = "android") {
		return Err(HANYA_ANDROID.to_string());
	}
	berkas_android::salin_dari_uri(&app, &alamat, &nama).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
async fn android_salin_ke_uri(app: tauri::AppHandle, path: String, alamat: String) -> Result<(), String> {
	if !cfg!(target_os = "android") {
		return Err(HANYA_ANDROID.to_string());
	}
	berkas_android::salin_ke_uri(&app, std::path::Path::new(&path), &alamat)
}

// Platform, RAM, dan ruang kosong untuk Cek Kesiapan dan Mode Ringan.
#[tauri::command]
async fn info_perangkat(data_dir: tauri::State<'_, DataDir>) -> Result<perangkat::InfoPerangkat, String> {
	Ok(perangkat::info(&data_dir.0))
}

// Android: mematikan server ujian dan menutup aplikasi (layanan latar depan ikut berhenti bersama
// prosesnya). Ditolak selama masih ada siswa yang mengerjakan, supaya ujian tidak terputus.
#[tauri::command]
async fn matikan_server(app: tauri::AppHandle, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	let aktif = backup::active_session_count(&db.lock().unwrap())?;
	if aktif > 0 {
		return Err(format!(
			"Server tidak dimatikan: {aktif} siswa masih mengerjakan. Tunggu sampai selesai atau kumpulkan dulu dari Pantau Langsung."
		));
	}
	// Di Android event loop tidak selalu mengakhiri proses, padahal layanan latar depan hanya berhenti
	// bila prosesnya berhenti. Jeda singkat supaya jawaban command ini sampai dulu ke tampilan.
	#[cfg(target_os = "android")]
	{
		let _ = app;
		std::thread::spawn(|| {
			std::thread::sleep(std::time::Duration::from_millis(300));
			std::process::exit(0);
		});
	}
	#[cfg(not(target_os = "android"))]
	app.exit(0);
	Ok(())
}

#[tauri::command]
async fn reset_summary(db: tauri::State<'_, db::Db>) -> Result<reset::ResetSummary, String> {
	reset::summary(&db)
}

// Konfirmasi kedua (frasa RESET) diperiksa lagi di backend; backup dibuat sebelum data dihapus.
#[tauri::command]
async fn reset_all_data(
	confirm: String,
	db: tauri::State<'_, db::Db>,
	data_dir: tauri::State<'_, DataDir>
) -> Result<reset::ResetResult, String> {
	reset::reset_all(&db, &data_dir.0, &confirm)
}

#[tauri::command]
async fn list_backups(data_dir: tauri::State<'_, DataDir>) -> Result<Vec<backup::BackupInfo>, String> {
	backup::list_backups(&data_dir.0)
}

#[tauri::command]
async fn save_question_image(path: String, uploads_dir: tauri::State<'_, UploadsDir>) -> Result<uploads::SavedImage, String> {
	uploads::save_image(&uploads_dir.0, &path)
}

#[tauri::command]
async fn load_image_data_url(path: String, uploads_dir: tauri::State<'_, UploadsDir>) -> Result<String, String> {
	uploads::load_data_url(&uploads_dir.0, &path)
}

#[tauri::command]
async fn save_question_image_bytes(
	file_name: String,
	bytes: Vec<u8>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<uploads::SavedImage, String> {
	uploads::save_image_bytes(&uploads_dir.0, &file_name, &bytes)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn export_jenis_soal(
	output_dir: String,
	kelas: String,
	subject_id: i64,
	jenis: String,
	pin: String,
	db: tauri::State<'_, db::Db>,
	uploads_dir: tauri::State<'_, UploadsDir>
) -> Result<export::ExportSummary, String> {
	export::export_jenis_soal(&db, &uploads_dir.0, &output_dir, &kelas, subject_id, &jenis, &pin)
}

#[tauri::command]
async fn get_school(db: tauri::State<'_, db::Db>) -> Result<settings::SchoolInfo, String> {
	settings::get_school(&db)
}

#[tauri::command]
async fn update_school(info: settings::SchoolInfo, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::update_school(&db, info)
}

#[tauri::command]
async fn list_classes_full(db: tauri::State<'_, db::Db>) -> Result<Vec<settings::ClassRecord>, String> {
	settings::list_classes_full(&db)
}

#[tauri::command]
async fn create_class(title: String, description: Option<String>, db: tauri::State<'_, db::Db>) -> Result<i64, String> {
	settings::create_class(&db, title, description)
}

#[tauri::command]
async fn update_class(id: i64, title: String, description: Option<String>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::update_class(&db, id, title, description)
}

#[tauri::command]
async fn delete_class(id: i64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::delete_class(&db, id)
}

#[tauri::command]
async fn reorder_classes(ordered_ids: Vec<i64>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::reorder_classes(&db, ordered_ids)
}

#[tauri::command]
async fn create_subject(name: String, code: Option<String>, db: tauri::State<'_, db::Db>) -> Result<i64, String> {
	exams::create_subject(&db, name, code)
}

#[tauri::command]
async fn update_subject(id: i64, name: String, code: Option<String>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	exams::update_subject(&db, id, name, code)
}

#[tauri::command]
async fn delete_subject(id: i64, db: tauri::State<'_, db::Db>, data_dir: tauri::State<'_, DataDir>) -> Result<(), String> {
	backup::backup_before_change(&db, &data_dir.0)?;
	exams::delete_subject(&db, id)
}

#[tauri::command]
async fn reorder_subjects(ordered_ids: Vec<i64>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	exams::reorder_subjects(&db, ordered_ids)
}

#[tauri::command]
async fn list_question_types(
	class: Option<String>,
	subject_id: Option<i64>,
	db: tauri::State<'_, db::Db>
) -> Result<Vec<settings::QuestionTypeRecord>, String> {
	settings::list_question_types(&db, class, subject_id)
}

#[tauri::command]
async fn create_question_type(
	name: String,
	description: Option<String>,
	class: Option<String>,
	subject_id: Option<i64>,
	db: tauri::State<'_, db::Db>
) -> Result<i64, String> {
	settings::create_question_type(&db, name, description, class, subject_id)
}

#[tauri::command]
async fn update_question_type(id: i64, name: String, description: Option<String>, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::update_question_type(&db, id, name, description)
}

#[tauri::command]
async fn delete_question_type(id: i64, db: tauri::State<'_, db::Db>) -> Result<(), String> {
	settings::delete_question_type(&db, id)
}

#[tauri::command]
async fn delete_question_type_scoped(
	id: i64,
	scope: String,
	current_class: String,
	current_subject_id: i64,
	db: tauri::State<'_, db::Db>
) -> Result<(), String> {
	settings::delete_question_type_scoped(&db, id, &scope, current_class, current_subject_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
	let builder = tauri::Builder::default();
	// Pembaruan otomatis dan buka ulang aplikasi hanya di desktop; di Android lewat Play Store.
	#[cfg(desktop)]
	let builder = builder
		.plugin(tauri_plugin_updater::Builder::new().build())
		.plugin(tauri_plugin_process::init());
	// Android: membuka alamat content:// dari pemilih file (berkas_android.rs). Tanpa izin JS apa pun;
	// hanya dipakai dari Rust.
	#[cfg(target_os = "android")]
	let builder = builder.plugin(tauri_plugin_fs::init());
	builder
		.setup(|app| {
			#[cfg(desktop)]
			{
				let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
				let menu = Menu::with_items(app, &[&quit_i])?;

				let _tray = TrayIconBuilder::new()
					.menu(&menu)
					.show_menu_on_left_click(true)
					.icon(app.default_window_icon().unwrap().clone())
					.on_menu_event(|app, event| match event.id.as_ref() {
						"quit" => {
							app.exit(0);
						}
						other => {
							println!("menu item {} not handled", other);
						}
					})
					.build(app)?;
			}

			let data_dir = app.path().app_data_dir().expect("no app data dir");
			// Khusus build debug: NILUJI_DATA_DIR mengarahkan database ke folder lain, supaya data
			// dummy untuk uji coba atau rekaman tutorial tidak tercampur dengan data sekolah.
			#[cfg(debug_assertions)]
			let data_dir = std::env::var_os("NILUJI_DATA_DIR").map(std::path::PathBuf::from).unwrap_or(data_dir);
			let db = db::open(&data_dir);

			// Data siswa lama bisa tersimpan dengan kelas seperti "IVA" yang tidak cocok dengan Data
			// Kelas, sehingga tidak tampil di menu Siswa dan ditolak saat ujian. Kelas itu dicocokkan
			// otomatis, tetapi hanya setelah database dicadangkan, supaya perubahannya bisa dibatalkan.
			match students::count_pending_class_fixes(&db) {
				Ok(0) => {}
				Ok(_) => match backup::backup_before_change(&db, &data_dir) {
					Ok(_) => {
						if let Err(e) = students::fix_student_classes(&db) {
							eprintln!("Gagal mencocokkan kelas siswa: {e}");
						}
					}
					Err(e) => eprintln!("Kelas siswa tidak dicocokkan karena backup gagal: {e}")
				},
				Err(e) => eprintln!("Gagal memeriksa kelas siswa: {e}")
			}

			// Backup harian dibuat saat aplikasi dibuka lalu diperbarui tiap jam selama aplikasi
			// berjalan. Kegagalan backup tidak boleh menghentikan ujian, jadi cukup dicatat.
			{
				let db = db.clone();
				let data_dir = data_dir.clone();
				std::thread::spawn(move || loop {
					if let Err(e) = backup::backup_daily(&db, &data_dir) {
						eprintln!("Backup otomatis gagal: {e}");
					}
					std::thread::sleep(std::time::Duration::from_secs(60 * 60));
				});
			}

			// Debug builds read the live `dist/` folder directly so `bun run generate` is reflected
			// immediately. Release builds use the bundled resource copy (see tauri.conf.json).
			#[cfg(all(debug_assertions, not(target_os = "android")))]
			let static_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist");
			#[cfg(all(not(debug_assertions), not(target_os = "android")))]
			let static_dir = app.path().resource_dir().expect("no resource dir").join("dist");
			// Android: folder resource ada di dalam APK, jadi frontend tertanam diekstrak ke folder data.
			#[cfg(target_os = "android")]
			let static_dir = perangkat::siapkan_web(app, &data_dir);
			let uploads_dir = uploads::resolve_dir(&data_dir);
			std::fs::create_dir_all(&uploads_dir).expect("failed to create uploads dir");

			// Sesi yang ditinggalkan siswa dikumpulkan otomatis setelah waktunya habis.
			{
				let db = db.clone();
				std::thread::spawn(move || loop {
					if let Err(e) = exam_session::finalize_expired(&db) {
						eprintln!("Pengumpulan otomatis gagal: {e}");
					}
					std::thread::sleep(std::time::Duration::from_secs(30));
				});
			}

			let port_state: server::PortState = Default::default();
			let login_state: server::LoginState = Default::default();
			tauri::async_runtime::spawn(server::serve(
				db.clone(),
				static_dir,
				uploads_dir.clone(),
				port_state.clone(),
				login_state.clone()
			));
			app.manage(db);
			app.manage(port_state);
			app.manage(login_state);
			app.manage(UploadsDir(uploads_dir));
			app.manage(DataDir(data_dir));

			Ok(())
		})
		.plugin(tauri_plugin_shell::init())
		.plugin(tauri_plugin_dialog::init())
		.plugin(tauri_plugin_http::init())
		.invoke_handler(tauri::generate_handler![
			get_server_info,
			import_questions,
			read_file_bytes,
			write_file_bytes,
			list_questions,
			get_dashboard_stats,
			list_online_students,
			list_subjects,
			list_exams,
			create_exam,
			list_classes,
			update_exam,
			delete_exam,
			list_exam_sessions,
			reset_exam_session,
			regrade_exam_sessions,
			unlock_exam_session_device,
			add_exam_session_time,
			force_submit_exam_session,
			get_exam_session_detail,
			pantau_ujian,
			pantau_layar_siswa,
			grade_essay_answer,
			get_exam_analytics,
			get_item_analysis_data,
			parse_students_file,
			import_students_rows,
			list_students,
			create_student,
			update_student,
			delete_student,
			fix_student_classes,
			bank_soal_status,
			bank_soal_simpan_token,
			bank_soal_hapus_token,
			bank_soal_katalog_terbaru,
			bank_soal_simpan_wilayah,
			bank_soal_rencana,
			bank_soal_publikasikan,
			bank_soal_hapus_paket,
			bank_soal_pilihan_sekolah,
			bank_soal_simpan_pilihan,
			paket_sekolah_rencana,
			paket_sekolah_publikasikan,
			paket_sekolah_hapus,
			paket_sekolah_lihat_siswa,
			paket_sekolah_simpan_siswa,
			paket_sekolah_daftar_sekolah,
			paket_sekolah_simpan_sekolah,
			paket_sekolah_siapkan_soal,
			regenerate_student_pins,
			count_legacy_student_pins,
			list_schools,
			students_by_school,
			preview_tarik_siswa,
			simpan_tarik_siswa,
			list_schools_from_source,
			get_question,
			create_question,
			update_question,
			delete_question,
			save_question_image,
			backup_now,
			list_backups,
			restore_backup,
			gabung_hasil_rencana,
			gabung_hasil,
			pindah_nama_file,
			pindah_simpan,
			pindah_pulihkan,
			pindah_tampilkan,
			info_perangkat,
			matikan_server,
			android_path_sementara,
			android_salin_dari_uri,
			android_salin_ke_uri,
			reset_summary,
			reset_all_data,
			load_image_data_url,
			save_question_image_bytes,
			export_jenis_soal,
			get_school,
			update_school,
			list_classes_full,
			create_class,
			update_class,
			delete_class,
			reorder_classes,
			create_subject,
			update_subject,
			delete_subject,
			reorder_subjects,
			list_question_types,
			create_question_type,
			update_question_type,
			delete_question_type,
			delete_question_type_scoped
		])
		.run(tauri::generate_context!())
		.expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
	use super::validate_safe_user_file_path;

	#[test]
	fn every_import_format_can_be_read() {
		for name in ["naskah.docx", "naskah.PDF", "soal.xlsx", "soal.csv", "bank.md", "gambar.png"] {
			assert!(validate_safe_user_file_path(name).is_ok(), "{name} harus bisa dibaca untuk import");
		}
	}

	#[test]
	fn rejects_parent_dirs_and_other_extensions() {
		assert!(validate_safe_user_file_path("../rahasia.docx").is_err());
		assert!(validate_safe_user_file_path("program.exe").is_err());
		assert!(validate_safe_user_file_path("cbt.sqlite").is_err());
	}
}

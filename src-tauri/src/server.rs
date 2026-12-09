use crate::db::{self, Db};
use crate::exam_session::{self, ERR_SESSION};
use crate::rate_limit::RateLimiter;
use axum::{
	extract::{ConnectInfo, State},
	http::StatusCode,
	response::Redirect,
	routing::{get, post},
	Json, Router
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
#[cfg(not(target_os = "android"))]
use std::net::{ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tower_http::services::{ServeDir, ServeFile};

// Port 80 means students can open just the LAN IP with no ":port" suffix — much
// friendlier to type on a phone. Falls back to 8080+ if 80 is already taken (e.g. by
// IIS or Skype), then keeps scanning upward.
pub const PREFERRED_PORT: u16 = 80;
const PORT_SCAN_RANGE: u16 = 100;
const FALLBACK_PORT: u16 = 8080;

type ApiError = (StatusCode, String);

// Set once the server has actually bound; None until then (or if every port in range is taken).
pub type PortState = Arc<Mutex<Option<u16>>>;

// ponytail: in-memory presence, keyed by NISN, so re-login just refreshes the timestamp.
// Resets on app restart, no history kept — good enough for "who's online right now".
pub type LoginState = Arc<Mutex<HashMap<String, OnlineStudent>>>;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineStudent {
	pub nisn: String,
	pub name: String,
	pub logged_in_at: u64,
	#[serde(skip)]
	presence_token: String
}

pub fn list_online(state: &LoginState) -> Vec<OnlineStudent> {
	let mut list: Vec<OnlineStudent> = state.lock().unwrap().values().cloned().collect();
	list.sort_by_key(|student| std::cmp::Reverse(student.logged_in_at));
	list
}

#[derive(Clone)]
struct AppState {
	db: Db,
	login_state: LoginState,
	limiter: Arc<RateLimiter>
}

// Query SQLite bersifat blocking, jadi dijalankan di luar thread async supaya permintaan siswa
// lain tidak ikut tertahan.
async fn blocking<T, F>(task: F) -> Result<T, String>
where
	T: Send + 'static,
	F: FnOnce() -> Result<T, String> + Send + 'static
{
	tokio::task::spawn_blocking(task).await.map_err(|e| e.to_string())?
}

// 4xx berarti permintaan ditolak secara final, 5xx berarti aman untuk dicoba ulang oleh siswa.
fn exam_error(message: String) -> ApiError {
	let status = if message == ERR_SESSION {
		StatusCode::UNAUTHORIZED
	} else if exam_session::is_final_rejection(&message) {
		StatusCode::BAD_REQUEST
	} else {
		StatusCode::INTERNAL_SERVER_ERROR
	};
	(status, message)
}

fn ensure_not_limited(state: &AppState, ip: IpAddr, nisn: &str) -> Result<(), ApiError> {
	match state.limiter.check(ip, nisn) {
		Some(seconds) => Err((StatusCode::TOO_MANY_REQUESTS, format!("Terlalu banyak percobaan gagal. Coba lagi dalam {seconds} detik."))),
		None => Ok(())
	}
}

async fn health(State(state): State<AppState>) -> Json<Value> {
	let ok = blocking(move || Ok(db::ping(&state.db))).await.unwrap_or(false);
	Json(json!({ "status": if ok { "ok" } else { "db_error" } }))
}

// Judul layar awal siswa: jenis ujian hari ini (mis. "SAS Ganjil 2026/2027"), atau null bila tidak ada
// atau beragam. Tidak berisi data siswa, jadi aman dibuka sebelum login.
async fn info(State(state): State<AppState>) -> Json<Value> {
	let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
	let jenis = blocking(move || exam_session::active_jenis(&state.db, now)).await.ok().flatten();
	Json(json!({ "jenis": jenis }))
}

// Siswa cukup memakai NISN. Nama tidak lagi diminta, jadi field lain dari klien lama diabaikan.
#[derive(Deserialize)]
struct LoginPayload {
	nisn: String
}

async fn login(
	State(state): State<AppState>,
	ConnectInfo(peer): ConnectInfo<SocketAddr>,
	Json(payload): Json<LoginPayload>
) -> Result<Json<Value>, ApiError> {
	let ip = peer.ip();
	ensure_not_limited(&state, ip, &payload.nisn)?;

	let db = state.db.clone();
	let nisn = payload.nisn.clone();
	let found = blocking(move || Ok(db::find_student(&db, &nisn)))
		.await
		.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

	let Some(name) = found else {
		state.limiter.record_failure(ip, &payload.nisn);
		return Err((StatusCode::UNAUTHORIZED, exam_session::ERR_IDENTITY.to_string()));
	};

	let nisn = payload.nisn.trim().to_string();
	let presence_token = db::generate_secret();
	let logged_in_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
	state.login_state.lock().unwrap().insert(
		nisn.clone(),
		OnlineStudent { nisn, name: name.clone(), logged_in_at, presence_token: presence_token.clone() }
	);
	Ok(Json(json!({ "name": name, "presenceToken": presence_token })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogoutPayload {
	nisn: String,
	#[serde(default)]
	presence_token: String
}

async fn logout(State(state): State<AppState>, Json(payload): Json<LogoutPayload>) -> StatusCode {
	let mut online = state.login_state.lock().unwrap();
	let nisn = payload.nisn.trim();
	if online.get(nisn).is_some_and(|s| db::secrets_match(&s.presence_token, &payload.presence_token)) {
		online.remove(nisn);
	}
	StatusCode::OK
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JoinPayload {
	token: String,
	nisn: String,
	#[serde(default)]
	pin: Option<String>,
	#[serde(default)]
	device_token: Option<String>,
	// Dikirim halaman ujian yang di-refresh agar siswa langsung kembali ke ujiannya.
	#[serde(default)]
	session_token: Option<String>
}

async fn exam_join(
	State(state): State<AppState>,
	ConnectInfo(peer): ConnectInfo<SocketAddr>,
	Json(payload): Json<JoinPayload>
) -> Result<Json<exam_session::JoinResponse>, ApiError> {
	let ip = peer.ip();
	ensure_not_limited(&state, ip, &payload.nisn)?;

	let db = state.db.clone();
	let nisn = payload.nisn.clone();
	let result = blocking(move || {
		exam_session::join_resuming(
			&db,
			&payload.token,
			&payload.nisn,
			payload.pin.as_deref(),
			payload.device_token.as_deref(),
			payload.session_token.as_deref()
		)
	})
	.await;

	match result {
		Ok(joined) => {
			state.limiter.clear_student(ip, &nisn);
			Ok(Json(joined))
		}
		// 428 memberi tahu halaman ujian agar memunculkan kolom PIN, bukan menampilkan kegagalan biasa.
		Err(message) if message == exam_session::ERR_PIN_REQUIRED => Err((StatusCode::PRECONDITION_REQUIRED, message)),
		Err(message) => {
			if exam_session::is_credential_error(&message) {
				state.limiter.record_failure(ip, &nisn);
			}
			Err((StatusCode::BAD_REQUEST, message))
		}
	}
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnswerPayload {
	session_id: i64,
	session_token: String,
	question_id: i64,
	option_key: String,
	#[serde(default)]
	is_doubtful: Option<bool>
}

async fn exam_answer(
	State(state): State<AppState>,
	Json(payload): Json<AnswerPayload>
) -> Result<Json<exam_session::AnswerResponse>, ApiError> {
	blocking(move || {
		exam_session::answer(
			&state.db,
			payload.session_id,
			&payload.session_token,
			payload.question_id,
			&payload.option_key,
			payload.is_doubtful
		)
	})
	.await
	.map(Json)
	.map_err(exam_error)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitPayload {
	session_id: i64,
	session_token: String
}

async fn exam_submit(
	State(state): State<AppState>,
	Json(payload): Json<SubmitPayload>
) -> Result<Json<exam_session::SubmitResponse>, ApiError> {
	blocking(move || exam_session::submit(&state.db, payload.session_id, &payload.session_token))
		.await
		.map(Json)
		.map_err(exam_error)
}

async fn exam_submit_pg(State(state): State<AppState>, Json(payload): Json<SubmitPayload>) -> Result<StatusCode, ApiError> {
	blocking(move || exam_session::submit_pg(&state.db, payload.session_id, &payload.session_token))
		.await
		.map(|_| StatusCode::OK)
		.map_err(exam_error)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PresencePayload {
	session_id: i64,
	session_token: String,
	event: String,
	// Soal yang sedang dibuka siswa; boleh tidak ada (halaman versi lama).
	#[serde(default)]
	soal_id: Option<i64>
}

// Laporan halaman ujian: siswa keluar/kembali ke halaman, atau sinyal "masih aktif".
async fn exam_presence(State(state): State<AppState>, Json(payload): Json<PresencePayload>) -> Result<StatusCode, ApiError> {
	if !matches!(payload.event.as_str(), "keluar" | "kembali" | "aktif") {
		return Err((StatusCode::BAD_REQUEST, "Jenis laporan kehadiran tidak dikenal".to_string()));
	}
	blocking(move || exam_session::presence_at(&state.db, payload.session_id, &payload.session_token, &payload.event, payload.soal_id))
		.await
		.map(|_| StatusCode::NO_CONTENT)
		.map_err(exam_error)
}

fn is_valid_lan_ipv4(ip: &Ipv4Addr) -> bool {
	if ip.is_loopback() || ip.is_unspecified() || ip.is_broadcast() {
		return false;
	}
	let octets = ip.octets();
	// Exclude APIPA link-local 169.254.x.x
	!(octets[0] == 169 && octets[1] == 254)
}

fn ipv4_priority(ip: &Ipv4Addr) -> u8 {
	let o = ip.octets();
	if o[0] == 192 && o[1] == 168 {
		0
	} else if o[0] == 10 {
		1
	} else if o[0] == 172 && (16..=31).contains(&o[1]) {
		2
	} else {
		3
	}
}

// Antarmuka yang bisa dijangkau perangkat siswa di Android: WiFi, hotspot, LAN (IFP), dan tethering
// USB. Data seluler (rmnet, ccmni, ...) tidak pernah dipakai: siswa tidak bisa menjangkaunya, dan
// cara UDP di bawah memilihnya bila data seluler menyala.
#[cfg_attr(not(any(test, target_os = "android")), allow(dead_code))]
fn antarmuka_lokal(nama: &str) -> bool {
	["wlan", "swlan", "ap", "softap", "eth", "en", "rndis", "usb", "bt-pan"].iter().any(|awal| nama.starts_with(awal))
}

#[cfg(target_os = "android")]
fn android_lan_ips() -> Vec<(String, Ipv4Addr)> {
	let mut hasil = Vec::new();
	let mut daftar: *mut libc::ifaddrs = std::ptr::null_mut();
	// SAFETY: getifaddrs mengisi daftar berantai yang dibebaskan dengan freeifaddrs di bawah; setiap
	// pointer diperiksa null sebelum dibaca.
	unsafe {
		if libc::getifaddrs(&mut daftar) != 0 {
			return hasil;
		}
		let mut cur = daftar;
		while !cur.is_null() {
			let ifa = &*cur;
			if !ifa.ifa_addr.is_null() && i32::from((*ifa.ifa_addr).sa_family) == libc::AF_INET {
				let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
				let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
				let nama = std::ffi::CStr::from_ptr(ifa.ifa_name).to_string_lossy().into_owned();
				hasil.push((nama, ip));
			}
			cur = ifa.ifa_next;
		}
		libc::freeifaddrs(daftar);
	}
	hasil
}

#[cfg(target_os = "android")]
pub fn local_lan_ips() -> Vec<String> {
	let mut candidates: Vec<Ipv4Addr> = Vec::new();
	for (nama, ip) in android_lan_ips() {
		if antarmuka_lokal(&nama) && is_valid_lan_ipv4(&ip) && !candidates.contains(&ip) {
			candidates.push(ip);
		}
	}
	candidates.sort_by_key(ipv4_priority);
	candidates.into_iter().map(|ip| ip.to_string()).collect()
}

#[cfg(not(target_os = "android"))]
pub fn local_lan_ips() -> Vec<String> {
	let mut candidates: Vec<Ipv4Addr> = Vec::new();
	let mut push_ip = |ip: Ipv4Addr| {
		if is_valid_lan_ipv4(&ip) && !candidates.contains(&ip) {
			candidates.push(ip);
		}
	};

	// 1. Probe common routes via UDP (works even offline when a local gateway or subnet exists)
	for target in ["8.8.8.8:80", "192.168.1.1:80", "192.168.0.1:80", "10.0.0.1:80", "172.16.0.1:80"] {
		if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
			if socket.connect(target).is_ok() {
				if let Ok(addr) = socket.local_addr() {
					if let IpAddr::V4(v4) = addr.ip() {
						push_ip(v4);
					}
				}
			}
		}
	}

	// 2. Resolve local hostname addresses (enumerates all active NIC IPv4s on Windows/macOS/Linux)
	if let Ok(host) = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")) {
		if let Ok(addrs) = (host.as_str(), 0u16).to_socket_addrs() {
			for sock in addrs {
				if let IpAddr::V4(v4) = sock.ip() {
					push_ip(v4);
				}
			}
		}
	}

	candidates.sort_by_key(ipv4_priority);
	candidates.into_iter().map(|ip| ip.to_string()).collect()
}

pub fn local_lan_ip() -> Option<String> {
	local_lan_ips().into_iter().next()
}

async fn bind_first_available(preferred: u16) -> Option<(tokio::net::TcpListener, u16)> {
	for port in preferred..preferred.saturating_add(PORT_SCAN_RANGE) {
		let addr = SocketAddr::from(([0, 0, 0, 0], port));
		if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
			return Some((listener, port));
		}
	}
	None
}

fn router(state: AppState, static_dir: &Path, uploads_dir: &Path) -> Router {
	// SPA fallback: any path that isn't a real static file (e.g. a hidden page like
	// /cbt that the prerender crawler never linked to) serves index.html instead of 404.
	let spa = ServeDir::new(static_dir).not_found_service(ServeFile::new(static_dir.join("index.html")));

	Router::new()
		// Siswa biasanya hanya mengetik alamat IP. Halaman admin tidak berguna di browser (datanya
		// hanya lewat aplikasi desktop), jadi alamat utama langsung dibawa ke portal ujian.
		.route("/", get(|| async { Redirect::temporary("/cbt") }))
		.route("/api/health", get(health))
		.route("/api/info", get(info))
		.route("/api/login", post(login))
		.route("/api/logout", post(logout))
		.route("/api/exam/join", post(exam_join))
		.route("/api/exam/answer", post(exam_answer))
		.route("/api/exam/submit-pg", post(exam_submit_pg))
		.route("/api/exam/submit", post(exam_submit))
		.route("/api/exam/presence", post(exam_presence))
		.with_state(state)
		.nest_service("/uploads", ServeDir::new(uploads_dir))
		.fallback_service(spa)
}

pub async fn serve(db: Db, static_dir: PathBuf, uploads_dir: PathBuf, port_state: PortState, login_state: LoginState) {
	let bound = match bind_first_available(PREFERRED_PORT).await {
		Some(result) => Some(result),
		None => bind_first_available(FALLBACK_PORT).await
	};
	let Some((listener, port)) = bound else {
		eprintln!("[cbt-server] no free port found, server not started");
		return;
	};

	*port_state.lock().unwrap() = Some(port);
	println!("[cbt-server] listening on 0.0.0.0:{port} (LAN IP: {:?})", local_lan_ip());

	let state = AppState { db, login_state, limiter: Arc::default() };
	let app = router(state, &static_dir, &uploads_dir);

	axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.expect("CBT server crashed");
}

#[cfg(test)]
mod tests {
	use super::*;
	use axum::{
		body::Body,
		extract::connect_info::MockConnectInfo,
		http::{header, Request}
	};
	use http_body_util::BodyExt;
	use rusqlite::params;
	use tower::ServiceExt;

	struct TestApp {
		app: Router,
		db: Db,
		login_state: LoginState,
		dir: PathBuf,
		question_id: i64
	}

	impl Drop for TestApp {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.dir);
		}
	}

	fn test_app() -> TestApp {
		// Jam Windows kasar, jadi dua test paralel bisa mendapat waktu yang sama. Penghitung menjamin folder unik.
		static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
		let seq = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
		let dir = std::env::temp_dir().join(format!("niluji_server_test_{}_{seq}_{nanos}", std::process::id()));
		let db = db::open(&dir);
		let question_id = {
			let conn = db.lock().unwrap();
			conn.execute(
				"INSERT INTO students (nisn, name, class, pin) VALUES ('111', 'Siswa A', '6', '111111'), ('222', 'Siswa B', '6', '222222')",
				[]
			)
			.unwrap();
			conn.execute("INSERT INTO subjects (name) VALUES ('Uji Server')", []).unwrap();
			let subject = conn.last_insert_rowid();
			conn.execute("INSERT INTO questions (subject_id, class, question_text, answer_key, score) VALUES (?1, '6', 'Soal', 'A', 1)", params![subject]).unwrap();
			let question = conn.last_insert_rowid();
			conn.execute("INSERT INTO question_options (question_id, option_key, option_text) VALUES (?1, 'A', 'x'), (?1, 'B', 'y')", params![question]).unwrap();
			conn.execute(
				"INSERT INTO exams (subject_id, class, title, duration, question_count, token, require_pin) VALUES (?1, '6', 'Ujian', 30, 1, 'TOKEN1', 1)",
				params![subject]
			)
			.unwrap();
			question
		};
		let login_state = LoginState::default();
		let state = AppState { db: db.clone(), login_state: login_state.clone(), limiter: Arc::default() };
		let app = router(state, &dir, &dir).layer(MockConnectInfo(SocketAddr::from(([192, 168, 1, 50], 5000))));
		TestApp { app, db, login_state, dir, question_id }
	}

	async fn post_json(app: &Router, path: &str, body: Value) -> (StatusCode, Value, String) {
		let request = Request::post(path).header(header::CONTENT_TYPE, "application/json").body(Body::from(body.to_string())).unwrap();
		let response = app.clone().oneshot(request).await.unwrap();
		let status = response.status();
		let bytes = response.into_body().collect().await.unwrap().to_bytes();
		let text = String::from_utf8_lossy(&bytes).to_string();
		(status, serde_json::from_str(&text).unwrap_or(Value::Null), text)
	}

	async fn join(app: &Router, nisn: &str, pin: &str, device: &str) -> Value {
		let body = json!({ "token": "token1", "nisn": nisn, "pin": pin, "deviceToken": device });
		let (status, value, text) = post_json(app, "/api/exam/join", body).await;
		assert_eq!(status, StatusCode::OK, "{text}");
		value
	}

	#[tokio::test]
	async fn student_cannot_answer_or_submit_for_another_session_over_http() {
		let t = test_app();
		let victim = join(&t.app, "111", "111111", "hp-a").await;
		let attacker = join(&t.app, "222", "222222", "hp-b").await;
		let victim_id = victim["sessionId"].as_i64().unwrap();

		let forged = json!({
			"sessionId": victim_id,
			"sessionToken": attacker["sessionToken"],
			"questionId": t.question_id,
			"optionKey": "B"
		});
		assert_eq!(post_json(&t.app, "/api/exam/answer", forged).await.0, StatusCode::UNAUTHORIZED);

		let without_token = json!({ "sessionId": victim_id, "questionId": t.question_id, "optionKey": "B" });
		assert_eq!(post_json(&t.app, "/api/exam/answer", without_token).await.0, StatusCode::UNPROCESSABLE_ENTITY);

		let forged_submit = json!({ "sessionId": victim_id, "sessionToken": attacker["sessionToken"] });
		assert_eq!(post_json(&t.app, "/api/exam/submit", forged_submit.clone()).await.0, StatusCode::UNAUTHORIZED);
		assert_eq!(post_json(&t.app, "/api/exam/submit-pg", forged_submit).await.0, StatusCode::UNAUTHORIZED);

		let submitted: Option<i64> =
			t.db.lock().unwrap().query_row("SELECT submitted_at FROM exam_sessions WHERE id = ?1", params![victim_id], |r| r.get(0)).unwrap();
		assert!(submitted.is_none());
	}

	#[tokio::test]
	async fn owner_can_finish_the_exam_over_http_and_retry_submit() {
		let t = test_app();
		let joined = join(&t.app, "111", "111111", "hp-a").await;
		assert!(joined["questions"][0].get("answerKey").is_none(), "kunci jawaban tidak boleh dikirim ke siswa");

		let auth = json!({ "sessionId": joined["sessionId"], "sessionToken": joined["sessionToken"] });
		let answer = json!({
			"sessionId": joined["sessionId"],
			"sessionToken": joined["sessionToken"],
			"questionId": t.question_id,
			"optionKey": "A"
		});
		assert_eq!(post_json(&t.app, "/api/exam/answer", answer.clone()).await.0, StatusCode::OK);

		let (status, value, _) = post_json(&t.app, "/api/exam/submit", auth.clone()).await;
		assert_eq!(status, StatusCode::OK);
		assert_eq!(value["score"], 100.0);
		assert_eq!(post_json(&t.app, "/api/exam/submit", auth).await.0, StatusCode::OK);

		let (status, _, text) = post_json(&t.app, "/api/exam/answer", answer).await;
		assert_eq!(status, StatusCode::BAD_REQUEST);
		assert_eq!(text, exam_session::ERR_SUBMITTED);
	}

	#[tokio::test]
	async fn repeated_wrong_pins_are_throttled() {
		let t = test_app();
		let body = json!({ "token": "TOKEN1", "nisn": "111", "pin": "000000", "deviceToken": "hp" });
		let mut last = StatusCode::OK;
		for _ in 0..8 {
			last = post_json(&t.app, "/api/exam/join", body.clone()).await.0;
			assert_ne!(last, StatusCode::OK);
		}
		assert_eq!(last, StatusCode::BAD_REQUEST);
		let correct = json!({ "token": "TOKEN1", "nisn": "111", "pin": "111111", "deviceToken": "hp" });
		assert_eq!(post_json(&t.app, "/api/exam/join", correct).await.0, StatusCode::TOO_MANY_REQUESTS);
	}

	#[tokio::test]
	async fn missing_pin_asks_for_it_without_counting_as_a_failure() {
		let t = test_app();
		let body = json!({ "token": "TOKEN1", "nisn": "111", "deviceToken": "hp" });
		for _ in 0..10 {
			let (status, _, text) = post_json(&t.app, "/api/exam/join", body.clone()).await;
			assert_eq!(status, StatusCode::PRECONDITION_REQUIRED);
			assert_eq!(text, exam_session::ERR_PIN_REQUIRED);
		}
		join(&t.app, "111", "111111", "hp").await;
	}

	#[tokio::test]
	async fn info_shows_todays_jenis_before_login() {
		let t = test_app();
		let get_info = || async {
			let response = t.app.clone().oneshot(Request::get("/api/info").body(Body::empty()).unwrap()).await.unwrap();
			assert_eq!(response.status(), StatusCode::OK);
			let bytes = response.into_body().collect().await.unwrap().to_bytes();
			serde_json::from_slice::<Value>(&bytes).unwrap()
		};
		assert_eq!(get_info().await["jenis"], Value::Null);

		let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
		t.db.lock()
			.unwrap()
			.execute("UPDATE exams SET jenis = 'SAS Ganjil 2026/2027', scheduled_at = ?1, window_end = ?2", params![now - 60, now + 3600])
			.unwrap();
		assert_eq!(get_info().await["jenis"], "SAS Ganjil 2026/2027");
	}

	#[tokio::test]
	async fn root_address_goes_straight_to_the_exam_portal() {
		let t = test_app();
		let response = t.app.clone().oneshot(Request::get("/").body(Body::empty()).unwrap()).await.unwrap();
		assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
		assert_eq!(response.headers()["location"], "/cbt");
	}

	#[tokio::test]
	async fn login_needs_only_the_nisn() {
		let t = test_app();
		let (status, login, _) = post_json(&t.app, "/api/login", json!({ "nisn": " 111 " })).await;
		assert_eq!(status, StatusCode::OK);
		assert_eq!(login["name"], "Siswa A");
		assert_eq!(post_json(&t.app, "/api/login", json!({ "nisn": "999" })).await.0, StatusCode::UNAUTHORIZED);
	}

	#[tokio::test]
	async fn logout_requires_the_presence_token() {
		let t = test_app();
		let login_body = json!({ "nisn": "111" });
		let (status, login, _) = post_json(&t.app, "/api/login", login_body).await;
		assert_eq!(status, StatusCode::OK);

		post_json(&t.app, "/api/logout", json!({ "nisn": "111", "presenceToken": "salah" })).await;
		assert_eq!(list_online(&t.login_state).len(), 1);

		post_json(&t.app, "/api/logout", json!({ "nisn": "111", "presenceToken": login["presenceToken"] })).await;
		assert!(list_online(&t.login_state).is_empty());
	}

	#[test]
	fn only_final_rejections_stop_client_retries() {
		assert_eq!(exam_error(ERR_SESSION.to_string()).0, StatusCode::UNAUTHORIZED);
		assert_eq!(exam_error(exam_session::ERR_TIME_UP.to_string()).0, StatusCode::BAD_REQUEST);
		assert_eq!(exam_error("database is locked".to_string()).0, StatusCode::INTERNAL_SERVER_ERROR);
	}

	#[test]
	fn android_hanya_memakai_jaringan_yang_terjangkau_siswa() {
		for nama in ["wlan0", "swlan0", "ap0", "softap0", "eth0", "rndis0", "bt-pan"] {
			assert!(antarmuka_lokal(nama), "{nama}");
		}
		for nama in ["rmnet_data0", "ccmni0", "v4-rmnet_data0", "lo", "tun0", "dummy0"] {
			assert!(!antarmuka_lokal(nama), "{nama}");
		}
	}
}

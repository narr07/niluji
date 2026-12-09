// Uji beban NILUJI Server: banyak siswa tiruan mengerjakan ujian bersamaan lewat jaringan.
//
//   bun scripts/uji-beban-siswa.ts isi                       isi data uji lewat DevTools (port 9222, build debug)
//   bun scripts/uji-beban-siswa.ts beban http://IP 25,50,100 jalankan beban bertahap
//
// Data uji: mapel pertama, kelas pertama, jenis "Uji Beban", 30 soal PG, token UJIBEBAN, dan siswa
// fiktif "Siswa Uji NNN" dengan NISN 9990000NNN. Hanya untuk perangkat uji, bukan data sekolah asli.
//
// Jeda antarjawaban 0,5–2 detik (siswa sungguhan ±1 menit per soal), jadi beban ini jauh lebih
// berat daripada ujian sebenarnya.

const TOKEN = "UJIBEBAN";
const JENIS = "Uji Beban";
const JUMLAH_SOAL = 30;
const JUMLAH_SISWA = 325;
const nisnKe = (i: number) => `9990${String(i).padStart(6, "0")}`;

const [mode, ...argumen] = process.argv.slice(2);

// ---------- Isi data uji lewat DevTools WebView ----------

const isi = async () => {
	const daftar = await (await fetch("http://127.0.0.1:9222/json")).json() as { type: string, webSocketDebuggerUrl: string }[];
	const target = daftar.find((t) => t.type === "page");
	if (!target) throw new Error("WebView NILUJI Server tidak ditemukan di DevTools (port 9222).");
	const ws = new WebSocket(target.webSocketDebuggerUrl);
	await new Promise((ok, gagal) => {
		ws.onopen = ok;
		ws.onerror = gagal;
	});
	let nomor = 0;
	const menunggu = new Map<number, (v: { result?: { result?: { value?: unknown }, exceptionDetails?: { text?: string } } }) => void>();
	ws.onmessage = (e) => {
		const p = JSON.parse(String(e.data));
		menunggu.get(p.id)?.(p);
		menunggu.delete(p.id);
	};
	const invoke = (cmd: string, args: Record<string, unknown> = {}) =>
		new Promise<unknown>((ok, gagal) => {
			const id = ++nomor;
			menunggu.set(id, (j) => {
				const v = j.result?.result?.value as { ok?: unknown, galat?: string } | undefined;
				if (v && "galat" in v) gagal(new Error(`${cmd}: ${v.galat}`));
				else ok(v?.ok);
			});
			const ekspresi = `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})
				.then((ok) => ({ ok }), (e) => ({ galat: String(e) }))`;
			ws.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression: ekspresi, awaitPromise: true, returnByValue: true } }));
		});

	const ujian = await invoke("list_exams") as { token: string }[];
	if (ujian.some((u) => u.token === TOKEN)) {
		console.log(`Data uji sudah ada (token ${TOKEN}).`);
		ws.close();
		return;
	}
	const mapel = (await invoke("list_subjects") as { id: number, name: string }[])[0];
	const kelas = (await invoke("list_classes_full") as { title: string }[])[0];
	if (!mapel || !kelas) throw new Error("Belum ada mapel atau kelas di aplikasi.");
	console.log(`Mapel: ${mapel.name}, kelas: ${kelas.title}`);

	await invoke("create_question_type", { name: JENIS, description: "Data uji beban", class: kelas.title, subjectId: mapel.id }).catch(() => {});
	for (let i = 1; i <= JUMLAH_SOAL; i++) {
		await invoke("create_question", {
			input: {
				subjectId: mapel.id,
				class: kelas.title,
				jenis: JENIS,
				questionText: `Soal uji beban nomor ${i}: berapa ${i} + ${i}?`,
				questionType: "multiple_choice",
				image: null,
				score: 1,
				optionA: String(i * 2),
				optionB: String(i * 2 + 1),
				optionC: String(i * 2 + 2),
				optionD: String(i * 2 + 3),
				optionE: null,
				optionAImage: null,
				optionBImage: null,
				optionCImage: null,
				optionDImage: null,
				optionEImage: null,
				correctOption: "A"
			}
		});
	}
	console.log(`${JUMLAH_SOAL} soal dibuat.`);
	for (let i = 1; i <= JUMLAH_SISWA; i++) {
		await invoke("create_student", { nisn: nisnKe(i), name: `Siswa Uji ${String(i).padStart(3, "0")}`, class: kelas.title, rombel: null }).catch(() => {});
	}
	console.log(`${JUMLAH_SISWA} siswa fiktif dibuat.`);
	const sekarang = Math.floor(Date.now() / 1000);
	await invoke("create_exam", {
		subjectId: mapel.id,
		class: kelas.title,
		jenis: JENIS,
		title: "Uji Beban Server",
		duration: 120,
		scheduledAt: sekarang - 60,
		windowEnd: sekarang + 6 * 3600,
		token: TOKEN,
		randomizePg: true,
		randomizeEssay: false,
		randomizeOptions: true,
		requirePin: false,
		pgWeight: 100,
		nilaiEsai: null
	});
	console.log(`Ujian dibuat, token ${TOKEN}, berlaku 6 jam.`);
	ws.close();
};

// ---------- Beban: siswa tiruan ----------

interface Catatan { jenis: string, ms: number, ok: boolean, status: number }

const jeda = (ms: number) => new Promise((ok) => setTimeout(ok, ms));
const acak = (min: number, max: number) => min + Math.random() * (max - min);

const panggil = async (catat: Catatan[], basis: string, jenis: string, path: string, body: unknown) => {
	const mulai = performance.now();
	try {
		const r = await fetch(`${basis}${path}`, {
			method: "POST",
			headers: { "content-type": "application/json" },
			body: JSON.stringify(body),
			signal: AbortSignal.timeout(15000)
		});
		const teks = await r.text();
		catat.push({ jenis, ms: performance.now() - mulai, ok: r.ok, status: r.status });
		if (!r.ok) throw new Error(`${jenis} ${r.status}: ${teks.slice(0, 120)}`);
		return teks ? JSON.parse(teks) : null;
	} catch (e) {
		if (!(e instanceof Error && e.message.startsWith(jenis))) catat.push({ jenis, ms: performance.now() - mulai, ok: false, status: 0 });
		throw e;
	}
};

const siswa = async (catat: Catatan[], galat: string[], basis: string, nisn: string) => {
	try {
		// Siswa datang tidak serentak persis, tersebar dalam 10 detik pertama.
		await jeda(acak(0, 10000));
		await panggil(catat, basis, "login", "/api/login", { nisn });
		const j = await panggil(catat, basis, "masuk ujian", "/api/exam/join", { token: TOKEN, nisn, pin: null, deviceToken: null });
		const sesi = { sessionId: j.sessionId, sessionToken: j.sessionToken };
		let terakhirAktif = performance.now();
		for (const q of j.questions as { id: number, options: { key: string }[] }[]) {
			await jeda(acak(500, 2000));
			const pilihan = q.options[Math.floor(Math.random() * q.options.length)]!.key;
			await panggil(catat, basis, "jawab", "/api/exam/answer", { ...sesi, questionId: q.id, optionKey: pilihan, isDoubtful: false });
			if (performance.now() - terakhirAktif > 5000) {
				await panggil(catat, basis, "sinyal aktif", "/api/exam/presence", { ...sesi, event: "aktif", soalId: q.id });
				terakhirAktif = performance.now();
			}
		}
		await panggil(catat, basis, "kumpulkan", "/api/exam/submit", sesi);
	} catch (e) {
		galat.push(`${nisn}: ${e instanceof Error ? e.message : String(e)}`);
	}
};

const persentil = (xs: number[], p: number) => {
	if (!xs.length) return 0;
	const urut = [...xs].sort((a, b) => a - b);
	return urut[Math.min(urut.length - 1, Math.floor((p / 100) * urut.length))]!;
};

const beban = async () => {
	const basis = (argumen[0] ?? "").replace(/\/$/, "");
	const tingkat = (argumen[1] ?? "25").split(",").map(Number);
	if (!basis) throw new Error("Pakai: bun scripts/uji-beban-siswa.ts beban http://IP 25,50,100");
	let berikut = 1;
	for (const n of tingkat) {
		if (berikut + n - 1 > JUMLAH_SISWA) {
			console.log(`Siswa fiktif habis; tingkat ${n} dilewati.`);
			break;
		}
		const catat: Catatan[] = [];
		const galat: string[] = [];
		const mulai = performance.now();
		await Promise.all(Array.from({ length: n }, (_, i) => siswa(catat, galat, basis, nisnKe(berikut + i))));
		berikut += n;
		const detik = (performance.now() - mulai) / 1000;
		const jawab = catat.filter((c) => c.jenis === "jawab" && c.ok).map((c) => c.ms);
		const semua = catat.filter((c) => c.ok).map((c) => c.ms);
		const gagal = catat.filter((c) => !c.ok).length;
		const selesai = n - galat.length;
		console.log(`\n=== ${n} siswa bersamaan ===`);
		console.log(`Selesai mengumpulkan: ${selesai}/${n} siswa dalam ${detik.toFixed(0)} detik`);
		console.log(`Permintaan: ${catat.length} (gagal ${gagal}), rata-rata ${(catat.length / detik).toFixed(1)} per detik`);
		console.log(`Waktu jawab tersimpan: median ${persentil(jawab, 50).toFixed(0)} ms, 95% di bawah ${persentil(jawab, 95).toFixed(0)} ms, terlama ${Math.max(0, ...jawab).toFixed(0)} ms`);
		console.log(`Semua permintaan: 95% di bawah ${persentil(semua, 95).toFixed(0)} ms`);
		for (const g of galat.slice(0, 5)) console.log(`  galat: ${g}`);
		const aman = gagal === 0 && persentil(jawab, 95) < 1000;
		console.log(aman ? "HASIL: aman" : "HASIL: mulai berat (ada gagal atau 95% jawaban > 1 detik)");
		if (gagal > n) break;
		await jeda(5000);
	}
};

if (mode === "isi") await isi();
else if (mode === "beban") await beban();
else console.log("Pakai: bun scripts/uji-beban-siswa.ts isi | beban http://IP 25,50,100");

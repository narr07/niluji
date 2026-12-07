// Analisis butir soal klasik untuk export Excel: tingkat kesukaran (P), daya beda (D) dengan
// kelompok atas/bawah 27%, korelasi point-biserial, efektivitas pengecoh, dan reliabilitas KR-20.
// Data mentahnya dari command `get_item_analysis_data` (src-tauri/src/exam_session.rs).

export interface AnalisisSesi {
	sessionId: number
	studentName: string
	studentNisn: string
	rombel: string | null
	class: string | null
	subject: string
	jenis: string | null
	examTitle: string
	submitted: boolean
}

export interface AnalisisOpsi {
	key: string
	text: string
}

export interface AnalisisSoalMentah {
	questionId: number
	questionText: string
	questionType: string
	answerKey: string | null
	maxScore: number
	options: AnalisisOpsi[]
}

export interface AnalisisJawaban {
	sessionId: number
	questionId: number
	answer: string | null
	answered: boolean
	correct: boolean
	essayScore: number | null
}

export interface AnalisisData {
	sessions: AnalisisSesi[]
	questions: AnalisisSoalMentah[]
	answers: AnalisisJawaban[]
	pendingCount: number
}

export const ATURAN = {
	// Proporsi peserta untuk kelompok atas dan bawah.
	kelompok: 0.27,
	// Pengecoh dianggap berfungsi bila dipilih minimal 5% peserta.
	pengecohMin: 0.05
} as const;

export type Kelompok = "Atas" | "Tengah" | "Bawah";

export interface HasilSiswa {
	sesi: AnalisisSesi
	peringkat: number
	pgBenar: number
	pgDiterima: number
	pgSkor: number
	pgMaks: number
	nilaiPg: number | null
	esaiSkor: number
	esaiMaks: number
	esaiBelumDinilai: number
	// Dasar peringkat dan pembagian kelompok: nilai PG, atau nilai esai bila ujian tanpa PG.
	nilaiUrut: number
	kelompok: Kelompok
}

export interface StatOpsi {
	key: string
	text: string
	kunci: boolean
	pemilih: number
	proporsi: number
	atas: number
	bawah: number
	status: string
}

export interface StatButir {
	nomor: number
	soal: AnalisisSoalMentah
	esai: boolean
	peserta: number
	benar: number
	salah: number
	kosong: number
	belumDinilai: number
	// Esai: rata-rata skor yang sudah dinilai.
	rataRata: number | null
	p: number | null
	kategoriP: string
	d: number | null
	kategoriD: string
	rpbis: number | null
	opsi: StatOpsi[]
	pengecohBerfungsi: number
	jumlahPengecoh: number
	keputusan: string
	catatan: string[]
}

export interface Ringkasan {
	peserta: number
	belumSelesai: number
	jumlahPg: number
	jumlahEsai: number
	rataRata: number | null
	simpanganBaku: number | null
	median: number | null
	tertinggi: number | null
	terendah: number | null
	kr20: number | null
	kr20Catatan: string
	ukuranKelompok: number
}

export interface StatRombel {
	nama: string
	peserta: number
	rataRata: number | null
	// questionId -> P untuk PG, atau rata-rata/skor maks untuk esai.
	p: Map<number, number | null>
}

export interface HasilAnalisis {
	siswa: HasilSiswa[]
	butir: StatButir[]
	ringkasan: Ringkasan
	rombel: StatRombel[]
}

const bulat = (n: number, digit = 2) => Math.round(n * 10 ** digit) / 10 ** digit;
const rata = (xs: number[]) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null);

// Varians populasi, dipakai juga oleh KR-20.
const varians = (xs: number[]) => {
	const m = rata(xs);
	if (m === null) return null;
	return xs.reduce((sum, x) => sum + (x - m) ** 2, 0) / xs.length;
};

const pearson = (xs: number[], ys: number[]) => {
	const mx = rata(xs);
	const my = rata(ys);
	if (mx === null || my === null) return null;
	let sxy = 0;
	let sxx = 0;
	let syy = 0;
	for (let i = 0; i < xs.length; i++) {
		sxy += (xs[i]! - mx) * (ys[i]! - my);
		sxx += (xs[i]! - mx) ** 2;
		syy += (ys[i]! - my) ** 2;
	}
	return sxx > 0 && syy > 0 ? sxy / Math.sqrt(sxx * syy) : null;
};

export const kategoriP = (p: number | null) => {
	if (p === null) return "-";
	if (p < 0.3) return "Sukar";
	if (p <= 0.7) return "Sedang";
	return "Mudah";
};

export const kategoriD = (d: number | null) => {
	if (d === null) return "-";
	if (d < 0) return "Negatif";
	if (d < 0.2) return "Jelek";
	if (d < 0.4) return "Cukup";
	if (d < 0.7) return "Baik";
	return "Baik Sekali";
};

export const kategoriReliabilitas = (r: number | null) => {
	if (r === null) return "-";
	if (r >= 0.7) return "Tinggi (reliabel)";
	if (r >= 0.4) return "Sedang";
	return "Rendah";
};

export const ukuranKelompok = (n: number) => (n < 2 ? 0 : Math.min(Math.floor(n / 2), Math.max(1, Math.round(n * ATURAN.kelompok))));

const keputusanDariD = (d: number | null) => {
	if (d === null) return "Data belum cukup";
	if (d < 0) return "Dibuang / cek kunci";
	if (d < 0.2) return "Revisi";
	return "Diterima";
};

const namaRombel = (s: AnalisisSesi) => s.rombel || (s.class ? `Kelas ${s.class}` : "Tanpa rombel");

export const analisisSoal = (data: AnalisisData): HasilAnalisis => {
	const soalById = new Map(data.questions.map((q) => [q.questionId, q]));
	const jawabanPerSesi = new Map<number, AnalisisJawaban[]>();
	for (const a of data.answers) {
		if (!soalById.has(a.questionId)) continue;
		if (!jawabanPerSesi.has(a.sessionId)) jawabanPerSesi.set(a.sessionId, []);
		jawabanPerSesi.get(a.sessionId)!.push(a);
	}

	// ---------- Nilai per siswa, peringkat, dan kelompok ----------
	const siswaAwal = data.sessions.map((sesi) => {
		let pgBenar = 0;
		let pgDiterima = 0;
		let pgSkor = 0;
		let pgMaks = 0;
		let esaiSkor = 0;
		let esaiMaks = 0;
		let esaiBelumDinilai = 0;
		for (const a of jawabanPerSesi.get(sesi.sessionId) ?? []) {
			const q = soalById.get(a.questionId)!;
			if (q.questionType === "essay") {
				if (a.essayScore !== null) {
					esaiSkor += a.essayScore;
					esaiMaks += q.maxScore;
				} else if (a.answered) {
					esaiBelumDinilai++;
				} else {
					esaiMaks += q.maxScore;
				}
			} else {
				pgDiterima++;
				pgMaks += q.maxScore;
				if (a.correct) {
					pgBenar++;
					pgSkor += q.maxScore;
				}
			}
		}
		const nilaiPg = pgMaks > 0 ? (pgSkor / pgMaks) * 100 : null;
		const nilaiUrut = nilaiPg ?? (esaiMaks > 0 ? (esaiSkor / esaiMaks) * 100 : 0);
		return { sesi, pgBenar, pgDiterima, pgSkor, pgMaks, nilaiPg, esaiSkor, esaiMaks, esaiBelumDinilai, nilaiUrut };
	});

	const urut = [...siswaAwal].sort((a, b) => b.nilaiUrut - a.nilaiUrut || a.sesi.studentName.localeCompare(b.sesi.studentName, "id"));
	const k = ukuranKelompok(urut.length);
	const kelompokSesi = new Map<number, Kelompok>();
	const siswa: HasilSiswa[] = urut.map((s, i) => {
		const kelompok: Kelompok = i < k ? "Atas" : i >= urut.length - k ? "Bawah" : "Tengah";
		kelompokSesi.set(s.sesi.sessionId, kelompok);
		// Nilai sama mendapat peringkat sama (1, 2, 2, 4).
		const peringkat = i > 0 && urut[i - 1]!.nilaiUrut === s.nilaiUrut ? -1 : i + 1;
		return { ...s, peringkat, kelompok };
	});
	for (let i = 0; i < siswa.length; i++) {
		if (siswa[i]!.peringkat === -1) siswa[i]!.peringkat = siswa[i - 1]!.peringkat;
	}
	const nilaiSesi = new Map(siswaAwal.map((s) => [s.sesi.sessionId, s]));

	// ---------- Statistik per butir ----------
	const jawabanPerSoal = new Map<number, AnalisisJawaban[]>();
	for (const a of data.answers) {
		if (!soalById.has(a.questionId) || !nilaiSesi.has(a.sessionId)) continue;
		if (!jawabanPerSoal.has(a.questionId)) jawabanPerSoal.set(a.questionId, []);
		jawabanPerSoal.get(a.questionId)!.push(a);
	}

	const butir: StatButir[] = data.questions.map((soal, i) => {
		const esai = soal.questionType === "essay";
		const list = jawabanPerSoal.get(soal.questionId) ?? [];
		const atas = list.filter((a) => kelompokSesi.get(a.sessionId) === "Atas");
		const bawah = list.filter((a) => kelompokSesi.get(a.sessionId) === "Bawah");
		const catatan: string[] = [];

		if (esai) {
			const dinilai = list.filter((a) => a.essayScore !== null);
			const skorRata = rata(dinilai.map((a) => a.essayScore!));
			const max = soal.maxScore > 0 ? soal.maxScore : null;
			const p = skorRata !== null && max ? skorRata / max : null;
			const rataAtas = rata(atas.filter((a) => a.essayScore !== null).map((a) => a.essayScore!));
			const rataBawah = rata(bawah.filter((a) => a.essayScore !== null).map((a) => a.essayScore!));
			const d = rataAtas !== null && rataBawah !== null && max ? (rataAtas - rataBawah) / max : null;
			const belumDinilai = list.filter((a) => a.essayScore === null && a.answered).length;
			const kosong = list.filter((a) => !a.answered && a.essayScore === null).length;
			if (belumDinilai) catatan.push(`${belumDinilai} jawaban belum dinilai`);
			if (d !== null && d < 0) catatan.push("Kelompok bawah mendapat skor lebih tinggi dari kelompok atas");
			return {
				nomor: i + 1,
				soal,
				esai,
				peserta: list.length,
				benar: 0,
				salah: 0,
				kosong,
				belumDinilai,
				rataRata: skorRata === null ? null : bulat(skorRata),
				p: p === null ? null : bulat(p),
				kategoriP: kategoriP(p),
				d: d === null ? null : bulat(d),
				kategoriD: kategoriD(d),
				rpbis: null,
				opsi: [],
				pengecohBerfungsi: 0,
				jumlahPengecoh: 0,
				keputusan: keputusanDariD(d),
				catatan
			};
		}

		const n = list.length;
		const benar = list.filter((a) => a.correct).length;
		const kosong = list.filter((a) => !a.answered).length;
		const p = n ? benar / n : null;
		const pAtas = atas.length ? atas.filter((a) => a.correct).length / atas.length : null;
		const pBawah = bawah.length ? bawah.filter((a) => a.correct).length / bawah.length : null;
		const d = pAtas !== null && pBawah !== null ? pAtas - pBawah : null;

		// Korelasi butir dengan nilai PG tanpa butir itu sendiri.
		const xs: number[] = [];
		const ys: number[] = [];
		for (const a of list) {
			const s = nilaiSesi.get(a.sessionId)!;
			const sisaMaks = s.pgMaks - soal.maxScore;
			if (sisaMaks <= 0) continue;
			xs.push(a.correct ? 1 : 0);
			ys.push(((s.pgSkor - (a.correct ? soal.maxScore : 0)) / sisaMaks) * 100);
		}
		const rpbis = pearson(xs, ys);

		const kunci = soal.answerKey ?? "";
		const keys = [...new Set([...soal.options.map((o) => o.key), ...list.map((a) => a.answer).filter((x): x is string => Boolean(x))])].sort();
		const opsi: StatOpsi[] = keys.map((key) => {
			const pemilih = list.filter((a) => a.answer === key).length;
			const nAtas = atas.filter((a) => a.answer === key).length;
			const nBawah = bawah.filter((a) => a.answer === key).length;
			const isKunci = key === kunci;
			const proporsi = n ? pemilih / n : 0;
			let status: string;
			if (isKunci) status = nAtas < nBawah ? "Kunci lebih banyak dipilih kelompok bawah" : "Kunci";
			else if (proporsi < ATURAN.pengecohMin) status = "Tidak berfungsi";
			else if (nAtas > nBawah) status = "Berfungsi, tapi menarik kelompok atas";
			else status = "Berfungsi";
			return {
				key,
				text: soal.options.find((o) => o.key === key)?.text ?? "",
				kunci: isKunci,
				pemilih,
				proporsi: bulat(proporsi, 4),
				atas: nAtas,
				bawah: nBawah,
				status
			};
		});
		const pengecoh = opsi.filter((o) => !o.kunci);
		const pengecohBerfungsi = pengecoh.filter((o) => o.status.startsWith("Berfungsi")).length;

		let keputusan = keputusanDariD(d);
		if (!kunci) {
			keputusan = "Cek kunci";
			catatan.push("Kunci jawaban kosong");
		}
		if (d !== null && d < 0) catatan.push("Daya beda negatif, kemungkinan kunci salah atau soal membingungkan");
		const menarikAtas = pengecoh.filter((o) => o.status === "Berfungsi, tapi menarik kelompok atas").map((o) => o.key);
		if (menarikAtas.length) catatan.push(`Pengecoh ${menarikAtas.join(", ")} lebih banyak dipilih kelompok atas`);
		const mati = pengecoh.filter((o) => o.status === "Tidak berfungsi").map((o) => o.key);
		if (mati.length) catatan.push(`Pengecoh ${mati.join(", ")} tidak berfungsi (dipilih < 5%)`);
		if (keputusan === "Diterima" && mati.length) keputusan = "Diterima, perbaiki pengecoh";

		return {
			nomor: i + 1,
			soal,
			esai,
			peserta: n,
			benar,
			salah: n - benar - kosong,
			kosong,
			belumDinilai: 0,
			rataRata: null,
			p: p === null ? null : bulat(p),
			kategoriP: kategoriP(p),
			d: d === null ? null : bulat(d),
			kategoriD: kategoriD(d),
			rpbis: rpbis === null ? null : bulat(rpbis),
			opsi,
			pengecohBerfungsi,
			jumlahPengecoh: pengecoh.length,
			keputusan,
			catatan
		};
	});

	// ---------- Ringkasan dan reliabilitas ----------
	const pgButir = butir.filter((b) => !b.esai);
	const nilai = siswa.map((s) => s.nilaiPg).filter((v): v is number => v !== null);
	const urutNilai = [...nilai].sort((a, b) => a - b);
	const tengah = Math.floor(urutNilai.length / 2);
	const median = urutNilai.length
		? (urutNilai.length % 2 ? urutNilai[tengah]! : (urutNilai[tengah - 1]! + urutNilai[tengah]!) / 2)
		: null;
	const vNilai = varians(nilai);

	// KR-20 hanya sah bila semua siswa mengerjakan butir PG yang sama.
	let kr20: number | null = null;
	let kr20Catatan = "";
	const semuaLengkap = pgButir.every((b) => b.peserta === siswa.length);
	if (pgButir.length < 2 || siswa.length < 2) {
		kr20Catatan = "Butuh minimal 2 soal PG dan 2 peserta";
	} else if (!semuaLengkap) {
		kr20Catatan = "Tidak dihitung: tidak semua siswa mendapat soal PG yang sama";
	} else {
		const skorBenar = siswa.map((s) => s.pgBenar);
		const vTotal = varians(skorBenar) ?? 0;
		const sumPq = pgButir.reduce((sum, b) => sum + (b.benar / b.peserta) * (1 - b.benar / b.peserta), 0);
		const m = pgButir.length;
		if (vTotal > 0) kr20 = bulat((m / (m - 1)) * (1 - sumPq / vTotal));
		else kr20Catatan = "Tidak dihitung: semua siswa mendapat jumlah benar yang sama";
	}

	const ringkasan: Ringkasan = {
		peserta: siswa.length,
		belumSelesai: data.pendingCount,
		jumlahPg: pgButir.length,
		jumlahEsai: butir.length - pgButir.length,
		rataRata: nilai.length ? bulat(rata(nilai)!) : null,
		simpanganBaku: vNilai === null ? null : bulat(Math.sqrt(vNilai)),
		median: median === null ? null : bulat(median),
		tertinggi: urutNilai.length ? bulat(urutNilai.at(-1)!) : null,
		terendah: urutNilai.length ? bulat(urutNilai[0]!) : null,
		kr20,
		kr20Catatan,
		ukuranKelompok: k
	};

	// ---------- Perbandingan antar-rombel ----------
	const perRombel = new Map<string, HasilSiswa[]>();
	for (const s of siswa) {
		const nama = namaRombel(s.sesi);
		if (!perRombel.has(nama)) perRombel.set(nama, []);
		perRombel.get(nama)!.push(s);
	}
	const rombel: StatRombel[] = [...perRombel.entries()]
		.sort(([a], [b]) => a.localeCompare(b, "id", { numeric: true }))
		.map(([nama, anggota]) => {
			const sesiIds = new Set(anggota.map((s) => s.sesi.sessionId));
			const p = new Map<number, number | null>();
			for (const b of butir) {
				const list = (jawabanPerSoal.get(b.soal.questionId) ?? []).filter((a) => sesiIds.has(a.sessionId));
				if (b.esai) {
					const skor = rata(list.filter((a) => a.essayScore !== null).map((a) => a.essayScore!));
					p.set(b.soal.questionId, skor !== null && b.soal.maxScore > 0 ? bulat(skor / b.soal.maxScore) : null);
				} else {
					p.set(b.soal.questionId, list.length ? bulat(list.filter((a) => a.correct).length / list.length) : null);
				}
			}
			const n = anggota.map((s) => s.nilaiPg).filter((v): v is number => v !== null);
			return { nama, peserta: anggota.length, rataRata: n.length ? bulat(rata(n)!) : null, p };
		});

	return { siswa, butir, ringkasan, rombel };
};

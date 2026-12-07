import type ExcelJS from "exceljs";
import type { AnalisisJawaban, HasilAnalisis, StatButir } from "./analisisSoal";
import { stripSoalMarkdown } from "../composables/useSoalMarkdown";
import { ATURAN, kategoriReliabilitas } from "./analisisSoal";
import { aturCetak, GARIS, isi, rapikanBaris, tulisIdentitas, tulisJudulKolom, tulisKop, WARNA } from "./hasilXlsx";

// File Excel Analisis Butir Soal: Ringkasan, Analisis PG, Analisis Esai, Pengecoh, Matriks
// Jawaban, dan Per Rombel (bila peserta berasal dari lebih dari satu rombel).
type Cell = string | number | null;

export interface IdentitasAnalisis {
	sekolah?: string
	kelas: string
	mapel: string
	jenis: string
	ujian: string
}

const WARNA_STATUS = {
	baik: [WARNA.benar, WARNA.teksBenar],
	sedang: [WARNA.menunggu, WARNA.teksMenunggu],
	buruk: [WARNA.salah, WARNA.teksSalah],
	netral: [WARNA.kosong, WARNA.teksKosong]
} as const;

const warnaKeputusan = (k: string) => {
	if (k.startsWith("Diterima, perbaiki")) return WARNA_STATUS.sedang;
	if (k.startsWith("Diterima")) return WARNA_STATUS.baik;
	if (k.startsWith("Revisi") || k.startsWith("Cek")) return WARNA_STATUS.sedang;
	if (k.startsWith("Dibuang")) return WARNA_STATUS.buruk;
	return WARNA_STATUS.netral;
};

const warnaP = (k: string) => (k === "Sedang" ? WARNA_STATUS.baik : k === "-" ? WARNA_STATUS.netral : WARNA_STATUS.sedang);

const warnaD = (k: string) => {
	if (k === "Baik" || k === "Baik Sekali") return WARNA_STATUS.baik;
	if (k === "Cukup") return WARNA_STATUS.sedang;
	if (k === "-") return WARNA_STATUS.netral;
	return WARNA_STATUS.buruk;
};

const warnai = (cell: ExcelJS.Cell, [latar, teks]: readonly [string, string], tebal = true) => {
	cell.fill = isi(latar);
	cell.font = { bold: tebal, color: { argb: teks } };
};

const teksSoal = (raw: string, maks?: number) => {
	const t = stripSoalMarkdown(raw).replace(/\s+/g, " ").trim();
	return maks && t.length > maks ? `${t.slice(0, maks - 1)}…` : t;
};

const nilaiAtauStrip = (v: number | null) => (v === null ? "-" : v);

const tengahkan = (row: ExcelJS.Row, kolom: number[]) => {
	for (const c of kolom) row.getCell(c).alignment = { horizontal: "center", vertical: "top", wrapText: true };
};

const format = (row: ExcelJS.Row, kolom: number[], numFmt: string) => {
	for (const c of kolom) {
		if (typeof row.getCell(c).value === "number") row.getCell(c).numFmt = numFmt;
	}
};

// Judul kolom yang panjang dibungkus dua baris; tinggi bawaan (20) memotong baris kedua.
const judulKolom = (sheet: ExcelJS.Worksheet, judul: string[]) => {
	const nomor = tulisJudulKolom(sheet, judul);
	sheet.getRow(nomor).height = 32;
	return nomor;
};

const lembarBaru = (workbook: ExcelJS.Workbook, nama: string, lebar: number[]) => {
	const sheet = workbook.addWorksheet(nama);
	sheet.columns = lebar.map((width) => ({ width }));
	return sheet;
};

const identitasKiri = (id: IdentitasAnalisis, h: HasilAnalisis): [string, string | number][] => {
	const rombel = h.rombel.map((r) => r.nama).join(", ");
	return [
		["Kelas", id.kelas],
		["Rombel", rombel || "-"],
		["Mata Pelajaran", id.mapel],
		["Jenis Ujian", id.jenis],
		["Ujian", id.ujian]
	];
};

const judulBagian = (sheet: ExcelJS.Worksheet, teks: string, kolomTerakhir: number) => {
	sheet.addRow([]);
	const row = sheet.addRow([teks]);
	sheet.mergeCells(row.number, 1, row.number, kolomTerakhir);
	row.font = { bold: true, size: 12 };
};

// ---------- Ringkasan ----------

const lembarRingkasan = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis) => {
	const sheet = lembarBaru(workbook, "Ringkasan", [34, 16, 60]);
	const r = h.ringkasan;
	tulisKop(sheet, "Analisis Butir Soal", id.sekolah, 3);
	tulisIdentitas(sheet, identitasKiri(id, h), [], 3);

	const tabel = (judul: string, kolom: string[], baris: Cell[][], warna?: (b: Cell[]) => readonly [string, string] | undefined) => {
		judulBagian(sheet, judul, 3);
		tulisJudulKolom(sheet, kolom);
		baris.forEach((isiBaris, i) => {
			const row = sheet.addRow(isiBaris);
			tengahkan(row, [2]);
			rapikanBaris(row, 3, i % 2 === 1);
			const w = warna?.(isiBaris);
			if (w) warnai(row.getCell(2), w);
		});
	};

	tabel("Peserta dan Soal", ["Keterangan", "Nilai", "Catatan"], [
		["Peserta yang dianalisis", r.peserta, "Siswa yang sudah mengumpulkan PG"],
		["Belum selesai (tidak dihitung)", r.belumSelesai, r.belumSelesai ? "Export ulang setelah semua siswa selesai" : ""],
		["Jumlah soal PG", r.jumlahPg, ""],
		["Jumlah soal esai", r.jumlahEsai, ""],
		["Ukuran kelompok atas / bawah", r.ukuranKelompok, `${Math.round(ATURAN.kelompok * 100)}% peserta dengan nilai PG tertinggi dan terendah`]
	]);

	tabel("Statistik Nilai PG (skala 0–100)", ["Keterangan", "Nilai", "Catatan"], [
		["Rata-rata", nilaiAtauStrip(r.rataRata), ""],
		["Simpangan baku", nilaiAtauStrip(r.simpanganBaku), ""],
		["Median", nilaiAtauStrip(r.median), ""],
		["Tertinggi", nilaiAtauStrip(r.tertinggi), ""],
		["Terendah", nilaiAtauStrip(r.terendah), ""],
		["Reliabilitas (KR-20)", nilaiAtauStrip(r.kr20), r.kr20 === null ? r.kr20Catatan : kategoriReliabilitas(r.kr20)]
	]);

	const rekap = (judul: string, kategori: string[], ambil: (b: StatButir) => string, butir: StatButir[], warna: (k: string) => readonly [string, string]) => {
		const baris = kategori
			.map((k) => {
				const nomor = butir.filter((b) => ambil(b) === k).map((b) => b.nomor);
				return [k, nomor.length, nomor.join(", ") || "-"] as Cell[];
			})
			.filter((b) => b[1] !== 0 || !["-", "Cek kunci", "Data belum cukup"].includes(String(b[0])));
		tabel(judul, ["Kategori", "Jumlah Soal", "Nomor Soal"], baris, (b) => warna(String(b[0])));
	};

	const pg = h.butir.filter((b) => !b.esai);
	const esai = h.butir.filter((b) => b.esai);
	const semua = [...pg, ...esai];
	rekap("Tingkat Kesukaran (semua soal)", ["Mudah", "Sedang", "Sukar", "-"], (b) => b.kategoriP, semua, warnaP);
	rekap("Daya Beda (semua soal)", ["Baik Sekali", "Baik", "Cukup", "Jelek", "Negatif", "-"], (b) => b.kategoriD, semua, warnaD);
	rekap(
		"Keputusan (semua soal)",
		["Diterima", "Diterima, perbaiki pengecoh", "Revisi", "Dibuang / cek kunci", "Cek kunci", "Data belum cukup"],
		(b) => b.keputusan,
		semua,
		warnaKeputusan
	);

	judulBagian(sheet, "Cara Membaca", 3);
	const keterangan: [string, string][] = [
		["Tingkat kesukaran (P)", "Proporsi siswa yang menjawab benar. P < 0,30 Sukar; 0,30–0,70 Sedang; > 0,70 Mudah. Esai: rata-rata skor ÷ skor maksimal."],
		["Daya beda (D)", `P kelompok atas − P kelompok bawah (${Math.round(ATURAN.kelompok * 100)}%). D < 0 Negatif; 0–0,19 Jelek; 0,20–0,39 Cukup; 0,40–0,69 Baik; ≥ 0,70 Baik Sekali.`],
		["r pbis", "Korelasi butir dengan nilai PG tanpa butir itu. Makin tinggi makin baik; ≤ 0 perlu dicek."],
		["Pengecoh", `Pilihan salah dianggap berfungsi bila dipilih minimal ${Math.round(ATURAN.pengecohMin * 100)}% peserta dan lebih banyak dipilih kelompok bawah.`],
		["Keputusan", "D ≥ 0,20 Diterima; 0–0,19 Revisi; negatif Dibuang / cek kunci. Daya beda negatif sering berarti kunci jawaban salah."],
		["Reliabilitas KR-20", "≥ 0,70 Tinggi (reliabel); 0,40–0,69 Sedang; < 0,40 Rendah. Hanya dihitung bila semua siswa mendapat soal PG yang sama."],
		["Data", "Hanya siswa yang sudah mengumpulkan PG. Esai yang belum dinilai guru tidak ikut dihitung."]
	];
	for (const [label, teks] of keterangan) {
		const row = sheet.addRow([label, teks]);
		sheet.mergeCells(row.number, 2, row.number, 3);
		row.getCell(1).font = { bold: true };
		rapikanBaris(row, 3, false);
		row.height = 36;
	}

	aturCetak(sheet, 1, false);
};

// ---------- Analisis PG ----------

const KOLOM_PG = ["No", "Soal", "Kunci", "Peserta", "Benar", "Salah", "Kosong", "P", "Kesukaran", "D", "Daya Beda", "r pbis", "Pengecoh Berfungsi", "Keputusan", "Catatan"];

const lembarPg = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis, butir: StatButir[]) => {
	const sheet = lembarBaru(workbook, "Analisis PG", [5, 50, 7, 8, 7, 7, 7, 7, 10, 7, 11, 7, 10, 16, 40]);
	tulisKop(sheet, "Analisis Butir Soal Pilihan Ganda", id.sekolah, KOLOM_PG.length);
	tulisIdentitas(sheet, identitasKiri(id, h), [], 4, 2);
	const barisJudul = judulKolom(sheet, KOLOM_PG);
	butir.forEach((b, i) => {
		const row = sheet.addRow([
			b.nomor,
			teksSoal(b.soal.questionText),
			b.soal.answerKey ?? "-",
			b.peserta,
			b.benar,
			b.salah,
			b.kosong,
			nilaiAtauStrip(b.p),
			b.kategoriP,
			nilaiAtauStrip(b.d),
			b.kategoriD,
			nilaiAtauStrip(b.rpbis),
			`${b.pengecohBerfungsi} dari ${b.jumlahPengecoh}`,
			b.keputusan,
			b.catatan.join("; ")
		]);
		tengahkan(row, [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]);
		format(row, [8, 10, 12], "0.00");
		rapikanBaris(row, KOLOM_PG.length, i % 2 === 1);
		warnai(row.getCell(9), warnaP(b.kategoriP));
		warnai(row.getCell(11), warnaD(b.kategoriD));
		warnai(row.getCell(14), warnaKeputusan(b.keputusan));
	});
	sheet.views = [{ state: "frozen", ySplit: barisJudul, xSplit: 2 }];
	sheet.autoFilter = { from: { row: barisJudul, column: 1 }, to: { row: barisJudul, column: KOLOM_PG.length } };
	aturCetak(sheet, barisJudul, true);
};

// ---------- Analisis Esai ----------

const KOLOM_ESAI = ["No", "Soal", "Skor Maks", "Peserta", "Dinilai", "Belum Dinilai", "Kosong", "Rata-rata Skor", "P", "Kesukaran", "D", "Daya Beda", "Keputusan", "Catatan"];

const lembarEsai = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis, butir: StatButir[]) => {
	const sheet = lembarBaru(workbook, "Analisis Esai", [5, 50, 8, 8, 8, 9, 8, 9, 7, 10, 7, 11, 16, 36]);
	tulisKop(sheet, "Analisis Butir Soal Esai", id.sekolah, KOLOM_ESAI.length);
	tulisIdentitas(sheet, identitasKiri(id, h), [], 4, 2);
	const barisJudul = judulKolom(sheet, KOLOM_ESAI);
	butir.forEach((b, i) => {
		const row = sheet.addRow([
			b.nomor,
			teksSoal(b.soal.questionText),
			b.soal.maxScore,
			b.peserta,
			b.peserta - b.belumDinilai - b.kosong,
			b.belumDinilai,
			b.kosong,
			nilaiAtauStrip(b.rataRata),
			nilaiAtauStrip(b.p),
			b.kategoriP,
			nilaiAtauStrip(b.d),
			b.kategoriD,
			b.keputusan,
			b.catatan.join("; ")
		]);
		tengahkan(row, [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
		format(row, [8, 9, 11], "0.00");
		rapikanBaris(row, KOLOM_ESAI.length, i % 2 === 1);
		warnai(row.getCell(10), warnaP(b.kategoriP));
		warnai(row.getCell(12), warnaD(b.kategoriD));
		warnai(row.getCell(13), warnaKeputusan(b.keputusan));
	});
	sheet.views = [{ state: "frozen", ySplit: barisJudul, xSplit: 2 }];
	aturCetak(sheet, barisJudul, true);
};

// ---------- Pengecoh ----------

const KOLOM_PENGECOH = ["Opsi", "Teks Pilihan", "Kunci", "Pemilih", "%", "Kel. Atas", "Kel. Bawah", "Status"];

const lembarPengecoh = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis, butir: StatButir[]) => {
	const sheet = lembarBaru(workbook, "Pengecoh", [7, 50, 8, 9, 8, 10, 10, 34]);
	tulisKop(sheet, "Analisis Pengecoh (Distraktor)", id.sekolah, KOLOM_PENGECOH.length);
	tulisIdentitas(sheet, identitasKiri(id, h), [], 4, 2);
	const barisJudul = tulisJudulKolom(sheet, KOLOM_PENGECOH);

	for (const b of butir) {
		const kepala = sheet.addRow([`Soal ${b.nomor}. ${teksSoal(b.soal.questionText, 160)}`]);
		sheet.mergeCells(kepala.number, 1, kepala.number, KOLOM_PENGECOH.length);
		kepala.font = { bold: true };
		kepala.getCell(1).fill = isi(WARNA.kosong);
		kepala.getCell(1).alignment = { wrapText: true, vertical: "top" };
		kepala.getCell(1).border = GARIS;

		const baris: Cell[][] = b.opsi.map((o) => [o.key, teksSoal(o.text), o.kunci ? "Ya" : "", o.pemilih, o.proporsi, o.atas, o.bawah, o.status]);
		const kosong = b.kosong;
		if (kosong) baris.push(["Kosong", "Tidak dijawab", "", kosong, b.peserta ? kosong / b.peserta : 0, "", "", ""]);
		baris.forEach((isiBaris, i) => {
			const row = sheet.addRow(isiBaris);
			tengahkan(row, [1, 3, 4, 5, 6, 7]);
			format(row, [5], "0%");
			rapikanBaris(row, KOLOM_PENGECOH.length, false);
			const o = b.opsi[i];
			if (!o) return;
			if (o.kunci) warnai(row.getCell(8), o.status === "Kunci" ? WARNA_STATUS.baik : WARNA_STATUS.buruk);
			else if (o.status === "Berfungsi") warnai(row.getCell(8), WARNA_STATUS.baik, false);
			else if (o.status === "Tidak berfungsi") warnai(row.getCell(8), WARNA_STATUS.sedang);
			else warnai(row.getCell(8), WARNA_STATUS.buruk);
			if (o.kunci) row.getCell(1).font = { bold: true, color: { argb: WARNA.teksBenar } };
		});
	}
	sheet.views = [{ state: "frozen", ySplit: barisJudul }];
	aturCetak(sheet, barisJudul, false);
};

// ---------- Matriks Jawaban ----------

const lembarMatriks = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis) => {
	const pg = h.butir.filter((b) => !b.esai);
	const esai = h.butir.filter((b) => b.esai);
	const awal = ["Peringkat", "Nama", "NISN", "Rombel"];
	const akhir = ["Benar PG", "Nilai PG", ...(esai.length ? ["Skor Esai"] : []), "Kelompok"];
	const jumlahKolom = awal.length + pg.length + esai.length + akhir.length;
	const sheet = lembarBaru(workbook, "Matriks Jawaban", [
		9,
		26,
		13,
		9,
		...pg.map(() => 4.5),
		...esai.map(() => 6),
		9,
		9,
		...(esai.length ? [9] : []),
		10
	]);
	tulisKop(sheet, "Matriks Jawaban Siswa", id.sekolah, Math.min(jumlahKolom, 12));
	tulisIdentitas(sheet, identitasKiri(id, h), [], 4, 2);

	// Baris kelompok kolom di atas judul: Pilihan Ganda / Esai.
	const grup = sheet.addRow([]);
	const kolomPg = awal.length + 1;
	const kolomEsai = kolomPg + pg.length;
	if (pg.length) {
		grup.getCell(kolomPg).value = "Pilihan Ganda (nomor soal)";
		if (pg.length > 1) sheet.mergeCells(grup.number, kolomPg, grup.number, kolomEsai - 1);
	}
	if (esai.length) {
		grup.getCell(kolomEsai).value = "Esai (skor)";
		if (esai.length > 1) sheet.mergeCells(grup.number, kolomEsai, grup.number, kolomEsai + esai.length - 1);
	}
	for (const c of [kolomPg, kolomEsai]) {
		const cell = grup.getCell(c);
		if (!cell.value) continue;
		cell.font = { bold: true };
		cell.alignment = { horizontal: "center" };
		cell.fill = isi(WARNA.kosong);
	}

	const barisJudul = tulisJudulKolom(sheet, [...awal, ...pg.map((b) => String(b.nomor)), ...esai.map((b) => String(b.nomor)), ...akhir]);

	const kunci = sheet.addRow(["", "KUNCI", "", "", ...pg.map((b) => b.soal.answerKey ?? "-"), ...esai.map((b) => `/${b.soal.maxScore}`)]);
	kunci.font = { bold: true };
	tengahkan(kunci, Array.from({ length: jumlahKolom - 1 }, (_, i) => i + 3));
	rapikanBaris(kunci, jumlahKolom, false);
	for (let c = 1; c <= jumlahKolom; c++) kunci.getCell(c).fill = isi(WARNA.kosong);

	return { sheet, pg, esai, awal, jumlahKolom, barisJudul };
};

const isiMatriks = (m: ReturnType<typeof lembarMatriks>, h: HasilAnalisis, answers: AnalisisJawaban[]) => {
	const { sheet, pg, esai, awal, jumlahKolom, barisJudul } = m;
	const peta = new Map(answers.map((a) => [`${a.sessionId}:${a.questionId}`, a]));

	h.siswa.forEach((s, i) => {
		const sel = (b: StatButir): Cell => {
			const a = peta.get(`${s.sesi.sessionId}:${b.soal.questionId}`);
			if (!a) return "";
			if (b.esai) return a.essayScore ?? (a.answered ? "?" : "-");
			return a.answer ?? "-";
		};
		const row = sheet.addRow([
			s.peringkat,
			s.sesi.studentName,
			s.sesi.studentNisn,
			s.sesi.rombel ?? "-",
			...pg.map(sel),
			...esai.map(sel),
			s.pgDiterima ? s.pgBenar : "-",
			s.nilaiPg === null ? "-" : Math.round(s.nilaiPg * 10) / 10,
			...(esai.length ? [s.esaiSkor] : []),
			s.kelompok
		]);
		rapikanBaris(row, jumlahKolom, i % 2 === 1);
		tengahkan(row, [1, 3, 4, ...Array.from({ length: jumlahKolom - awal.length }, (_, j) => j + awal.length + 1)]);
		pg.forEach((b, j) => {
			const a = peta.get(`${s.sesi.sessionId}:${b.soal.questionId}`);
			if (!a) return;
			const cell = row.getCell(awal.length + 1 + j);
			if (!a.answered) warnai(cell, WARNA_STATUS.netral, false);
			else warnai(cell, a.correct ? WARNA_STATUS.baik : WARNA_STATUS.buruk);
		});
		esai.forEach((b, j) => {
			const a = peta.get(`${s.sesi.sessionId}:${b.soal.questionId}`);
			if (a && a.essayScore === null && a.answered) warnai(row.getCell(awal.length + pg.length + 1 + j), WARNA_STATUS.sedang);
		});
		const kel = row.getCell(jumlahKolom);
		if (s.kelompok === "Atas") warnai(kel, WARNA_STATUS.baik);
		else if (s.kelompok === "Bawah") warnai(kel, WARNA_STATUS.buruk);
	});

	const ringkas = (label: string, nilai: (b: StatButir) => Cell, numFmt?: string) => {
		const row = sheet.addRow(["", label, "", "", ...pg.map(nilai), ...esai.map(nilai)]);
		row.font = { bold: true };
		rapikanBaris(row, jumlahKolom, false);
		tengahkan(row, Array.from({ length: pg.length + esai.length }, (_, j) => j + awal.length + 1));
		for (let c = 1; c <= jumlahKolom; c++) row.getCell(c).fill = isi(WARNA.kosong);
		if (numFmt) format(row, Array.from({ length: pg.length + esai.length }, (_, j) => j + awal.length + 1), numFmt);
	};
	ringkas("Jumlah benar (esai: rata-rata)", (b) => (b.esai ? nilaiAtauStrip(b.rataRata) : b.benar));
	ringkas("Tingkat kesukaran (P)", (b) => nilaiAtauStrip(b.p), "0.00");
	ringkas("Daya beda (D)", (b) => nilaiAtauStrip(b.d), "0.00");

	sheet.views = [{ state: "frozen", ySplit: barisJudul + 1, xSplit: 2 }];
	aturCetak(sheet, barisJudul, true);
};

// ---------- Per Rombel ----------

const lembarRombel = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis) => {
	const rombel = h.rombel;
	const kolom = ["No", "Soal", "Kunci", "P Semua", ...rombel.map((r) => `P ${r.nama}`), "Selisih"];
	const sheet = lembarBaru(workbook, "Per Rombel", [5, 46, 7, 9, ...rombel.map(() => 10), 9]);
	tulisKop(sheet, "Perbandingan Antar-Rombel", id.sekolah, kolom.length);
	tulisIdentitas(sheet, identitasKiri(id, h), [], 4, 2);

	judulKolom(sheet, ["", "Rombel", "Peserta", "Rata-rata Nilai PG"]);
	rombel.forEach((r, i) => {
		const row = sheet.addRow(["", r.nama, r.peserta, nilaiAtauStrip(r.rataRata)]);
		tengahkan(row, [3, 4]);
		rapikanBaris(row, 4, i % 2 === 1);
	});
	sheet.addRow([]);

	const barisJudul = judulKolom(sheet, kolom);
	h.butir.forEach((b, i) => {
		const nilai = rombel.map((r) => r.p.get(b.soal.questionId) ?? null);
		const ada = nilai.filter((v): v is number => v !== null);
		const selisih = ada.length > 1 ? Math.round((Math.max(...ada) - Math.min(...ada)) * 100) / 100 : null;
		const row = sheet.addRow([
			b.nomor,
			teksSoal(b.soal.questionText, 120),
			b.esai ? "Esai" : (b.soal.answerKey ?? "-"),
			nilaiAtauStrip(b.p),
			...nilai.map(nilaiAtauStrip),
			nilaiAtauStrip(selisih)
		]);
		tengahkan(row, Array.from({ length: kolom.length - 2 }, (_, j) => j + 3).concat(1));
		format(row, Array.from({ length: rombel.length + 2 }, (_, j) => j + 4), "0.00");
		rapikanBaris(row, kolom.length, i % 2 === 1);
		if (selisih !== null && selisih >= 0.3) warnai(row.getCell(kolom.length), WARNA_STATUS.sedang);
	});
	const catatan = sheet.addRow(["", "Selisih ≥ 0,30 ditandai kuning: hasil antar-rombel jauh berbeda. Cek apakah materinya sudah diajarkan merata di setiap rombel."]);
	sheet.mergeCells(catatan.number, 2, catatan.number, kolom.length);
	catatan.getCell(2).font = { italic: true, color: { argb: WARNA.label } };
	catatan.getCell(2).alignment = { wrapText: true };
	catatan.height = 30;

	sheet.views = [{ state: "frozen", ySplit: barisJudul, xSplit: 2 }];
	aturCetak(sheet, barisJudul, true);
};

export const tulisAnalisisWorkbook = (workbook: ExcelJS.Workbook, id: IdentitasAnalisis, h: HasilAnalisis, answers: AnalisisJawaban[]) => {
	const pg = h.butir.filter((b) => !b.esai);
	const esai = h.butir.filter((b) => b.esai);
	lembarRingkasan(workbook, id, h);
	if (pg.length) lembarPg(workbook, id, h, pg);
	if (esai.length) lembarEsai(workbook, id, h, esai);
	if (pg.length) lembarPengecoh(workbook, id, h, pg);
	isiMatriks(lembarMatriks(workbook, id, h), h, answers);
	if (h.rombel.length > 1) lembarRombel(workbook, id, h);
	return workbook;
};

import type ExcelJS from "exceljs";
import { stripSoalMarkdown } from "../composables/useSoalMarkdown";

// Lembar hasil ujian yang rapi: kop, identitas, tabel bergaris dengan judul kolom yang ikut
// tercetak di setiap halaman, dan warna Benar/Salah. Modul ExcelJS dikirim pemanggil supaya
// pustakanya baru dimuat saat guru benar-benar mengekspor.
type Excel = typeof ExcelJS;
type Cell = string | number;

export interface HasilAnswerItem {
	questionText: string
	questionType: string
	studentAnswer: string | null
	correctAnswer: string | null
	isCorrect: boolean
	essayScore: number | null
	maxScore: number
}

export interface HasilSessionDetail {
	studentName: string
	studentNisn?: string
	examTitle: string
	class: string | null
	subject: string
	jenis?: string | null
	score: number | null
	essayScore?: number | null
	finalScore?: number | null
	essayPending?: number
	submittedAt: number | null
	items: HasilAnswerItem[]
}

export interface RekapInfo {
	judul: string
	sekolah?: string
	keterangan: [string, Cell][]
}

export const WARNA = {
	judulKolom: "FF1F2937",
	teksJudulKolom: "FFFFFFFF",
	garis: "FFCBD5E1",
	label: "FF475569",
	benar: "FFDCFCE7",
	teksBenar: "FF166534",
	salah: "FFFEE2E2",
	teksSalah: "FF991B1B",
	kosong: "FFF1F5F9",
	teksKosong: "FF475569",
	menunggu: "FFFEF3C7",
	teksMenunggu: "FF92400E",
	selangSeling: "FFF8FAFC"
} as const;

export const GARIS: Partial<ExcelJS.Borders> = {
	top: { style: "thin", color: { argb: WARNA.garis } },
	left: { style: "thin", color: { argb: WARNA.garis } },
	bottom: { style: "thin", color: { argb: WARNA.garis } },
	right: { style: "thin", color: { argb: WARNA.garis } }
};

export const isi = (argb: string): ExcelJS.Fill => ({ type: "pattern", pattern: "solid", fgColor: { argb } });

const angka = (value: number | null | undefined) => (value === null || value === undefined ? "-" : Math.round(value));

export const waktuSelesai = (detik: number | null) => {
	if (!detik) return "Belum selesai";
	return new Date(detik * 1000).toLocaleString("id-ID", { dateStyle: "long", timeStyle: "short" });
};

// Nama lembar Excel maksimal 31 karakter, tanpa \ / ? * [ ] :, dan harus unik.
export const namaLembar = (raw: string, dipakai: Set<string>) => {
	const dasar = raw.replace(/[\\/?*[\]:]+/g, "-").replace(/\s+/g, " ").trim().slice(0, 31) || "Hasil";
	let nama = dasar;
	for (let i = 2; dipakai.has(nama.toLowerCase()); i++) {
		const akhiran = ` (${i})`;
		nama = `${dasar.slice(0, 31 - akhiran.length)}${akhiran}`;
	}
	dipakai.add(nama.toLowerCase());
	return nama;
};

export type HasilJawaban = "Benar" | "Salah" | "Tidak dijawab" | "Belum dinilai" | string;

export const hasilJawaban = (item: HasilAnswerItem): HasilJawaban => {
	const dijawab = Boolean(item.studentAnswer?.trim());
	if (item.questionType === "essay") {
		if (item.essayScore !== null) return `${item.essayScore} / ${item.maxScore}`;
		return dijawab ? "Belum dinilai" : "Tidak dijawab";
	}
	if (!dijawab) return "Tidak dijawab";
	return item.isCorrect ? "Benar" : "Salah";
};

const warnaHasil = (item: HasilAnswerItem): [string, string] => {
	const hasil = hasilJawaban(item);
	if (hasil === "Benar") return [WARNA.benar, WARNA.teksBenar];
	if (hasil === "Salah") return [WARNA.salah, WARNA.teksSalah];
	if (hasil === "Tidak dijawab") return [WARNA.kosong, WARNA.teksKosong];
	if (hasil === "Belum dinilai") return [WARNA.menunggu, WARNA.teksMenunggu];
	return [WARNA.benar, WARNA.teksBenar];
};

export const aturCetak = (sheet: ExcelJS.Worksheet, barisJudulKolom: number, landscape: boolean) => {
	sheet.pageSetup = {
		...sheet.pageSetup,
		paperSize: 9,
		orientation: landscape ? "landscape" : "portrait",
		fitToPage: true,
		fitToWidth: 1,
		fitToHeight: 0,
		horizontalCentered: true,
		margins: { left: 0.4, right: 0.4, top: 0.5, bottom: 0.5, header: 0.3, footer: 0.3 },
		printTitlesRow: `${barisJudulKolom}:${barisJudulKolom}`
	};
	sheet.headerFooter.oddFooter = "&L&8NILUJI&R&8Halaman &P dari &N";
};

export const tulisKop = (sheet: ExcelJS.Worksheet, judul: string, sekolah: string | undefined, kolomTerakhir: number) => {
	const baris = sheet.addRow([judul.toUpperCase()]);
	sheet.mergeCells(baris.number, 1, baris.number, kolomTerakhir);
	baris.font = { bold: true, size: 14 };
	baris.alignment = { horizontal: "center", vertical: "middle" };
	baris.height = 24;
	if (sekolah?.trim()) {
		const s = sheet.addRow([sekolah.trim()]);
		sheet.mergeCells(s.number, 1, s.number, kolomTerakhir);
		s.font = { size: 11, color: { argb: WARNA.label } };
		s.alignment = { horizontal: "center" };
	}
	sheet.addRow([]);
};

// Pasangan label: nilai ditulis dua per baris (kiri dan kanan) supaya kop tidak terlalu panjang.
// kolomKiri: kolom label kiri. Rekap memakai kolom 2 karena kolom 1 (No) terlalu sempit untuk label.
export const tulisIdentitas = (sheet: ExcelJS.Worksheet, kiri: [string, Cell][], kanan: [string, Cell][], kolomKanan: number, kolomKiri = 1) => {
	const jumlah = Math.max(kiri.length, kanan.length);
	for (let i = 0; i < jumlah; i++) {
		const row = sheet.addRow([]);
		const pasang = (pair: [string, Cell] | undefined, kolom: number) => {
			if (!pair) return;
			const label = row.getCell(kolom);
			label.value = pair[0];
			label.font = { color: { argb: WARNA.label } };
			const nilai = row.getCell(kolom + 1);
			nilai.value = pair[1];
			nilai.font = { bold: true };
			nilai.alignment = { horizontal: "left" };
		};
		pasang(kiri[i], kolomKiri);
		pasang(kanan[i], kolomKanan);
	}
	sheet.addRow([]);
};

export const tulisJudulKolom = (sheet: ExcelJS.Worksheet, judul: string[]) => {
	const row = sheet.addRow(judul);
	row.height = 20;
	row.eachCell((cell) => {
		cell.font = { bold: true, color: { argb: WARNA.teksJudulKolom } };
		cell.fill = isi(WARNA.judulKolom);
		cell.alignment = { horizontal: "center", vertical: "middle", wrapText: true };
		cell.border = GARIS;
	});
	return row.number;
};

export const rapikanBaris = (row: ExcelJS.Row, jumlahKolom: number, selangSeling: boolean) => {
	for (let c = 1; c <= jumlahKolom; c++) {
		const cell = row.getCell(c);
		cell.border = GARIS;
		cell.alignment = { vertical: "top", wrapText: true, ...cell.alignment };
		if (selangSeling && !cell.fill) cell.fill = isi(WARNA.selangSeling);
	}
};

// "Skor" ditulis per soal dan dijumlahkan dengan rumus Excel, supaya guru bisa menghitung ulang sendiri.
const KOLOM_DETAIL = ["No", "Soal", "Tipe", "Jawaban Siswa", "Kunci", "Hasil", "Skor"];

export const tambahLembarSiswa = (
	workbook: ExcelJS.Workbook,
	detail: HasilSessionDetail,
	opsi: { sekolah?: string, namaLembar: string }
) => {
	const sheet = workbook.addWorksheet(opsi.namaLembar);
	sheet.columns = [{ width: 6 }, { width: 58 }, { width: 8 }, { width: 28 }, { width: 10 }, { width: 15 }, { width: 9 }];

	tulisKop(sheet, "Hasil Ujian Siswa", opsi.sekolah, KOLOM_DETAIL.length);

	const pg = detail.items.filter((i) => i.questionType !== "essay");
	const esai = detail.items.filter((i) => i.questionType === "essay");
	const hitung = (h: HasilJawaban) => pg.filter((i) => hasilJawaban(i) === h).length;
	const nilaiAkhir = detail.finalScore !== null && detail.finalScore !== undefined
		? Math.round(detail.finalScore)
		: (detail.submittedAt && detail.essayPending ? "Menunggu nilai esai" : "-");

	tulisIdentitas(
		sheet,
		[
			["Nama", detail.studentName],
			["NISN", detail.studentNisn || "-"],
			["Kelas", detail.class || "-"],
			["Mata Pelajaran", detail.subject],
			["Jenis Ujian", detail.jenis || "-"],
			["Ujian", detail.examTitle],
			["Selesai", waktuSelesai(detail.submittedAt)]
		],
		[
			...(pg.length ? [["Nilai PG", angka(detail.score)] as [string, Cell]] : []),
			...(esai.length ? [["Nilai Esai", angka(detail.essayScore)] as [string, Cell]] : []),
			["Nilai Akhir", nilaiAkhir],
			...(pg.length
				? [
					["PG Benar", `${hitung("Benar")} dari ${pg.length}`] as [string, Cell],
					["PG Salah", hitung("Salah")] as [string, Cell],
					["PG Tidak dijawab", hitung("Tidak dijawab")] as [string, Cell]
				]
				: [])
		],
		4
	);

	const barisJudul = tulisJudulKolom(sheet, KOLOM_DETAIL);
	// Skor tiap soal: PG mendapat skor soalnya bila benar, 0 bila salah atau kosong; esai memakai
	// nilai dari guru (kosong bila belum dinilai).
	const skorSoal = (item: HasilAnswerItem): Cell => {
		if (item.questionType === "essay") return item.essayScore ?? "-";
		return item.isCorrect ? item.maxScore : 0;
	};
	const barisSoal: Record<"pg" | "esai", number[]> = { pg: [], esai: [] };
	detail.items.forEach((item, i) => {
		const esaiItem = item.questionType === "essay";
		const row = sheet.addRow([
			i + 1,
			stripSoalMarkdown(item.questionText).trim(),
			esaiItem ? "Esai" : "PG",
			item.studentAnswer?.trim() || "-",
			esaiItem ? `maks ${item.maxScore}` : (item.correctAnswer ?? "-"),
			hasilJawaban(item),
			skorSoal(item)
		]);
		barisSoal[esaiItem ? "esai" : "pg"].push(row.number);
		const [latar, teks] = warnaHasil(item);
		const hasil = row.getCell(6);
		hasil.fill = isi(latar);
		hasil.font = { bold: true, color: { argb: teks } };
		for (const c of [1, 3, 5, 6, 7]) row.getCell(c).alignment = { horizontal: "center", vertical: "top", wrapText: true };
		rapikanBaris(row, KOLOM_DETAIL.length, i % 2 === 1);
	});

	// Baris jumlah di bawah tabel: banyaknya Benar/Salah/Kosong dan total skor (rumus SUM).
	const tulisJumlah = (label: string, keterangan: string, baris: number[], total: number) => {
		if (!baris.length) return;
		const row = sheet.addRow(["", label, "", "", "", keterangan, ""]);
		// Baris yang berurutan ditulis sebagai rentang (G13:G42) supaya rumusnya mudah dibaca guru.
		const rentang: string[] = [];
		for (let i = 0; i < baris.length;) {
			let j = i;
			while (j + 1 < baris.length && baris[j + 1] === baris[j]! + 1) j++;
			rentang.push(i === j ? `G${baris[i]}` : `G${baris[i]}:G${baris[j]}`);
			i = j + 1;
		}
		const sel = rentang.join(",");
		row.getCell(7).value = { formula: `SUM(${sel})`, result: total };
		row.font = { bold: true };
		row.getCell(6).alignment = { horizontal: "center", vertical: "top", wrapText: true };
		row.getCell(7).alignment = { horizontal: "center", vertical: "top" };
		rapikanBaris(row, KOLOM_DETAIL.length, false);
		for (let c = 1; c <= KOLOM_DETAIL.length; c++) row.getCell(c).fill = isi(WARNA.kosong);
	};
	const totalSkor = (items: HasilAnswerItem[]) => items.reduce((sum, item) => {
		const v = skorSoal(item);
		return sum + (typeof v === "number" ? v : 0);
	}, 0);
	tulisJumlah(
		"JUMLAH PG",
		`Benar ${hitung("Benar")} · Salah ${hitung("Salah")} · Kosong ${hitung("Tidak dijawab")}`,
		barisSoal.pg,
		totalSkor(pg)
	);
	tulisJumlah(
		"JUMLAH ESAI",
		`${esai.filter((i) => i.essayScore !== null).length} dari ${esai.length} sudah dinilai`,
		barisSoal.esai,
		totalSkor(esai)
	);

	sheet.views = [{ state: "frozen", ySplit: barisJudul }];
	aturCetak(sheet, barisJudul, false);
	return sheet;
};

// Rekap satu kelas: satu baris per siswa.
export const tambahLembarRekap = (
	workbook: ExcelJS.Workbook,
	info: RekapInfo,
	judulKolom: string[],
	baris: Cell[][],
	opsi: { namaLembar: string, lebar: number[], kolomTengah: number[] }
) => {
	const sheet = workbook.addWorksheet(opsi.namaLembar);
	sheet.columns = opsi.lebar.map((width) => ({ width }));

	tulisKop(sheet, info.judul, info.sekolah, judulKolom.length);
	tulisIdentitas(sheet, info.keterangan, [], 4, 2);

	const barisJudul = tulisJudulKolom(sheet, judulKolom);
	baris.forEach((isiBaris, i) => {
		const row = sheet.addRow(isiBaris);
		for (const c of opsi.kolomTengah) row.getCell(c).alignment = { horizontal: "center", vertical: "top", wrapText: true };
		rapikanBaris(row, judulKolom.length, i % 2 === 1);
	});

	sheet.views = [{ state: "frozen", ySplit: barisJudul }];
	sheet.autoFilter = { from: { row: barisJudul, column: 1 }, to: { row: barisJudul, column: judulKolom.length } };
	aturCetak(sheet, barisJudul, true);
	return sheet;
};

export const workbookBaru = (Excel: Excel) => {
	const workbook = new Excel.Workbook();
	workbook.creator = "NILUJI";
	workbook.created = new Date();
	return workbook;
};

export const workbookBytes = async (workbook: ExcelJS.Workbook) => new Uint8Array(await workbook.xlsx.writeBuffer());

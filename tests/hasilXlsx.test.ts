import { describe, expect, it } from "bun:test";
import ExcelJS from "exceljs";
import {
	hasilJawaban,
	type HasilSessionDetail,
	namaLembar,
	tambahLembarRekap,
	tambahLembarSiswa,
	workbookBaru,
	workbookBytes
} from "../app/utils/hasilXlsx";

const detail: HasilSessionDetail = {
	studentName: "Ani Lestari",
	studentNisn: "0123456789",
	examTitle: "SAS IPAS",
	class: "5",
	subject: "IPAS",
	jenis: "SAS",
	score: 50,
	essayScore: 80,
	finalScore: 62,
	essayPending: 0,
	submittedAt: 1_780_000_000,
	items: [
		{ questionText: "**Ibu kota** Jawa Barat?", questionType: "pg", studentAnswer: "A", correctAnswer: "A", isCorrect: true, essayScore: null, maxScore: 1 },
		{ questionText: "Planet terbesar?", questionType: "pg", studentAnswer: "B", correctAnswer: "C", isCorrect: false, essayScore: null, maxScore: 1 },
		{ questionText: "Warna daun?", questionType: "pg", studentAnswer: null, correctAnswer: "D", isCorrect: false, essayScore: null, maxScore: 1 },
		{ questionText: "Jelaskan fotosintesis.", questionType: "essay", studentAnswer: "Proses membuat makanan", correctAnswer: null, isCorrect: false, essayScore: 8, maxScore: 10 }
	]
};

const bacaUlang = async (workbook: ExcelJS.Workbook) => {
	const back = new ExcelJS.Workbook();
	await back.xlsx.load((await workbookBytes(workbook)).buffer as ArrayBuffer);
	return back;
};

const cariBaris = (sheet: ExcelJS.Worksheet, teks: string) => {
	let found = 0;
	sheet.eachRow((row, n) => {
		if (!found && row.getCell(1).value === teks) found = n;
	});
	return found;
};

describe("lembar hasil per siswa", () => {
	it("berisi kop, identitas, tabel bergaris, dan warna hasil", async () => {
		const wb = workbookBaru(ExcelJS);
		tambahLembarSiswa(wb, detail, { sekolah: "SDN 1 Contoh", namaLembar: "IPAS SAS" });
		const sheet = (await bacaUlang(wb)).getWorksheet("IPAS SAS")!;

		expect(sheet.getCell("A1").value).toBe("HASIL UJIAN SISWA");
		expect(sheet.getCell("A1").isMerged).toBe(true);
		expect(sheet.getCell("A2").value).toBe("SDN 1 Contoh");

		const values = sheet.getSheetValues().flat().filter((v) => typeof v === "string" || typeof v === "number");
		expect(values).toContain("Ani Lestari");
		expect(values).toContain("0123456789");
		expect(values).toContain("1 dari 3");

		const header = cariBaris(sheet, "No");
		expect(header).toBeGreaterThan(0);
		expect(sheet.getRow(header).getCell(6).value).toBe("Hasil");
		expect(sheet.views[0]).toMatchObject({ state: "frozen", ySplit: header });

		const pertama = sheet.getRow(header + 1);
		expect(pertama.getCell(2).value).toBe("Ibu kota Jawa Barat?");
		expect(pertama.getCell(6).value).toBe("Benar");
		expect((pertama.getCell(6).fill as ExcelJS.FillPattern).fgColor?.argb).toBe("FFDCFCE7");
		expect(pertama.getCell(2).border.top?.style).toBe("thin");

		expect(sheet.getRow(header + 2).getCell(6).value).toBe("Salah");
		expect(sheet.getRow(header + 3).getCell(6).value).toBe("Tidak dijawab");
		expect(sheet.getRow(header + 4).getCell(6).value).toBe("8 / 10");
		expect(sheet.pageSetup.printTitlesRow).toBe(`${header}:${header}`);
	});

	it("tanpa nama sekolah tetap rapi", async () => {
		const wb = workbookBaru(ExcelJS);
		tambahLembarSiswa(wb, detail, { sekolah: "", namaLembar: "Hasil" });
		const sheet = (await bacaUlang(wb)).getWorksheet("Hasil")!;
		expect(sheet.getCell("A2").value).toBeNull();
	});
});

describe("lembar rekap", () => {
	it("memakai filter dan judul kolom yang dibekukan", async () => {
		const wb = workbookBaru(ExcelJS);
		tambahLembarRekap(
			wb,
			{ judul: "Rekap Hasil Ujian", keterangan: [["Kelas", "5"], ["Jumlah Siswa", 2]] },
			["No", "Nama", "Nilai"],
			[[1, "Ani", 90], [2, "Budi", 75]],
			{ namaLembar: "Rekap", lebar: [5, 20, 10], kolomTengah: [1, 3] }
		);
		const sheet = (await bacaUlang(wb)).getWorksheet("Rekap")!;
		const header = cariBaris(sheet, "No");
		expect(sheet.getRow(header + 2).getCell(2).value).toBe("Budi");
		expect(sheet.getRow(header + 2).getCell(3).value).toBe(75);
		expect(sheet.autoFilter).toBeTruthy();
		expect(sheet.pageSetup.orientation).toBe("landscape");
	});
});

describe("pembantu", () => {
	it("nama lembar dipendekkan, dibersihkan, dan dibuat unik", () => {
		const dipakai = new Set<string>();
		expect(namaLembar("IPAS/SAS: [kelas 5]", dipakai)).toBe("IPAS-SAS- -kelas 5-");
		const panjang = "Pendidikan Pancasila dan Kewarganegaraan SAS";
		const a = namaLembar(panjang, dipakai);
		const b = namaLembar(panjang, dipakai);
		expect(a.length).toBeLessThanOrEqual(31);
		expect(b.length).toBeLessThanOrEqual(31);
		expect(b).not.toBe(a);
		expect(namaLembar("", dipakai)).toBe("Hasil");
	});

	it("esai yang dijawab tapi belum dinilai ditandai", () => {
		expect(hasilJawaban({ ...detail.items[3]!, essayScore: null })).toBe("Belum dinilai");
		expect(hasilJawaban({ ...detail.items[3]!, essayScore: null, studentAnswer: " " })).toBe("Tidak dijawab");
	});
});

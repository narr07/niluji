import { describe, expect, it } from "bun:test";
import ExcelJS from "exceljs";
import { type AnalisisData, type AnalisisJawaban, analisisSoal, kategoriD, kategoriP, ukuranKelompok } from "../app/utils/analisisSoal";
import { tulisAnalisisWorkbook } from "../app/utils/analisisSoalXlsx";
import { workbookBaru, workbookBytes } from "../app/utils/hasilXlsx";

// 10 siswa, dua rombel (IVA: 1–5, IVB: 6–10), 3 soal PG + 1 esai. Nilai yang diharapkan dihitung
// manual; lihat komentar di setiap tes.
const opsi = ["A", "B", "C", "D"].map((key) => ({ key, text: `Pilihan ${key}` }));
const pilihan: Record<number, (string | null)[]> = {
	// soal:  101  102   103
	1: ["A", "B", "C"],
	2: ["A", "B", "C"],
	3: ["A", "B", "D"],
	4: ["A", "B", "D"],
	5: ["A", "B", "D"],
	6: ["A", "A", "D"],
	7: ["A", "A", "D"],
	8: ["A", "C", "D"],
	9: ["B", "A", "C"],
	10: ["C", null, "C"]
};
const kunci = ["A", "B", "C"];
const skorEsai: Record<number, number | null> = { 1: 10, 2: 8, 3: 5, 4: 5, 5: 5, 6: 5, 7: 5, 8: 5, 9: 5, 10: null };

const data: AnalisisData = {
	pendingCount: 2,
	sessions: Array.from({ length: 10 }, (_, i) => ({
		sessionId: i + 1,
		studentName: `Siswa ${String(i + 1).padStart(2, "0")}`,
		studentNisn: `00${i + 1}`,
		rombel: i < 5 ? "IVA" : "IVB",
		class: "4",
		subject: "Matematika",
		jenis: "STS",
		examTitle: "STS Matematika",
		submitted: true
	})),
	questions: [
		...[101, 102, 103].map((id, i) => ({ questionId: id, questionText: `**Soal** ${i + 1}`, questionType: "multiple_choice", answerKey: kunci[i]!, maxScore: 1, options: opsi })),
		{ questionId: 104, questionText: "Jelaskan.", questionType: "essay", answerKey: null, maxScore: 10, options: [] }
	],
	answers: Object.entries(pilihan).flatMap(([sid, jawab]) => {
		const sessionId = Number(sid);
		const pg: AnalisisJawaban[] = jawab.map((answer, i) => ({
			sessionId,
			questionId: 101 + i,
			answer,
			answered: answer !== null,
			correct: answer === kunci[i],
			essayScore: null
		}));
		return [...pg, { sessionId, questionId: 104, answer: null, answered: true, correct: false, essayScore: skorEsai[sessionId]! }];
	})
};

describe("analisis butir soal", () => {
	const h = analisisSoal(data);
	const butir = (id: number) => h.butir.find((b) => b.soal.questionId === id)!;

	it("membagi kelompok 27% dan memberi peringkat sama untuk nilai sama", () => {
		expect(ukuranKelompok(10)).toBe(3);
		expect(ukuranKelompok(1)).toBe(0);
		expect(ukuranKelompok(3)).toBe(1);
		expect(h.siswa.map((s) => s.peringkat)).toEqual([1, 1, 3, 3, 3, 6, 6, 6, 6, 6]);
		expect(h.siswa.filter((s) => s.kelompok === "Atas").map((s) => s.sesi.sessionId)).toEqual([1, 2, 3]);
		expect(h.siswa.filter((s) => s.kelompok === "Bawah").map((s) => s.sesi.sessionId)).toEqual([8, 9, 10]);
	});

	it("menghitung tingkat kesukaran dan daya beda PG", () => {
		// Soal 1: 8/10 benar; atas 3/3, bawah 1/3 → D 0,67.
		expect([butir(101).p, butir(101).kategoriP, butir(101).d, butir(101).kategoriD]).toEqual([0.8, "Mudah", 0.67, "Baik"]);
		// Soal 2: 5/10 benar, 1 kosong; atas 3/3, bawah 0/3.
		expect([butir(102).benar, butir(102).salah, butir(102).kosong, butir(102).p, butir(102).d]).toEqual([5, 4, 1, 0.5, 1]);
		expect(butir(102).kategoriD).toBe("Baik Sekali");
		// Soal 3: atas dan bawah sama-sama 2/3 → D 0 → Revisi.
		expect([butir(103).p, butir(103).d, butir(103).keputusan]).toEqual([0.4, 0, "Revisi"]);
	});

	it("menilai pengecoh", () => {
		const status = (id: number) => Object.fromEntries(butir(id).opsi.map((o) => [o.key, o.status]));
		expect(status(101)).toEqual({ A: "Kunci", B: "Berfungsi", C: "Berfungsi", D: "Tidak berfungsi" });
		expect(butir(101).keputusan).toBe("Diterima, perbaiki pengecoh");
		expect([butir(101).pengecohBerfungsi, butir(101).jumlahPengecoh]).toEqual([2, 3]);
		expect(butir(103).opsi.find((o) => o.key === "D")).toMatchObject({ pemilih: 6, atas: 1, bawah: 1, status: "Berfungsi" });
	});

	it("menganalisis esai tanpa menghitung yang belum dinilai", () => {
		const e = butir(104);
		expect(e.esai).toBe(true);
		expect(e.belumDinilai).toBe(1);
		// Rata-rata 53/9 = 5,89 → P 0,59; atas (10+8+5)/3, bawah (5+5)/2 → D 0,27.
		expect([e.rataRata, e.p, e.kategoriP, e.d, e.kategoriD, e.keputusan]).toEqual([5.89, 0.59, "Sedang", 0.27, "Cukup", "Diterima"]);
	});

	it("merangkum nilai, KR-20, dan rombel", () => {
		expect(h.ringkasan).toMatchObject({ peserta: 10, belumSelesai: 2, jumlahPg: 3, jumlahEsai: 1, rataRata: 56.67, tertinggi: 100, ukuranKelompok: 3 });
		// Σpq = 0,65; varians skor benar = 0,61 → 3/2 × (1 − 0,65/0,61) = −0,10.
		expect(h.ringkasan.kr20).toBe(-0.1);
		expect(h.rombel.map((r) => [r.nama, r.peserta, r.rataRata])).toEqual([["IVA", 5, 80], ["IVB", 5, 33.33]]);
		expect(h.rombel[1]!.p.get(101)).toBe(0.6);
	});

	it("tidak menghitung KR-20 bila soal PG siswa berbeda", () => {
		const sebagian = { ...data, answers: data.answers.filter((a) => !(a.sessionId === 1 && a.questionId === 103)) };
		const r = analisisSoal(sebagian).ringkasan;
		expect(r.kr20).toBeNull();
		expect(r.kr20Catatan).toContain("tidak semua siswa");
	});

	it("kategori batas", () => {
		expect([kategoriP(0.29), kategoriP(0.3), kategoriP(0.7), kategoriP(0.71)]).toEqual(["Sukar", "Sedang", "Sedang", "Mudah"]);
		expect([kategoriD(-0.01), kategoriD(0.19), kategoriD(0.2), kategoriD(0.4), kategoriD(0.7)]).toEqual(["Negatif", "Jelek", "Cukup", "Baik", "Baik Sekali"]);
	});

	it("menulis file Excel lengkap yang bisa dibuka ulang", async () => {
		const workbook = workbookBaru(ExcelJS);
		tulisAnalisisWorkbook(workbook, { sekolah: "SD Contoh", kelas: "4", mapel: "Matematika", jenis: "STS", ujian: "STS Matematika" }, h, data.answers);
		const back = new ExcelJS.Workbook();
		await back.xlsx.load((await workbookBytes(workbook)).buffer as ArrayBuffer);
		expect(back.worksheets.map((s) => s.name)).toEqual(["Ringkasan", "Analisis PG", "Analisis Esai", "Pengecoh", "Matriks Jawaban", "Per Rombel"]);

		const teks = (sheet: ExcelJS.Worksheet) => {
			const out: string[] = [];
			sheet.eachRow((row) => row.eachCell((cell) => out.push(String(cell.value))));
			return out;
		};
		const pg = teks(back.getWorksheet("Analisis PG")!);
		expect(pg).toContain("Soal 1");
		expect(pg).toContain("Diterima, perbaiki pengecoh");
		expect(pg.join(" ")).not.toContain("**");
		expect(teks(back.getWorksheet("Matriks Jawaban")!)).toContain("KUNCI");
		expect(teks(back.getWorksheet("Per Rombel")!)).toContain("P IVB");
	});

	it("tanpa lembar Per Rombel bila hanya satu rombel", () => {
		const satu = { ...data, sessions: data.sessions.map((s) => ({ ...s, rombel: "IVA" })) };
		const workbook = workbookBaru(ExcelJS);
		tulisAnalisisWorkbook(workbook, { kelas: "4", mapel: "Matematika", jenis: "STS", ujian: "STS" }, analisisSoal(satu), satu.answers);
		expect(workbook.worksheets.map((s) => s.name)).not.toContain("Per Rombel");
	});
});

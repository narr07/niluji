import { invoke } from "@tauri-apps/api/core";
import { save as saveDialog } from "@tauri-apps/plugin-dialog";
import type ExcelJS from "exceljs";
import { type AnalisisData, analisisSoal } from "~/utils/analisisSoal";
import { tulisAnalisisWorkbook } from "~/utils/analisisSoalXlsx";
import {
	type HasilSessionDetail,
	namaLembar,
	tambahLembarRekap,
	tambahLembarSiswa,
	workbookBaru,
	workbookBytes
} from "~/utils/hasilXlsx";

export interface HasilSessionRow {
	studentName: string
	studentNisn: string
	examTitle: string
	class: string | null
	subject: string
	jenis: string | null
	totalQuestions: number
	answeredCount: number
	pgTotal: number
	pgAnswered: number
	// PG yang benar (sama dengan kunci). Opsional supaya data lama tanpa kolom ini tetap bisa diekspor.
	pgCorrect?: number
	submittedAt: number | null
	score: number | null
	essayScore?: number | null
	finalScore?: number | null
	essayPending?: number
	autoSubmitted?: boolean
}

const finalScoreCell = (s: HasilSessionRow): string | number => {
	if (s.finalScore !== null && s.finalScore !== undefined) return Math.round(s.finalScore);
	return s.submittedAt && s.essayPending ? "Menunggu nilai esai" : "-";
};

const statusText = (s: HasilSessionRow) => {
	if (s.submittedAt) return s.autoSubmitted ? "Selesai otomatis" : "Selesai";
	if (s.pgTotal > 0 && s.pgAnswered >= s.pgTotal && s.totalQuestions > s.pgTotal) return "PG selesai, lanjut esai";
	if (s.pgTotal > 0 && s.pgAnswered < s.pgTotal) return `Mengerjakan PG (${s.pgAnswered}/${s.pgTotal})`;
	return "Sedang mengerjakan";
};

// Jumlah PG, Benar, Salah, dan Kosong ikut ditulis supaya guru bisa menghitung ulang nilai secara manual.
const rekapKolom = [
	"No",
	"Nama",
	"NISN",
	"Mata Pelajaran",
	"Jenis Ujian",
	"Ujian",
	"Progress",
	"Status",
	"Jumlah PG",
	"PG Benar",
	"PG Salah",
	"PG Kosong",
	"Nilai PG",
	"Nilai Esai",
	"Nilai Akhir"
];
const rekapLebar = [5, 28, 14, 18, 14, 26, 10, 22, 11, 11, 11, 11, 10, 10, 13];
const rekapTengah = [1, 3, 7, 9, 10, 11, 12, 13, 14, 15];

const hitunganPg = (s: HasilSessionRow): (string | number)[] => {
	if (s.pgTotal === 0) return ["-", "-", "-", "-"];
	const benar = s.pgCorrect ?? 0;
	return [s.pgTotal, benar, Math.max(0, s.pgAnswered - benar), Math.max(0, s.pgTotal - s.pgAnswered)];
};

const toRow = (s: HasilSessionRow, i: number): (string | number)[] => [
	i + 1,
	s.studentName,
	s.studentNisn,
	s.subject,
	s.jenis ?? "-",
	s.examTitle,
	`${s.answeredCount}/${s.totalQuestions}`,
	statusText(s),
	...hitunganPg(s),
	s.score === null || s.score === undefined || s.pgTotal === 0 ? "-" : Math.round(s.score),
	s.essayScore === null || s.essayScore === undefined ? "-" : Math.round(s.essayScore),
	finalScoreCell(s)
];

const gabungUnik = (values: (string | null | undefined)[]) => [...new Set(values.map((v) => v?.trim()).filter(Boolean))].join(", ") || "-";

const byName = (a: HasilSessionRow, b: HasilSessionRow) => a.studentName.localeCompare(b.studentName, "id");

// ExcelJS dan JSZip dimuat saat guru benar-benar mengekspor, supaya halaman Hasil Ujian cepat terbuka.
const muatExcel = async (): Promise<typeof ExcelJS> => {
	const mod = await import("exceljs");
	return (mod.default ?? mod) as typeof ExcelJS;
};

// Rekap satu kelas/ujian sebagai file .xlsx. Di luar composable supaya bisa dipakai tanpa dialog simpan.
export const rekapWorkbookBytes = async (Excel: typeof ExcelJS, sessions: HasilSessionRow[], sekolah: string) => {
	const workbook = workbookBaru(Excel);
	const urut = [...sessions].sort(byName);
	tambahLembarRekap(
		workbook,
		{
			judul: "Rekap Hasil Ujian",
			sekolah,
			keterangan: [
				["Kelas", gabungUnik(urut.map((s) => s.class))],
				["Mata Pelajaran", gabungUnik(urut.map((s) => s.subject))],
				["Jenis Ujian", gabungUnik(urut.map((s) => s.jenis))],
				["Jumlah Siswa", new Set(urut.map((s) => s.studentNisn)).size]
			]
		},
		rekapKolom,
		urut.map(toRow),
		{ namaLembar: "Rekap", lebar: rekapLebar, kolomTengah: rekapTengah }
	);
	return workbookBytes(workbook);
};

// Satu ujian (kelas + mapel + jenis) yang dianalisis. Kelas berbeda memakai soal berbeda, jadi
// setiap kelas selalu dianalisis sendiri; rombel dalam satu kelas digabung lalu dibandingkan.
export interface TargetAnalisis {
	class: string
	subjectId: number
	subject: string
	jenis: string
}

export const analisisWorkbookBytes = async (Excel: typeof ExcelJS, data: AnalisisData, target: TargetAnalisis, sekolah: string) => {
	const workbook = workbookBaru(Excel);
	tulisAnalisisWorkbook(
		workbook,
		{
			sekolah,
			kelas: target.class,
			mapel: target.subject,
			jenis: target.jenis,
			ujian: gabungUnik(data.sessions.map((s) => s.examTitle))
		},
		analisisSoal(data),
		data.answers
	);
	return workbookBytes(workbook);
};

const ambilAnalisis = (t: TargetAnalisis) =>
	invoke<AnalisisData>("get_item_analysis_data", { class: t.class, subjectId: t.subjectId, jenis: t.jenis });

export const useHasilExport = () => {
	const toast = useToast();

	const reportError = (context: string, error: unknown) => {
		const message = error instanceof Error ? error.message : String(error);
		console.error(`[export] ${context}:`, error);
		toast.add({ title: "Export gagal", description: message, icon: "lucide:x", color: "error" });
	};

	const kosong = () => toast.add({ title: "Tidak ada data untuk diekspor", color: "warning", icon: "lucide:alert-triangle" });

	const selesai = (description: string) => toast.add({ title: "Export selesai", description, icon: "lucide:check", color: "success" });

	// Nama sekolah untuk kop. Bila belum diisi di Pengaturan, kop cukup tanpa nama sekolah.
	const namaSekolah = async () => {
		try {
			return (await invoke<{ name: string }>("get_school")).name;
		} catch {
			return "";
		}
	};

	const simpan = async (path: string, bytes: Uint8Array) => {
		await invoke("write_file_bytes", { path, bytes: Array.from(bytes) });
	};

	const rekapBytes = rekapWorkbookBytes;

	const siswaBytes = async (Excel: typeof ExcelJS, sessionIds: number[], sekolah: string) => {
		const workbook = workbookBaru(Excel);
		const dipakai = new Set<string>();
		const details = await Promise.all(sessionIds.map((sessionId) => invoke<HasilSessionDetail>("get_exam_session_detail", { sessionId })));
		for (const detail of details) {
			tambahLembarSiswa(workbook, detail, {
				sekolah,
				namaLembar: namaLembar([detail.subject, detail.jenis].filter(Boolean).join(" "), dipakai)
			});
		}
		return workbookBytes(workbook);
	};

	const exportOneXlsx = async (defaultFilename: string, sessions: HasilSessionRow[]) => {
		if (!sessions.length) return kosong();
		try {
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Excel", extensions: ["xlsx"] }] });
			if (!path) return;

			const [Excel, sekolah] = await Promise.all([muatExcel(), namaSekolah()]);
			await simpan(path, await rekapBytes(Excel, sessions, sekolah));
			selesai(`File disimpan di ${path}`);
		} catch (error) {
			reportError("exportOneXlsx", error);
		}
	};

	const exportZipOfXlsx = async (defaultFilename: string, files: { name: string, sessions: HasilSessionRow[] }[]) => {
		if (!files.length) return kosong();
		try {
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Zip", extensions: ["zip"] }] });
			if (!path) return;

			const [Excel, sekolah, { default: JSZip }] = await Promise.all([muatExcel(), namaSekolah(), import("jszip")]);
			const zip = new JSZip();
			for (const file of files) {
				zip.file(`${file.name}.xlsx`, await rekapBytes(Excel, file.sessions, sekolah));
			}
			await simpan(path, await zip.generateAsync({ type: "uint8array" }));
			selesai(`${files.length} file disimpan dalam ${path}`);
		} catch (error) {
			reportError("exportZipOfXlsx", error);
		}
	};

	const safeName = (s: string) => s.trim().replace(/[\\/:*?"<>|]+/g, "-").replace(/\s+/g, "-");

	// Satu file per siswa, satu lembar per ujian yang diikutinya.
	const exportStudentDetailXlsx = async (defaultFilename: string, sessions: { sessionId: number }[]) => {
		if (!sessions.length) return kosong();
		try {
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Excel", extensions: ["xlsx"] }] });
			if (!path) return;

			const [Excel, sekolah] = await Promise.all([muatExcel(), namaSekolah()]);
			await simpan(path, await siswaBytes(Excel, sessions.map((s) => s.sessionId), sekolah));
			selesai(`File disimpan di ${path}`);
		} catch (error) {
			reportError("exportStudentDetailXlsx", error);
		}
	};

	const exportStudentDetailZip = async (defaultFilename: string, students: { name: string, sessions: { sessionId: number }[] }[]) => {
		if (!students.length) return kosong();
		try {
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Zip", extensions: ["zip"] }] });
			if (!path) return;

			const [Excel, sekolah, { default: JSZip }] = await Promise.all([muatExcel(), namaSekolah(), import("jszip")]);
			const zip = new JSZip();
			const namaFile = new Set<string>();
			for (const student of students) {
				let nama = safeName(student.name) || "siswa";
				for (let i = 2; namaFile.has(nama.toLowerCase()); i++) nama = `${safeName(student.name)}-${i}`;
				namaFile.add(nama.toLowerCase());
				zip.file(`${nama}.xlsx`, await siswaBytes(Excel, student.sessions.map((s) => s.sessionId), sekolah));
			}
			await simpan(path, await zip.generateAsync({ type: "uint8array" }));
			selesai(`${students.length} file disimpan dalam ${path}`);
		} catch (error) {
			reportError("exportStudentDetailZip", error);
		}
	};

	const belumAdaAnalisis = () => toast.add({
		title: "Belum ada data analisis",
		description: "Analisis soal baru bisa dibuat setelah ada siswa yang mengumpulkan PG.",
		color: "warning",
		icon: "lucide:alert-triangle"
	});

	const exportAnalisisXlsx = async (defaultFilename: string, target: TargetAnalisis) => {
		try {
			const data = await ambilAnalisis(target);
			if (!data.sessions.length) return belumAdaAnalisis();
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Excel", extensions: ["xlsx"] }] });
			if (!path) return;

			const [Excel, sekolah] = await Promise.all([muatExcel(), namaSekolah()]);
			await simpan(path, await analisisWorkbookBytes(Excel, data, target, sekolah));
			const sisa = data.pendingCount ? ` ${data.pendingCount} siswa belum selesai dan tidak ikut dihitung.` : "";
			selesai(`File disimpan di ${path}.${sisa}`);
		} catch (error) {
			reportError("exportAnalisisXlsx", error);
		}
	};

	// Satu file .xlsx per kelas + mapel + jenis, dikumpulkan dalam satu .zip.
	const exportAnalisisZip = async (defaultFilename: string, targets: TargetAnalisis[]) => {
		try {
			const daftar = (await Promise.all(targets.map(async (t) => ({ t, data: await ambilAnalisis(t) })))).filter((x) => x.data.sessions.length);
			if (!daftar.length) return belumAdaAnalisis();
			const path = await saveDialog({ defaultPath: defaultFilename, filters: [{ name: "Zip", extensions: ["zip"] }] });
			if (!path) return;

			const [Excel, sekolah, { default: JSZip }] = await Promise.all([muatExcel(), namaSekolah(), import("jszip")]);
			const zip = new JSZip();
			for (const { t, data } of daftar) {
				zip.file(`${safeName(`Analisis Kelas ${t.class} ${t.subject} ${t.jenis}`)}.xlsx`, await analisisWorkbookBytes(Excel, data, t, sekolah));
			}
			await simpan(path, await zip.generateAsync({ type: "uint8array" }));
			const dilewati = targets.length - daftar.length;
			selesai(`${daftar.length} file disimpan dalam ${path}${dilewati ? ` (${dilewati} ujian dilewati karena belum ada yang mengumpulkan PG)` : ""}.`);
		} catch (error) {
			reportError("exportAnalisisZip", error);
		}
	};

	return { exportOneXlsx, exportZipOfXlsx, exportStudentDetailXlsx, exportStudentDetailZip, exportAnalisisXlsx, exportAnalisisZip, safeName };
};

import type { PdfJs } from "../app/composables/usePdfSoalImport";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, mock } from "bun:test";
import JSZip from "jszip";
import * as XLSX from "xlsx";
import { buildReadingLines, parseKunciLines } from "../app/composables/naskahSoalParser";
import { assembleNaskahImport } from "../app/composables/useNaskahImport";
import { openPdfDocument, readPdfPages } from "../app/composables/usePdfSoalImport";

mock.module("@tauri-apps/plugin-http", () => ({ fetch: async () => new Response("") }));
const { parseSoalMarkdown } = await import("../app/composables/useBankSoalOnline");

// File contoh yang diunduh guru lewat tombol Template harus ada di repo dan bisa diimpor utuh.
// Kalau gagal karena filenya hilang, jalankan: bun run templates
const DIR = join(import.meta.dirname, "..", "public", "templates");
const read = (...path: string[]) => new Uint8Array(readFileSync(join(DIR, ...path)));

const pdfLines = async (bytes: Uint8Array) => {
	const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs") as unknown as PdfJs;
	pdfjs.GlobalWorkerOptions.workerSrc = import.meta.resolve("pdfjs-dist/legacy/build/pdf.worker.mjs");
	const doc = await openPdfDocument(pdfjs, bytes);
	try {
		const { pages } = await readPdfPages(pdfjs, doc, false);
		return { pages: pages.length, ...buildReadingLines(pages) };
	} finally {
		await doc.loadingTask.destroy();
	}
};

describe("template Import PDF", () => {
	it("contoh naskah dan kunci terbaca lengkap tanpa baris yang perlu dicek manual", async () => {
		const kunci = await pdfLines(read("naskah-soal-pdf", "contoh-kunci-jawaban.pdf"));
		const naskah = await pdfLines(read("naskah-soal-pdf", "contoh-naskah-soal.pdf"));
		const { rows, summary } = await assembleNaskahImport({
			format: "pdf",
			lines: naskah.lines,
			kunciFile: parseKunciLines(kunci.lines.flatMap((l) => (l.kind === "text" ? [l.text] : []))),
			pages: naskah.pages,
			twoColumnPages: naskah.twoColumnPages,
			loadImages: async () => ({ loaded: new Map(), failed: 0, unsupported: 0 })
		});
		expect([summary.pgCount, summary.essayCount]).toEqual([10, 3]);
		expect(summary.kunciFromFile).toBe(10);
		expect(rows.filter((r) => !r.valid).map((r) => `${r.number}: ${r.alasanInvalid}`)).toEqual([]);
		expect(rows[1]!.pilihan_c).toBe("50");
		expect(rows[2]!.pilihan_b).toBe("lima ribu tujuh ratus tiga puluh empat");
		expect(rows[11]!.catatanJawabanEsai).toBe("3 x 12 = 36 pensil");
	}, 30_000);
});

describe("template Import Markdown", () => {
	it("versi .md langsung bisa diimpor tanpa gambar", () => {
		const { rows } = parseSoalMarkdown(new TextDecoder().decode(read("soal-template.md")));
		expect(rows).toHaveLength(5);
		expect(rows.filter((r) => !r.valid)).toEqual([]);
		expect(rows.some((r) => r.nama_file_gambar)).toBe(false);
	});

	it("versi .zip membawa gambar yang dirujuk soal", async () => {
		const zip = await JSZip.loadAsync(read("soal-template-markdown.zip"));
		const { rows } = parseSoalMarkdown(await zip.file("soal-template/soal.md")!.async("string"));
		expect(rows.filter((r) => !r.valid)).toEqual([]);
		const gambar = rows.flatMap((r) => (r.nama_file_gambar ? [r.nama_file_gambar] : []));
		expect(gambar).toEqual(["soal-3.png"]);
		expect(zip.file("soal-template/gambar/soal-3.png")).not.toBeNull();
	});
});

describe("template Excel + gambar (.zip)", () => {
	it("kolom image merujuk gambar yang ada di folder gambar", async () => {
		const zip = await JSZip.loadAsync(read("soal-template-excel-gambar.zip"));
		const book = XLSX.read(await zip.file("soal-template/soal.xlsx")!.async("uint8array"));
		const rows = XLSX.utils.sheet_to_json<Record<string, unknown>>(book.Sheets[book.SheetNames[0]!]!);
		const images = rows.flatMap((r) => (r.image ? [String(r.image)] : []));
		expect(images).toEqual(["soal-1.png"]);
		for (const name of images) expect(zip.file(`soal-template/gambar/${name}`)).not.toBeNull();
		expect(zip.file("soal-template/BACA-SAYA.txt")).not.toBeNull();
	});
});

describe("template Excel 97-2003 (.xls)", () => {
	it("isinya sama dengan versi .xlsx", () => {
		for (const name of ["soal-template", "soal-template-esai", "siswa-template"]) {
			const rows = (ext: string) => {
				const book = XLSX.read(read(`${name}.${ext}`));
				return XLSX.utils.sheet_to_json(book.Sheets[book.SheetNames[0]!]!, { raw: false, defval: "" });
			};
			expect(rows("xls")).toEqual(rows("xlsx"));
		}
	});
});

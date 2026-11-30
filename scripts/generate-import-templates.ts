// Membuat file contoh untuk format impor selain Word (Word: generate-word-templates.ts):
//   public/templates/naskah-soal-pdf/contoh-naskah-soal.pdf + contoh-kunci-jawaban.pdf
//   public/templates/soal-template.xls, soal-template-esai.xls, siswa-template.xls
//   public/templates/soal-template.md (tanpa gambar, bisa langsung diimpor)
//   public/templates/soal-template-markdown.zip (soal.md + folder gambar/)
// Isinya fiktif. Jalankan ulang dengan: bun run templates

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync } from "node:zlib";
import JSZip from "jszip";
import * as XLSX from "xlsx";
import { ESAI, PG } from "./contoh-naskah";
import type { Options } from "./contoh-naskah";

const TEMPLATES = join(import.meta.dirname, "..", "public", "templates");

// ---------- PDF ----------
// Penulis PDF minimal: teks Helvetica di halaman A4, cukup untuk naskah contoh yang dibaca
// importer PDF (yang hanya butuh teks beserta posisinya).

interface Segment { x: number, text: string, bold?: boolean }
type Line = Segment[];

const PAGE_W = 595.28;
const PAGE_H = 841.89;
const MARGIN = 56;
const SIZE = 11;
const LEADING = 17;

const centered = (text: string, bold = true): Line => [{ x: (PAGE_W - text.length * SIZE * 0.56) / 2, text, bold }];
const left = (text: string, x = MARGIN, bold = false): Line => [{ x, text, bold }];

const pdfEscape = (s: string) => s.replace(/\\/g, "\\\\").replace(/\(/g, "\\(").replace(/\)/g, "\\)");

const buildPdf = (lines: (Line | "gap")[]) => {
	const pages: string[] = [];
	let ops: string[] = [];
	let y = PAGE_H - MARGIN;
	for (const line of lines) {
		if (line === "gap") {
			y -= LEADING / 2;
			continue;
		}
		if (y < MARGIN) {
			pages.push(ops.join("\n"));
			ops = [];
			y = PAGE_H - MARGIN;
		}
		for (const seg of line)
			ops.push(`BT /${seg.bold ? "F2" : "F1"} ${SIZE} Tf ${seg.x.toFixed(2)} ${y.toFixed(2)} Td (${pdfEscape(seg.text)}) Tj ET`);
		y -= LEADING;
	}
	pages.push(ops.join("\n"));

	// Objek: 1 katalog, 2 daftar halaman, 3-4 font, lalu pasangan (halaman, isi) per halaman.
	const objects: string[] = [];
	const pageIds = pages.map((_, i) => 5 + i * 2);
	objects[1] = "<< /Type /Catalog /Pages 2 0 R >>";
	objects[2] = `<< /Type /Pages /Kids [${pageIds.map((id) => `${id} 0 R`).join(" ")}] /Count ${pages.length} >>`;
	objects[3] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";
	objects[4] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>";
	pages.forEach((content, i) => {
		const id = pageIds[i]!;
		objects[id] = `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${PAGE_W} ${PAGE_H}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents ${id + 1} 0 R >>`;
		objects[id + 1] = `<< /Length ${Buffer.byteLength(content, "latin1")} >>\nstream\n${content}\nendstream`;
	});

	let out = "%PDF-1.4\n";
	const offsets: number[] = [];
	for (let id = 1; id < objects.length; id++) {
		offsets[id] = Buffer.byteLength(out, "latin1");
		out += `${id} 0 obj\n${objects[id]}\nendobj\n`;
	}
	const xref = Buffer.byteLength(out, "latin1");
	out += `xref\n0 ${objects.length}\n0000000000 65535 f \n`;
	for (let id = 1; id < objects.length; id++) out += `${String(offsets[id]).padStart(10, "0")} 00000 n \n`;
	out += `trailer\n<< /Size ${objects.length} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
	return Buffer.from(out, "latin1");
};

const OPT_X = MARGIN + 18;
const optionLines = ({ style, items: [a, b, c, d] }: Options): Line[] => {
	if (style === "lines") return [`a. ${a}`, `b. ${b}`, `c. ${c}`, `d. ${d}`].map((t) => left(t, OPT_X));
	if (style === "row") return [[`a. ${a}`, `b. ${b}`, `c. ${c}`, `d. ${d}`].map((text, i) => ({ x: OPT_X + i * 115, text }))];
	return [
		[{ x: OPT_X, text: `a. ${a}` }, { x: OPT_X + 250, text: `c. ${c}` }],
		[{ x: OPT_X, text: `b. ${b}` }, { x: OPT_X + 250, text: `d. ${d}` }]
	];
};

const naskahPdf = buildPdf([
	centered("SUMATIF TENGAH SEMESTER (CONTOH)"),
	centered("SD CONTOH NILUJI"),
	"gap",
	[{ x: MARGIN, text: "Mata Pelajaran : Matematika" }, { x: 330, text: "Nama : ...................." }],
	[{ x: MARGIN, text: "Kelas : IV (Empat)" }, { x: 330, text: "Nomor : ...................." }],
	"gap",
	left("I. Berilah tanda silang (X) pada huruf a, b, c, atau d pada jawaban yang paling benar!", MARGIN, true),
	...PG.flatMap((soal, i) => [left(`${i + 1}. ${soal.text}`), ...optionLines(soal.options)]),
	"gap",
	left("II. Jawablah pertanyaan di bawah ini dengan benar!", MARGIN, true),
	...ESAI.map((soal, i) => left(`${PG.length + i + 1}. ${soal.text}`))
]);

const half = Math.ceil(PG.length / 2);
const COLS = [MARGIN, MARGIN + 70, MARGIN + 160, MARGIN + 230];
const kunciPdf = buildPdf([
	centered("KUNCI JAWABAN"),
	centered("SUMATIF TENGAH SEMESTER (CONTOH)"),
	"gap",
	left("Mata Pelajaran : Matematika"),
	left("Kelas : IV (Empat)"),
	left(`Jumlah Soal: ${PG.length} Soal Pilihan Ganda, ${ESAI.length} Soal Uraian`),
	"gap",
	left("I. Pilihan Ganda", MARGIN, true),
	["No", "Jawaban", "No", "Jawaban"].map((text, i) => ({ x: COLS[i]!, text, bold: true })),
	...Array.from({ length: half }, (_, i): Line => {
		const right = PG[i + half];
		const cells = [String(i + 1), PG[i]!.kunci, right ? String(i + half + 1) : "", right?.kunci ?? ""];
		return cells.flatMap((text, c) => (text ? [{ x: COLS[c]!, text }] : []));
	}),
	"gap",
	left("II. Uraian", MARGIN, true),
	...ESAI.map((soal, i) => left(`${PG.length + i + 1}. ${soal.jawaban}`))
]);

const PDF_DIR = join(TEMPLATES, "naskah-soal-pdf");
mkdirSync(PDF_DIR, { recursive: true });
writeFileSync(join(PDF_DIR, "contoh-naskah-soal.pdf"), naskahPdf);
writeFileSync(join(PDF_DIR, "contoh-kunci-jawaban.pdf"), kunciPdf);

// ---------- Excel 97-2003 (.xls) ----------
// Nilai sel disalin dari template .xlsx yang sudah ada, jadi kolom dan tipe datanya sama persis.
// Hanya nilainya yang disalin (tanpa gaya) dan wajib BIFF8: gaya dari .xlsx atau bookType "xls"
// (BIFF5) menghasilkan file yang gagal dibaca calamine di importer.

for (const name of ["soal-template", "soal-template-esai", "siswa-template"]) {
	const source = XLSX.read(readFileSync(join(TEMPLATES, `${name}.xlsx`)), { type: "buffer" });
	const sheetName = source.SheetNames[0]!;
	// Teks kosong ("") ditulis sebagai sel kosong: string nol karakter di BIFF8 juga ditolak calamine.
	const values = XLSX.utils.sheet_to_json<unknown[]>(source.Sheets[sheetName]!, { header: 1, raw: true })
		.map((row) => row.map((v) => (v === "" ? null : v)));
	const book = XLSX.utils.book_new();
	XLSX.utils.book_append_sheet(book, XLSX.utils.aoa_to_sheet(values), sheetName);
	writeFileSync(join(TEMPLATES, `${name}.xls`), XLSX.write(book, { type: "buffer", bookType: "biff8" }));
}

// ---------- Markdown ----------

const frontmatter = "---\nkelas: 4\npelajaran: Matematika\njenis: Contoh Template Import\n---\n";
const pg = (n: number, text: string, options: string[], kunci: string, extra = "") =>
	`## ${n}. Pilihan Ganda\n\n${extra}${text}\n\n${options.map((o, i) => `- ${"ABCD"[i]}. ${o}`).join("\n")}\n\nKunci: ${kunci}\nSkor: 1\n`;
const esai = (n: number, text: string) => `## ${n}. Esai\n\n${text}\n\nSkor: 5\n`;

const markdown = (withImage: boolean) => [
	frontmatter,
	pg(1, "Hasil dari 12 + 8 adalah ....", ["18", "20", "22", "24"], "B"),
	pg(2, "Hasil dari 9 x 6 adalah ....", ["45", "54", "56", "63"], "B"),
	withImage
		? pg(3, "Perhatikan gambar di atas. Pecahan yang ditunjukkan gambar tersebut adalah ....", ["2/8", "3/9", "2/4", "1/4"], "C", "![gambar](gambar/soal-3.png)\n\n")
		: pg(3, "Pecahan yang senilai dengan 1/2 adalah ....", ["2/8", "3/9", "2/4", "1/4"], "C"),
	esai(4, "Ibu membeli 3 lusin telur. Berapa butir telur yang dibeli ibu? Jelaskan cara menghitungnya."),
	esai(5, "Sebuah kebun berbentuk persegi panjang dengan panjang 12 meter dan lebar 8 meter. Berapa luas kebun tersebut?")
].join("\n");

// Gambar soal no. 3: persegi panjang dibagi 4, dua bagian diarsir (2/4).
const crcTable = Array.from({ length: 256 }, (_, n) => {
	let c = n;
	for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
	return c >>> 0;
});
const crc32 = (buf: Buffer) => {
	let c = 0xFFFFFFFF;
	for (const byte of buf) c = crcTable[(c ^ byte) & 0xFF]! ^ (c >>> 8);
	return (c ^ 0xFFFFFFFF) >>> 0;
};
const chunk = (type: string, data: Buffer) => {
	const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
	const out = Buffer.alloc(8 + data.length + 4);
	out.writeUInt32BE(data.length, 0);
	body.copy(out, 4);
	out.writeUInt32BE(crc32(body), 8 + data.length);
	return out;
};
const pecahanPng = () => {
	const [w, h, pad, parts, shaded] = [320, 140, 20, 4, 2];
	const raw = Buffer.alloc((w * 3 + 1) * h);
	for (let y = 0; y < h; y++) {
		raw[y * (w * 3 + 1)] = 0;
		for (let x = 0; x < w; x++) {
			const inside = x >= pad && x < w - pad && y >= pad && y < h - pad;
			const partWidth = (w - 2 * pad) / parts;
			const border = inside && (x - pad < 3 || w - pad - x <= 3 || y - pad < 3 || h - pad - y <= 3 || (x - pad) % partWidth < 3);
			const fill = inside && Math.floor((x - pad) / partWidth) < shaded;
			const [r, g, b] = border ? [30, 30, 30] : fill ? [96, 165, 250] : [255, 255, 255];
			raw.set([r, g, b], y * (w * 3 + 1) + 1 + x * 3);
		}
	}
	const ihdr = Buffer.alloc(13);
	ihdr.writeUInt32BE(w, 0);
	ihdr.writeUInt32BE(h, 4);
	ihdr.set([8, 2, 0, 0, 0], 8);
	return Buffer.concat([Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
};

// ---------- Paket ZIP (file soal + folder gambar) ----------
// ZIP hanya kemasan: guru mengekstraknya, lalu mengimpor file soal dari folder hasil ekstrak.

const bacaSaya = (fileSoal: string, caraTulis: string) => [
	"CARA MEMAKAI TEMPLATE INI",
	"",
	"1. Ekstrak ZIP ini dulu (klik kanan > Extract All). ZIP tidak bisa diimpor langsung.",
	`2. Isi soal di file ${fileSoal}.`,
	"3. Simpan semua gambar soal di folder \"gambar\" di sebelah file soal.",
	`4. ${caraTulis}`,
	"5. Di NILUJI: Bank Soal > pilih kelas, mapel, jenis ujian > Import Soal, lalu pilih file soal.",
	"   Gambar diambil otomatis dari folder \"gambar\".",
	"",
	"ATURAN NAMA GAMBAR",
	"- Format: JPG, PNG, GIF, atau WEBP. Maksimal 10 MB per gambar.",
	"- Nama bebas, misalnya soal-1.png, soal-2.jpg. Hindari dua gambar dengan nama sama.",
	"- Huruf besar/kecil tidak berpengaruh: Soal-1.PNG sama dengan soal-1.png.",
	"- Setelah impor, NILUJI menyebutkan gambar yang tidak ditemukan supaya bisa diperbaiki.",
	""
].join("\r\n");

const writeZip = async (name: string, files: Record<string, string | Uint8Array | Buffer>) => {
	const zip = new JSZip();
	for (const [path, content] of Object.entries(files)) zip.file(path, content);
	for (const file of Object.values(zip.files)) file.date = new Date("2026-01-01T00:00:00Z");
	writeFileSync(join(TEMPLATES, name), await zip.generateAsync({ type: "uint8array", compression: "DEFLATE" }));
};

writeFileSync(join(TEMPLATES, "soal-template.md"), markdown(false));
await writeZip("soal-template-markdown.zip", {
	"soal-template/soal.md": markdown(true),
	"soal-template/gambar/soal-3.png": pecahanPng(),
	"soal-template/BACA-SAYA.txt": bacaSaya("soal.md", "Tulis gambar di soal seperti ini: ![gambar](gambar/soal-3.png). Gambar opsi: - A. teks ![opsi-A](gambar/soal-1-opsi-a.png)")
});

// Excel dengan kolom image terisi untuk soal pertama.
const excelSource = XLSX.read(readFileSync(join(TEMPLATES, "soal-template.xlsx")), { type: "buffer" });
const [excelHeader, ...excelRows] = XLSX.utils.sheet_to_json<unknown[]>(excelSource.Sheets[excelSource.SheetNames[0]!]!, { header: 1, raw: true });
const imageCol = (excelHeader as string[]).indexOf("image");
const gambarRow = excelHeader!.map((h) => ({ no: 1, question: "Perhatikan gambar. Bagian yang diarsir menunjukkan pecahan ....", image: "soal-1.png", answer_a: "1/4", answer_b: "2/4", answer_c: "3/4", answer_d: "4/4", correct_answer: "B", score: 1 } as Record<string, unknown>)[h as string] ?? null);
const excelBook = XLSX.utils.book_new();
XLSX.utils.book_append_sheet(excelBook, XLSX.utils.aoa_to_sheet([excelHeader!, gambarRow, ...excelRows.map((r, i) => [i + 2, ...r.slice(1)])]), "Soal");
if (imageCol < 0) throw new Error("Kolom image tidak ada di soal-template.xlsx");
await writeZip("soal-template-excel-gambar.zip", {
	"soal-template/soal.xlsx": XLSX.write(excelBook, { type: "buffer", bookType: "xlsx" }),
	"soal-template/gambar/soal-1.png": pecahanPng(),
	"soal-template/BACA-SAYA.txt": bacaSaya("soal.xlsx", "Tulis nama file gambar di kolom \"image\" pada baris soalnya, misalnya soal-1.png.")
});

console.log(`Template PDF, XLS, Markdown, dan ZIP dibuat di ${TEMPLATES}`);

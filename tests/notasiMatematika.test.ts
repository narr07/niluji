import type { PdfTextItem } from "../app/composables/naskahSoalParser";
import { describe, expect, it } from "bun:test";
import JSZip from "jszip";
import { readDocxNaskah } from "../app/composables/docxNaskahReader";
import { buildReadingLines } from "../app/composables/naskahSoalParser";
import { toSubscript, toSuperscript, ubahNotasiPangkat } from "../app/composables/notasiMatematika";

describe("toSuperscript / toSubscript", () => {
	it("mengubah angka dan huruf ke karakter Unicode", () => {
		expect(toSuperscript("2")).toBe("²");
		expect(toSuperscript("n+1")).toBe("ⁿ⁺¹");
		expect(toSubscript("2")).toBe("₂");
	});

	it("mempertahankan spasi di sekitar teks", () => {
		expect(toSuperscript("2 ")).toBe("² ");
	});

	it("huruf o yang dinaikkan dibaca sebagai derajat", () => {
		expect(toSuperscript("o")).toBe("°");
	});

	it("memakai ^(…) bila ada huruf tanpa versi Unicode", () => {
		expect(toSuperscript("Q")).toBe("^(Q)");
		expect(toSubscript("bc")).toBe("_(bc)");
	});
});

describe("ubahNotasiPangkat", () => {
	it("mengubah notasi ketik menjadi pangkat dan indeks", () => {
		expect(ubahNotasiPangkat("2^2 x 3^2")).toBe("2² x 3²");
		expect(ubahNotasiPangkat("x^(n+1)")).toBe("xⁿ⁺¹");
		expect(ubahNotasiPangkat("H_2O dan CO_2")).toBe("H₂O dan CO₂");
	});

	it("tidak mengubah teks biasa dan aman dijalankan berulang", () => {
		expect(ubahNotasiPangkat("nama_file 25%")).toBe("nama_file 25%");
		expect(ubahNotasiPangkat(ubahNotasiPangkat("a^Q"))).toBe("a^(Q)");
	});
});

describe("pangkat dari naskah", () => {
	it("PDF: teks kecil yang lebih tinggi dibaca sebagai pangkat, yang lebih rendah sebagai indeks", () => {
		// Diambil dari naskah asli: "a. 2 x 3²   c. 2² x 3" (pangkat 8pt, 4pt di atas garis dasar 12pt).
		const items: PdfTextItem[] = [
			{ str: "a. 2 x 3", x: 99.3, y: 606.2, width: 35.3, height: 12 },
			{ str: "2", x: 134.6, y: 602.2, width: 4, height: 8 },
			{ str: "c. 2", x: 380.8, y: 606.2, width: 17.3, height: 12 },
			{ str: "2", x: 398.1, y: 602.2, width: 4, height: 8 },
			{ str: " ", x: 402.1, y: 602.2, width: 2, height: 8 },
			{ str: "x 3", x: 404.1, y: 606.2, width: 16, height: 12 },
			{ str: "Rumus air H", x: 99.3, y: 640, width: 60, height: 12 },
			{ str: "2", x: 159.3, y: 643, width: 4, height: 8 },
			{ str: "O", x: 163.3, y: 640, width: 8, height: 12 }
		];
		const texts = buildReadingLines([{ width: 595, height: 842, items, images: [] }]).lines.flatMap((l) => (l.kind === "text" ? [l.text] : []));
		expect(texts).toEqual(["a. 2 x 3² c. 2² x 3", "Rumus air H₂O"]);
	});

	it("Word: run bertanda superscript/subscript menjadi pangkat dan indeks", async () => {
		const W = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
		const run = (text: string, vert?: string) => `<w:r>${vert ? `<w:rPr><w:vertAlign w:val="${vert}"/></w:rPr>` : ""}<w:t xml:space="preserve">${text}</w:t></w:r>`;
		// vertAlign milik tanda paragraf (di w:pPr) tidak boleh ikut mengubah teks.
		const body = `<w:p><w:pPr><w:rPr><w:vertAlign w:val="superscript"/></w:rPr></w:pPr>${run("a. 2 x 3")}${run("2", "superscript")}${run(" dan H")}${run("2", "subscript")}${run("O")}</w:p>`;
		const zip = new JSZip();
		zip.file("word/document.xml", `<?xml version="1.0"?><w:document ${W}><w:body>${body}</w:body></w:document>`);
		const { lines } = await readDocxNaskah(await zip.generateAsync({ type: "uint8array" }));
		expect(lines.flatMap((l) => (l.kind === "text" ? [l.text] : []))).toEqual(["a. 2 x 3² dan H₂O"]);
	});
});

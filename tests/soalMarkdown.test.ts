import { describe, expect, it, mock } from "bun:test";

mock.module("@tauri-apps/plugin-http", () => ({ fetch: async () => new Response("") }));

const { parseSoalMarkdown } = await import("../app/composables/useBankSoalOnline");
const { renderSoalMarkdown, stripSoalMarkdown } = await import("../app/composables/useSoalMarkdown");

const soal = (body: string) => `---\nkelas: 6\npelajaran: Uji\njenis: STS\n---\n\n## 1. Pilihan Ganda\n\n${body}\n`;

describe("parseSoalMarkdown", () => {
	it("mempertahankan opsi E beserta gambarnya", () => {
		const text = soal("Pilih satu\n\n- A. satu\n- B. dua\n- C. tiga\n- D. empat\n- E. lima ![opsi-E](gambar/soal-1-opsi-e.png)\n\nKunci: E\nSkor: 2");
		const { rows } = parseSoalMarkdown(text);
		expect(rows[0]!.pilihan_e).toBe("lima");
		expect(rows[0]!.pilihan_e_gambar).toBe("soal-1-opsi-e.png");
		expect(rows[0]!.valid).toBe(true);
		expect(rows[0]!.skor).toBe(2);
	});

	it("menandai kunci yang tidak cocok dengan pilihan", () => {
		const { rows } = parseSoalMarkdown(soal("Pilih\n\n- A. satu\n- B. dua\n\nKunci: E\nSkor: 1"));
		expect(rows[0]!.valid).toBe(false);
		expect(rows[0]!.alasan_invalid).toContain("kunci");
	});
});

describe("renderSoalMarkdown", () => {
	it("tidak merender HTML dari teks soal", () => {
		const html = renderSoalMarkdown("<img src=x onerror=alert(1)> **tebal**");
		expect(html).not.toContain("<img");
		expect(html).toContain("&lt;img");
		expect(html).toContain("<strong>tebal</strong>");
	});
});

describe("tabel di teks soal", () => {
	const soalTabel = [
		"Perhatikan tabel berikut!",
		"",
		"| No. | Alat |",
		"| --- | --- |",
		"| (1) | **setrika** \\| listrik |",
		"| (2) | <b>lampu</b> |",
		"",
		"Pilih yang tepat ...."
	].join("\n");

	it("merender tabel markdown sebagai tabel HTML tanpa baris kosong di sekitarnya", () => {
		const html = renderSoalMarkdown(soalTabel);
		expect(html.startsWith("Perhatikan tabel berikut!<div")).toBe(true);
		expect(html.endsWith("</div>Pilih yang tepat ....")).toBe(true);
		expect(html).toContain("<th class=\"border border-default px-2 py-1 text-left align-top\">No.</th>");
		expect(html).toContain("<strong>setrika</strong> | listrik</td>");
		expect(html).toContain("&lt;b&gt;lampu&lt;/b&gt;");
		expect(html).not.toContain("---");
	});

	it("tetap memakai <br> untuk pindah baris di luar tabel", () => {
		expect(renderSoalMarkdown("satu\n\ndua")).toBe("satu<br><br>dua");
	});

	it("membuang semua baris kosong di sekitar tabel yang ditulis editor", () => {
		const html = renderSoalMarkdown("Atas\n\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n\nBawah");
		expect(html.startsWith("Atas<div")).toBe(true);
		expect(html.endsWith("</div>Bawah")).toBe(true);
	});

	it("menampilkan tabel sebagai teks polos di pratinjau", () => {
		expect(stripSoalMarkdown("| No. | Alat |\n| --- | --- |\n| (1) | lampu |")).toBe("No.  Alat\n(1)  lampu");
	});
});

import { describe, expect, it } from "bun:test";
import { uraiCatatanRilis } from "../app/utils/catatanRilis";

describe("uraiCatatanRilis", () => {
	it("membaca catatan dari CHANGELOG dan berhenti sebelum petunjuk unduh", () => {
		const body = [
			"Rilis ini membuat tabel tetap menjadi tabel.",
			"",
			"### Tabel di soal",
			"",
			"- Impor **Word** dan `PDF` mempertahankan tabel.",
			"- Editor punya menu **Tabel**.",
			"",
			"---",
			"",
			"## Unduh Installer NILUJI v1.9.0",
			"- **Windows (64-bit)**: Unduh berkas setup"
		].join("\n");
		expect(uraiCatatanRilis(body)).toEqual([
			{ jenis: "paragraf", teks: ["Rilis ini membuat tabel tetap menjadi tabel."] },
			{ jenis: "judul", teks: ["Tabel di soal"] },
			{ jenis: "daftar", teks: ["Impor Word dan PDF mempertahankan tabel.", "Editor punya menu Tabel."] }
		]);
	});

	it("mengembalikan daftar kosong bila catatan kosong", () => {
		expect(uraiCatatanRilis("")).toEqual([]);
	});
});

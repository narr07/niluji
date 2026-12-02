export interface CatatanBlok {
	jenis: "judul" | "daftar" | "paragraf"
	teks: string[]
}

// Catatan rilis (Markdown dari CHANGELOG) diurai menjadi judul, daftar, dan paragraf. Bagian
// sesudah garis "---" adalah petunjuk unduh installer, tidak perlu tampil di aplikasi.
export const uraiCatatanRilis = (body: string): CatatanBlok[] => {
	const polos = (s: string) => s.replace(/\*\*(.+?)\*\*/g, "$1").replace(/`([^`]+)`/g, "$1").trim();
	const blok: CatatanBlok[] = [];
	for (const raw of body.split(/\r?\n/)) {
		const line = raw.trim();
		if (/^-{3,}$/.test(line)) break;
		if (!line) continue;
		const judul = /^#{1,6}\s+(.*)$/.exec(line);
		const butir = /^[-*]\s+(.*)$/.exec(line);
		if (judul) {
			blok.push({ jenis: "judul", teks: [polos(judul[1]!)] });
		} else if (butir) {
			const last = blok.at(-1);
			if (last?.jenis === "daftar") last.teks.push(polos(butir[1]!));
			else blok.push({ jenis: "daftar", teks: [polos(butir[1]!)] });
		} else {
			blok.push({ jenis: "paragraf", teks: [polos(line)] });
		}
	}
	return blok;
};

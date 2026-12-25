// CHANGELOG.md diurai menjadi daftar rilis untuk halaman Tentang → Changelog.
// Format yang dibaca: "## 0.2.0 (2026-12-13)" atau "## 0.1.0 (belum dirilis)", lalu "### Judul bagian"
// (boleh tidak ada) dan butir "- ...". Tanda **tebal** dan `kode` dibuang supaya teksnya polos.

export interface BagianRilis {
	judul?: string;
	butir: string[];
}

export interface Rilis {
	versi: string;
	keterangan?: string;
	bagian: BagianRilis[];
}

const polos = (s: string) => s.replace(/\*\*(.+?)\*\*/g, "$1").replace(/`([^`]+)`/g, "$1").trim();

export function uraiChangelog(md: string): Rilis[] {
	const rilis: Rilis[] = [];
	for (const raw of md.split(/\r?\n/)) {
		const line = raw.trim();
		const versi = /^##\s+v?(\d[\w.-]*)\s*(?:\((.+)\))?/.exec(line);
		if (versi) {
			rilis.push({ versi: versi[1]!, keterangan: versi[2]?.trim(), bagian: [] });
			continue;
		}
		const now = rilis.at(-1);
		if (!now)
			continue;
		const judul = /^###\s+(.+)$/.exec(line);
		if (judul) {
			now.bagian.push({ judul: polos(judul[1]!), butir: [] });
			continue;
		}
		const butir = /^[-*]\s+(.+)$/.exec(line);
		if (butir) {
			if (!now.bagian.length)
				now.bagian.push({ butir: [] });
			now.bagian.at(-1)!.butir.push(polos(butir[1]!));
		}
	}
	return rilis;
}

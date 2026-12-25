// Mengambil butir utama dari catatan rilis (CHANGELOG.md atau isi GitHub Release) untuk kartu
// "Yang baru". Butir "- **Judul.** penjelasan" dipakai apa adanya; butir tanpa judul tebal memakai
// judul bagiannya ("### Simpan PDF"), satu butir per bagian.

export interface Sorotan {
	versi: string;
	judul: string;
	teks: string;
}

const polos = (s: string) => s.replace(/\*\*(.+?)\*\*/g, "$1").replace(/`([^`]+)`/g, "$1").replace(/(^|\s)\*(\S[^*]*)\*/g, "$1$2").trim();
const kapital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

export function uraiSorotan(md: string, versiAwal = "", maks = 3): Sorotan[] {
	const hasil: Sorotan[] = [];
	let versi = versiAwal;
	let bagian = "";
	for (const baris of md.split(/\r?\n/)) {
		// Di GitHub Release, garis pemisah menandai mulainya petunjuk unduh.
		if (hasil.length >= maks || (/^-{3,}\s*$/.test(baris) && hasil.length))
			break;
		const judul = /^#{2,4}\s+(\S.*)$/.exec(baris);
		if (judul) {
			const v = /\d+\.\d+\.\d+/.exec(judul[1]!)?.[0];
			versi = v ?? versi;
			bagian = v ? "" : polos(judul[1]!).replace(/:$/, "");
			continue;
		}
		const butir = /^[-*]\s+(\S.*)$/.exec(baris)?.[1];
		if (!butir)
			continue;
		const tebal = /^\*\*([^*]+)\*\*(.*)$/.exec(butir);
		if (tebal) {
			hasil.push({ versi, judul: polos(tebal[1]!).replace(/[.:]$/, ""), teks: kapital(polos(tebal[2]!.trim().replace(/^\([^)]*\)/, "").replace(/^[:.\s]+/, ""))) });
		} else if (bagian) {
			hasil.push({ versi, judul: bagian, teks: polos(butir) });
			bagian = "";
		}
	}
	return hasil;
}

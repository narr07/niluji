// Penanda posisi gambar yang disisipkan guru di dalam teks soal lewat tombol "Sisipkan Gambar"
// di toolbar editor (lihat SoalEditor.vue) — dipakai supaya gambar bisa muncul di TENGAH teks
// (mis. "Perhatikan gambar berikut! [[gambar]] Apa nama alat di atas?"), bukan cuma selalu di
// bawah semua teks. Soal lama yang belum pernah pakai tombol ini tidak punya penanda sama sekali
// di teksnya — itu sengaja, supaya pemanggil (cbt.vue dll) tahu kapan harus fallback ke perilaku
// lama (gambar tetap render di bawah teks, lewat elemen <img> terpisah).
//
// Yang benar-benar DISISIPKAN ke editor cuma "[[gambar]]" polos — tapi begitu UEditor
// menyerialisasi isinya ke markdown (setiap kali ada perubahan), tanda kurung siku ikut
// di-escape jadi "\[\[gambar\]\]" (aturan markdown umum, supaya "[...]" tidak kebaca sebagai
// awal link/gambar beneran). Jadi yang benar-benar TERSIMPAN di database bentuknya yang sudah
// di-escape itu — pola pencarian di bawah ini sengaja mentolerir backslash opsional di tiap
// kurung siku, supaya cocok baik untuk bentuk polos maupun yang sudah di-escape.
const IMAGE_PLACEHOLDER_SOURCE = "\\\\?\\[\\\\?\\[gambar\\\\?\\]\\\\?\\]";

export const hasSoalImagePlaceholder = (raw: string): boolean => new RegExp(IMAGE_PLACEHOLDER_SOURCE).test(raw ?? "");

export const insertSoalImagePlaceholder = "[[gambar]]";

// Konten soal disimpan sebagai markdown ringan (dari UEditor: **tebal**, *miring*, <u>garis
// bawah</u>, ~~coret~~, [[gambar]]). Untuk ditampilkan (bukan diedit) di halaman ujian siswa,
// tabel Bank Soal, dan halaman penilaian, teksnya di-escape dulu SEBELUM pola markdown diproses —
// jadi tag HTML apa pun yang kebetulan ada di teks soal tidak pernah dirender sebagai HTML asli,
// cuma 4 tag aman (strong/em/u/s) plus <img> dari penanda [[gambar]] yang sengaja disisipkan di
// sini yang bisa muncul.
export const renderSoalMarkdown = (raw: string, imageUrl?: string | null): string => {
	if (!raw) return "";

	const escaped = raw
		.replace(/&/g, "&amp;")
		.replace(/</g, "&lt;")
		.replace(/>/g, "&gt;");

	const withMarks = escaped
		.replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
		.replace(/(?<!\*)\*([^*\n]+?)\*(?!\*)/g, "<em>$1</em>")
		.replace(/&lt;u&gt;(.+?)&lt;\/u&gt;/g, "<u>$1</u>")
		.replace(/~~(.+?)~~/g, "<s>$1</s>");

	const imageTag = imageUrl ? `<img src="${imageUrl}" class="max-w-full rounded-md my-2" alt="">` : "";
	const withImage = withMarks.replace(new RegExp(IMAGE_PLACEHOLDER_SOURCE, "g"), imageTag);

	return renderTables(withImage);
};

// Tabel markdown (GFM): baris "| a | b |" yang baris keduanya garis pemisah "| --- | --- |".
// Ditulis oleh import PDF/Word dan oleh editor soal. Baris kosong di sekitar tabel tidak
// dijadikan <br>, karena tabel sudah blok tersendiri.
const TABLE_SEPARATOR = /^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)*\|?\s*$/;
const isTableRow = (line: string) => line.trimStart().startsWith("|");

const splitTableRow = (line: string) =>
	line.trim().replace(/^\|/, "").replace(/(?<!\\)\|$/, "").split(/(?<!\\)\|/)
		.map((cell) => cell.trim().replace(/\\\|/g, "|").replace(/&lt;br\s*\/?&gt;/gi, "<br>"));

const renderTables = (html: string): string => {
	const lines = html.split("\n");
	const parts: { table: boolean, html: string }[] = [];
	for (let i = 0; i < lines.length; i++) {
		if (isTableRow(lines[i]!) && TABLE_SEPARATOR.test(lines[i + 1] ?? "")) {
			const header = splitTableRow(lines[i]!);
			const body: string[][] = [];
			let j = i + 2;
			while (j < lines.length && isTableRow(lines[j]!)) body.push(splitTableRow(lines[j++]!));
			const cell = (tag: string, text: string) => `<${tag} class="border border-default px-2 py-1 text-left align-top">${text}</${tag}>`;
			const row = (cells: string[], tag: string) => `<tr>${header.map((_, k) => cell(tag, cells[k] ?? "")).join("")}</tr>`;
			// Tabel hasil impor tanpa judul kolom punya baris judul kosong; baris itu tidak ditampilkan.
			const thead = header.some(Boolean) ? `<thead>${row(header, "th")}</thead>` : "";
			parts.push({
				table: true,
				html: `<div class="my-2 overflow-x-auto"><table class="border-collapse text-sm">${thead}<tbody>${body.map((r) => row(r, "td")).join("")}</tbody></table></div>`
			});
			i = j - 1;
			continue;
		}
		parts.push({ table: false, html: lines[i]! });
	}

	// Baris kosong yang menempel ke tabel cukup dibuang (editor soal menulis dua baris kosong di
	// sekitar tabel).
	const isBlank = (k: number) => !parts[k]!.table && !parts[k]!.html.trim();
	const nextFilled = (k: number, step: number) => {
		while (k >= 0 && k < parts.length && isBlank(k)) k += step;
		return parts[k];
	};
	const kept = parts.filter((_, k) => !isBlank(k) || !(nextFilled(k, -1)?.table || nextFilled(k, 1)?.table));
	return kept.map((part, k) => (k > 0 && !part.table && !kept[k - 1]!.table ? "<br>" : "") + part.html).join("");
};

// Versi teks polos (tanpa tag) buat pratinjau singkat di tabel/daftar, biar tidak ada simbol
// markdown ("**", "~~", "[[gambar]]", dst) yang ikut kelihatan.
export const stripSoalMarkdown = (raw: string): string =>
	(raw ?? "")
		.replace(/\*\*(.+?)\*\*/g, "$1")
		.replace(/(?<!\*)\*([^*\n]+?)\*(?!\*)/g, "$1")
		.replace(/<u>(.+?)<\/u>/g, "$1")
		.replace(/~~(.+?)~~/g, "$1")
		.replace(new RegExp(IMAGE_PLACEHOLDER_SOURCE, "g"), "")
		// Tabel: garis pemisah dibuang, sel cukup dipisah spasi.
		.split("\n")
		.filter((line) => !(line.includes("|") && TABLE_SEPARATOR.test(line)))
		.map((line) => (isTableRow(line) ? splitTableRow(line).filter(Boolean).join("  ") : line))
		.join("\n");

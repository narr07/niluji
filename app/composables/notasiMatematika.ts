// Pangkat dan indeks bawah disimpan sebagai karakter Unicode (2² × 3², H₂O), bukan format teks.
// Dengan begitu tampilannya sama di editor, halaman ujian siswa, pratinjau, Excel, dan ekspor
// tanpa perlu dukungan format apa pun. Dipakai importer Word/PDF dan tombol pangkat di editor.

const SUPERSCRIPT: Record<string, string> = {
	0: "⁰", 1: "¹", 2: "²", 3: "³", 4: "⁴", 5: "⁵", 6: "⁶", 7: "⁷", 8: "⁸", 9: "⁹",
	"+": "⁺", "-": "⁻", "−": "⁻", "=": "⁼", "(": "⁽", ")": "⁾",
	a: "ᵃ", b: "ᵇ", c: "ᶜ", d: "ᵈ", e: "ᵉ", f: "ᶠ", g: "ᵍ", h: "ʰ", i: "ⁱ", j: "ʲ", k: "ᵏ", l: "ˡ", m: "ᵐ",
	n: "ⁿ", o: "ᵒ", p: "ᵖ", r: "ʳ", s: "ˢ", t: "ᵗ", u: "ᵘ", v: "ᵛ", w: "ʷ", x: "ˣ", y: "ʸ", z: "ᶻ"
};

const SUBSCRIPT: Record<string, string> = {
	0: "₀", 1: "₁", 2: "₂", 3: "₃", 4: "₄", 5: "₅", 6: "₆", 7: "₇", 8: "₈", 9: "₉",
	"+": "₊", "-": "₋", "−": "₋", "=": "₌", "(": "₍", ")": "₎",
	a: "ₐ", e: "ₑ", h: "ₕ", i: "ᵢ", j: "ⱼ", k: "ₖ", l: "ₗ", m: "ₘ", n: "ₙ", o: "ₒ", p: "ₚ", r: "ᵣ",
	s: "ₛ", t: "ₜ", u: "ᵤ", v: "ᵥ", x: "ₓ"
};

const convert = (text: string, map: Record<string, string>, fallback: string) => {
	const core = text.trim();
	if (!core) return text;
	const chars = [...core];
	if (chars.some((ch) => !/\s/.test(ch) && !map[ch])) {
		// Ada huruf tanpa versi Unicode (mis. q atau huruf kapital): tulis sebagai ^(…) / _(…) supaya maknanya tetap terbaca.
		return text.replace(core, `${fallback}(${core})`);
	}
	return text.replace(core, chars.map((ch) => map[ch] ?? ch).join(""));
};

export const toSuperscript = (text: string) => {
	// Di naskah Indonesia, huruf o kecil yang dinaikkan biasanya berarti derajat (90ᵒ → 90°).
	if (/^\s*[oO]\s*$/.test(text)) return text.replace(/[oO]/, "°");
	return convert(text, SUPERSCRIPT, "^");
};

export const toSubscript = (text: string) => convert(text, SUBSCRIPT, "_");

// Cara cepat menulis pangkat di kolom teks biasa: 3^2 → 3², x^(n+1) → xⁿ⁺¹, H_2O → H₂O.
// Indeks bawah hanya untuk angka atau tanda kurung, supaya kata seperti nama_file tidak berubah.
export const ubahNotasiPangkat = (text: string) =>
	text
		.replace(/\^(\([^()]+\)|[0-9]+|[a-z])/gi, (_, s: string) => toSuperscript(s.replace(/^\((.*)\)$/, "$1")))
		.replace(/_(\([^()]+\)|[0-9]+)/g, (_, s: string) => toSubscript(s.replace(/^\((.*)\)$/, "$1")));

// Simbol yang sering dipakai di soal matematika dan IPA, untuk menu Simbol di editor.
export const SIMBOL_MATEMATIKA = [
	"×", "÷", "±", "−", "=", "≠", "≈", "<", ">", "≤", "≥",
	"√", "∛", "π", "°", "∠", "△", "⊥", "∥", "∞", "%",
	"½", "⅓", "⅔", "¼", "¾", "⅕", "⅛"
];

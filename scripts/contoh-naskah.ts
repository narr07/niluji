// Isi naskah contoh yang dipakai bersama oleh template Word dan PDF, supaya keduanya sama persis.

// Tiga gaya penulisan opsi yang dikenali importer: satu per baris, berjajar satu baris, dan 2x2.
export type Options = { style: "lines" | "row" | "grid", items: [string, string, string, string] };
export interface PgSoal { text: string, options: Options, kunci: "A" | "B" | "C" | "D" }

export const PG: PgSoal[] = [
	{ text: "Hasil dari 12.352 + 4.673 adalah ....", options: { style: "lines", items: ["16.925", "17.025", "17.235", "18.355"] }, kunci: "B" },
	{ text: "Hasil dari 250 : 5 = ....", options: { style: "row", items: ["40", "45", "50", "55"] }, kunci: "C" },
	{ text: "Bilangan 5.734 dibaca ....", options: { style: "grid", items: ["lima tujuh tiga empat", "lima ribu tujuh ratus tiga puluh empat", "lima ribu tujuh puluh tiga", "lima ratus tujuh puluh tiga"] }, kunci: "B" },
	{ text: "Faktor dari 12 adalah ....", options: { style: "lines", items: ["1, 2, 3, 4, 6, 12", "1, 2, 3, 4, 5, 12", "2, 4, 6, 8", "1, 3, 6, 9"] }, kunci: "A" },
	{ text: "Kelipatan 4 yang kurang dari 20 adalah ....", options: { style: "row", items: ["4, 8, 12, 16", "4, 8, 10, 16", "8, 12, 16, 20", "4, 6, 8, 10"] }, kunci: "A" },
	{ text: "Ibu membagi 24 kue sama banyak kepada 6 anak. Setiap anak mendapat ... kue.", options: { style: "row", items: ["3", "4", "5", "6"] }, kunci: "B" },
	{ text: "Pecahan 1/2 senilai dengan ....", options: { style: "lines", items: ["2/3", "2/4", "3/4", "1/3"] }, kunci: "B" },
	{ text: "Nilai tempat angka 8 pada bilangan 18.465 adalah ....", options: { style: "grid", items: ["satuan", "puluhan", "ratusan", "ribuan"] }, kunci: "D" },
	{ text: "Hasil dari 15 x 4 = ....", options: { style: "row", items: ["45", "50", "55", "60"] }, kunci: "D" },
	{ text: "Bilangan terkecil dari 3.845, 3.458, 3.584, dan 3.854 adalah ....", options: { style: "lines", items: ["3.845", "3.458", "3.584", "3.854"] }, kunci: "B" }
];

export const ESAI = [
	{ text: "Sebutkan tiga bilangan kelipatan 5 yang kurang dari 20!", jawaban: "5, 10, dan 15" },
	{ text: "Ani membeli 3 kotak pensil. Setiap kotak berisi 12 pensil. Berapa jumlah pensil Ani?", jawaban: "3 x 12 = 36 pensil" },
	{ text: "Tuliskan bilangan 9.021 dengan kata-kata!", jawaban: "Sembilan ribu dua puluh satu" }
];

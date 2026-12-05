import type { Katalog, PaketEntry } from "./useBankSoalGugus";
import type { BankSoalOnlineRow } from "./useBankSoalOnline";
import { invoke } from "@tauri-apps/api/core";
import { fetch as tauriFetch } from "@tauri-apps/plugin-http";
import { SUMBER_SISWA_CSV } from "~/utils/sumberSiswa";
import { BANK_SOAL_RAW } from "./useBankSoalGugus";
import { parseSoalMarkdown } from "./useBankSoalOnline";

// Paket sekolah: soal per mapel dan jadwal satu kelas di satu sekolah (lihat
// src-tauri/src/paket_sekolah.rs), dibaca langsung dari repo bank soal. Siswanya diambil dari
// Google Sheet data siswa sesuai sekolah dan kelas paket.

export interface PaketSekolahEntry {
	kecamatan: string
	gugus: string
	sekolah: string
	kelas: string
	jenis: string
	folder: string
	siswa: number
	mapel: number
	jadwal: number
	diperbarui: number
}

export interface MapelPaket {
	kode: string
	nama: string
	folder: string
	pg: number
	esai: number
	gambar: number
}

export interface NilaiEsai {
	min: number
	max: number
	awal: number
}

export interface JadwalPaket {
	mapelKode: string
	mapelNama: string
	title: string
	duration: number
	scheduledAt: number | null
	windowEnd: number | null
	token: string
	randomizePg: boolean
	randomizeEssay: boolean
	randomizeOptions: boolean
	requirePin: boolean
	pgWeight: number
	nilaiEsai: NilaiEsai | null
}

export interface SiswaPaket {
	nisn: string
	name: string
	class: string | null
	rombel: string | null
}

export interface PaketSekolahInfo {
	versi: number
	kecamatan: string
	gugus: string
	sekolah: string
	kelas: string
	jenis: string
	diperbarui: number
	mapel: MapelPaket[]
	jumlahSiswa: number
	jadwal: JadwalPaket[]
}

export interface PaketTerbuka {
	entry: PaketSekolahEntry
	info: PaketSekolahInfo
	siswa: SiswaPaket[]
}

export interface HasilTarik {
	siswa: number
	soal: number
	jadwalBaru: number
	jadwalDiperbarui: number
	peringatan: string[]
}

const encodePath = (path: string) => path.split("/").map(encodeURIComponent).join("/");
const fresh = (url: string) => `${url}?t=${Date.now()}`;
const fileUrl = (folder: string, path: string) => `${BANK_SOAL_RAW}/${encodePath(`${folder}/${path}`)}`;

const ambilTeks = async (url: string, apa: string) => {
	const response = await tauriFetch(fresh(url));
	if (!response.ok) throw new Error(`${apa} tidak ditemukan (status ${response.status}). Minta admin mempublikasikan ulang paketnya.`);
	return response.text();
};

// Soal per mapel dari paket sekolah di satu gugus, sebagai paket bank soal biasa, supaya bisa ditarik
// satu per satu lewat Tarik Soal Online. Isi soal sama untuk semua sekolah di gugus itu, jadi setiap
// kelas + jenis + mapel cukup diambil dari paket sekolah yang paling baru.
export const paketSoalDariPaketSekolah = async (katalog: Katalog, kecamatan: string, gugus: string): Promise<PaketEntry[]> => {
	const terbaru = new Map<string, PaketSekolahEntry>();
	for (const e of katalog.paketSekolah ?? []) {
		if (e.kecamatan !== kecamatan || e.gugus !== gugus) continue;
		const kunci = `${e.kelas}|${e.jenis}`;
		const lama = terbaru.get(kunci);
		if (!lama || e.diperbarui > lama.diperbarui) terbaru.set(kunci, e);
	}
	const hasil: PaketEntry[] = [];
	for (const e of terbaru.values()) {
		try {
			const info = JSON.parse(await ambilTeks(fileUrl(e.folder, "paket.json"), "Ringkasan paket")) as PaketSekolahInfo;
			for (const m of info.mapel) {
				hasil.push({ kecamatan, gugus, kelas: e.kelas, mapelKode: m.kode, mapelNama: m.nama, jenis: info.jenis, folder: `${e.folder}/${m.folder}`, pg: m.pg, esai: m.esai, diperbarui: e.diperbarui });
			}
		} catch {
			// Paket sekolah yang tidak terbaca dilewati; paket lain tetap tampil.
		}
	}
	return hasil;
};

export const bukaPaketSekolah = async (entry: PaketSekolahEntry): Promise<PaketTerbuka> => {
	const info = JSON.parse(await ambilTeks(fileUrl(entry.folder, "paket.json"), "Ringkasan paket")) as PaketSekolahInfo;
	info.jadwal ??= [];
	const siswa = await invoke<SiswaPaket[]>("paket_sekolah_lihat_siswa", { csvUrl: SUMBER_SISWA_CSV, sekolah: info.sekolah, kelas: info.kelas });
	return { entry, info, siswa };
};

interface Subject {
	id: number
	name: string
	code: string | null
}

interface ExamRecord {
	id: number
	subject: string
	class: string | null
	jenis: string | null
}

const sama = (a: string | null | undefined, b: string | null | undefined) => (a ?? "").trim().toLowerCase() === (b ?? "").trim().toLowerCase();
const pesan = (e: unknown) => (e instanceof Error ? e.message : String(e));

// Mapel paket dicocokkan ke mapel sekolah lewat kode, lalu nama. Bila tidak ada, dibuat baru.
const mapelSekolah = async (subjects: Subject[], mapel: { kode: string, nama: string }) => {
	const cocok = subjects.find((s) => s.code && sama(s.code, mapel.kode)) ?? subjects.find((s) => sama(s.name, mapel.nama));
	if (cocok) return cocok;
	const kode = sama(mapel.kode, mapel.nama) ? null : mapel.kode;
	const id = await invoke<number>("create_subject", { name: mapel.nama, code: kode });
	const baru = { id, name: mapel.nama, code: kode };
	subjects.push(baru);
	return baru;
};

const simpanSoal = async (row: BankSoalOnlineRow, subjectId: number, kelas: string, jenis: string, gambar: (file?: string) => Promise<string | undefined>) => {
	const [image, optionAImage, optionBImage, optionCImage, optionDImage, optionEImage] = await Promise.all([
		gambar(row.nama_file_gambar || undefined),
		gambar(row.pilihan_a_gambar),
		gambar(row.pilihan_b_gambar),
		gambar(row.pilihan_c_gambar),
		gambar(row.pilihan_d_gambar),
		gambar(row.pilihan_e_gambar)
	]);
	const pg = row.tipe === "pg";
	await invoke("create_question", {
		input: {
			subjectId,
			class: kelas,
			jenis,
			questionText: row.soal,
			questionType: pg ? "multiple_choice" : "essay",
			image,
			score: Number(row.skor) || 1,
			optionA: pg ? row.pilihan_a : "",
			optionB: pg ? row.pilihan_b : "",
			optionC: pg ? (row.pilihan_c || undefined) : undefined,
			optionD: pg ? (row.pilihan_d || undefined) : undefined,
			optionE: pg ? (row.pilihan_e || undefined) : undefined,
			optionAImage,
			optionBImage,
			optionCImage,
			optionDImage,
			optionEImage,
			correctOption: pg ? row.kunci_jawaban.trim().toUpperCase() : ""
		}
	});
};

// Menarik semuanya: kelas, siswa, soal per mapel, lalu jadwal. Penarikan ulang memperbarui data
// yang sama, tidak menggandakan: siswa dicocokkan lewat NISN, soal lama diganti (kecuali yang
// sudah dipakai ujian), dan jadwal dicocokkan lewat mapel, kelas, dan jenis ujian.
export const tarikPaketSekolah = async (paket: PaketTerbuka, langkah: (teks: string, persen: number) => void): Promise<HasilTarik> => {
	const { info, siswa, entry } = paket;
	const kelas = info.kelas.trim();
	const jenis = info.jenis.trim();
	const hasil: HasilTarik = { siswa: 0, soal: 0, jadwalBaru: 0, jadwalDiperbarui: 0, peringatan: [] };
	const totalLangkah = 2 + info.mapel.length + 1;
	let selesai = 0;
	const maju = (teks: string) => langkah(teks, Math.round((selesai++ / totalLangkah) * 100));

	maju(`Menyiapkan Kelas ${kelas}...`);
	const kelasAda = await invoke<string[]>("list_classes");
	if (!kelasAda.some((k) => sama(k, kelas))) await invoke("create_class", { title: kelas, description: null });

	maju(`Menyimpan ${siswa.length} siswa dari Google Sheet...`);
	hasil.siswa = await invoke<number>("paket_sekolah_simpan_siswa", { csvUrl: SUMBER_SISWA_CSV, sekolah: info.sekolah, kelas });

	const subjects = await invoke<Subject[]>("list_subjects");
	const mapelId = new Map<string, Subject>();
	for (const mapel of info.mapel) {
		maju(`Menarik soal ${mapel.nama}...`);
		try {
			const subject = await mapelSekolah(subjects, mapel);
			mapelId.set(mapel.kode, subject);
			try {
				await invoke("create_question_type", { name: jenis, description: null, class: kelas, subjectId: null });
			} catch {
				// Jenis ujian sudah ada.
			}
			const ganti = await invoke<{ dihapus: number, dipakai: number }>("paket_sekolah_siapkan_soal", { subjectId: subject.id, kelas, jenis });
			if (ganti.dipakai > 0) {
				hasil.peringatan.push(`Soal ${mapel.nama} tidak diganti karena ${ganti.dipakai} soalnya sudah dipakai ujian.`);
				continue;
			}
			const rows = parseSoalMarkdown(await ambilTeks(fileUrl(entry.folder, `${mapel.folder}/soal.md`), `Soal ${mapel.nama}`)).rows;
			const cache = new Map<string, Promise<string>>();
			const gambar = (file?: string) => {
				if (!file) return Promise.resolve(undefined);
				if (!cache.has(file)) {
					cache.set(file, (async () => {
						const response = await tauriFetch(fileUrl(entry.folder, `${mapel.folder}/gambar/${file}`));
						if (!response.ok) throw new Error(`Gagal mengunduh gambar ${file}`);
						const saved = await invoke<{ path: string }>("save_question_image_bytes", {
							fileName: file,
							bytes: Array.from(new Uint8Array(await response.arrayBuffer()))
						});
						return saved.path;
					})());
				}
				return cache.get(file)!;
			};
			for (const row of rows.filter((r) => r.valid)) {
				try {
					await simpanSoal(row, subject.id, kelas, jenis, gambar);
					hasil.soal++;
				} catch (e) {
					hasil.peringatan.push(`${mapel.nama} soal ${row.rowNumber}: ${pesan(e)}`);
				}
			}
			const invalid = rows.length - rows.filter((r) => r.valid).length;
			if (invalid) hasil.peringatan.push(`${invalid} soal ${mapel.nama} dilewati karena tidak lengkap.`);
		} catch (e) {
			hasil.peringatan.push(`${mapel.nama}: ${pesan(e)}`);
		}
	}

	maju(`Menyimpan ${info.jadwal.length} jadwal ujian...`);
	const exams = await invoke<ExamRecord[]>("list_exams");
	for (const jadwal of info.jadwal) {
		try {
			const subject = mapelId.get(jadwal.mapelKode) ?? await mapelSekolah(subjects, { kode: jadwal.mapelKode, nama: jadwal.mapelNama });
			if (jadwal.scheduledAt === null || jadwal.windowEnd === null) {
				hasil.peringatan.push(`Jadwal ${jadwal.mapelNama} belum punya tanggal dan jam, jadi dilewati.`);
				continue;
			}
			const payload = {
				subjectId: subject.id,
				class: kelas,
				jenis,
				title: jadwal.title,
				duration: jadwal.duration,
				scheduledAt: jadwal.scheduledAt,
				windowEnd: jadwal.windowEnd,
				token: jadwal.token,
				randomizePg: jadwal.randomizePg,
				randomizeEssay: jadwal.randomizeEssay,
				randomizeOptions: jadwal.randomizeOptions,
				requirePin: jadwal.requirePin,
				pgWeight: jadwal.pgWeight,
				nilaiEsai: jadwal.nilaiEsai
			};
			const ada = exams.find((e) => sama(e.subject, subject.name) && sama(e.class, kelas) && sama(e.jenis, jenis));
			if (ada) {
				await invoke("update_exam", { id: ada.id, ...payload });
				hasil.jadwalDiperbarui++;
			} else {
				await invoke("create_exam", payload);
				hasil.jadwalBaru++;
			}
		} catch (e) {
			hasil.peringatan.push(`Jadwal ${jadwal.mapelNama}: ${pesan(e)}`);
		}
	}

	await invoke("bank_soal_simpan_pilihan", { pilihan: { kecamatan: entry.kecamatan, gugus: entry.gugus } }).catch(() => null);
	langkah("Selesai", 100);
	return hasil;
};

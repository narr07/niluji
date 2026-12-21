// Data contoh untuk mencoba NILUJI di perangkat yang masih kosong (termasuk peninjau Google Play):
// 3 siswa fiktif, 5 soal PG, dan 1 ujian aktif bertoken CONTOH. Semuanya dibuat lewat perintah
// aplikasi yang biasa dan bisa dihapus lagi tanpa menyentuh data lain.

export const TOKEN_CONTOH = "CONTOH";
export const JENIS_CONTOH = "Contoh";
export const SISWA_CONTOH = [
	{ nisn: "0000000001", name: "Siswa Contoh 1" },
	{ nisn: "0000000002", name: "Siswa Contoh 2" },
	{ nisn: "0000000003", name: "Siswa Contoh 3" }
];

const SOAL_CONTOH: { teks: string, opsi: [string, string, string, string], benar: "A" | "B" | "C" | "D" }[] = [
	{ teks: "Berapa hasil 7 + 8?", opsi: ["14", "15", "16", "17"], benar: "B" },
	{ teks: "Berapa hasil 6 × 4?", opsi: ["24", "20", "28", "18"], benar: "A" },
	{ teks: "Bilangan manakah yang paling besar?", opsi: ["0,5", "0,25", "0,75", "0,7"], benar: "C" },
	{ teks: "Berapa hasil 45 : 9?", opsi: ["4", "6", "7", "5"], benar: "D" },
	{ teks: "Sebuah persegi bersisi 5 cm. Berapa kelilingnya?", opsi: ["25 cm", "20 cm", "10 cm", "15 cm"], benar: "B" }
];

type Invoke = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

interface Mapel { id: number, name: string }
interface Ujian { id: number, token: string }

/** Ujian contoh yang sedang ada, atau undefined. */
export const cariUjianContoh = <T extends { token: string }>(ujian: T[]) => ujian.find((u) => u.token === TOKEN_CONTOH);

/** Buat data contoh. Gagal bila sudah ada (token CONTOH dipakai). */
export async function buatDataContoh(invoke: Invoke, sekarang = Math.floor(Date.now() / 1000)) {
	if (cariUjianContoh(await invoke<Ujian[]>("list_exams"))) throw new Error("Data contoh sudah ada.");
	const mapelSemua = await invoke<Mapel[]>("list_subjects");
	const mapel = mapelSemua.find((m) => m.name === "Matematika") ?? mapelSemua[0];
	const kelas = (await invoke<{ title: string }[]>("list_classes_full"))[0]?.title;
	if (!mapel || !kelas) throw new Error("Belum ada mata pelajaran atau kelas.");

	await invoke("create_question_type", { name: JENIS_CONTOH, description: "Data contoh untuk mencoba aplikasi", class: kelas, subjectId: mapel.id });
	for (const s of SOAL_CONTOH) {
		await invoke("create_question", {
			input: {
				subjectId: mapel.id,
				class: kelas,
				jenis: JENIS_CONTOH,
				questionText: s.teks,
				questionType: "multiple_choice",
				image: null,
				score: 1,
				optionA: s.opsi[0],
				optionB: s.opsi[1],
				optionC: s.opsi[2],
				optionD: s.opsi[3],
				optionE: null,
				optionAImage: null,
				optionBImage: null,
				optionCImage: null,
				optionDImage: null,
				optionEImage: null,
				correctOption: s.benar
			}
		});
	}
	for (const s of SISWA_CONTOH) await invoke("create_student", { nisn: s.nisn, name: s.name, class: kelas, rombel: null });
	// Berlaku 30 hari sejak tombol ditekan, jadi tetap aktif kapan pun peninjau membukanya.
	await invoke("create_exam", {
		subjectId: mapel.id,
		class: kelas,
		jenis: JENIS_CONTOH,
		title: "Ujian Contoh",
		duration: 30,
		scheduledAt: sekarang - 60,
		windowEnd: sekarang + 30 * 86400,
		token: TOKEN_CONTOH,
		randomizePg: false,
		randomizeEssay: false,
		randomizeOptions: false,
		requirePin: false,
		pgWeight: 100,
		nilaiEsai: null
	});
}

/** Hapus ujian, hasil, soal, jenis, dan siswa contoh. Data lain tidak disentuh. */
export async function hapusDataContoh(invoke: Invoke) {
	const ujian = cariUjianContoh(await invoke<Ujian[]>("list_exams"));
	if (ujian) {
		const sesi = await invoke<{ sessionId: number, examId: number }[]>("list_exam_sessions");
		for (const s of sesi.filter((x) => x.examId === ujian.id)) await invoke("reset_exam_session", { sessionId: s.sessionId });
		await invoke("delete_exam", { id: ujian.id });
	}
	const soal = await invoke<{ id: number, jenis: string | null }[]>("list_questions");
	for (const q of soal.filter((x) => x.jenis === JENIS_CONTOH)) await invoke("delete_question", { id: q.id });
	const jenis = await invoke<{ id: number, name: string, class: string | null, subjectId: number | null }[]>("list_question_types", { class: null, subjectId: null });
	for (const j of jenis.filter((x) => x.name === JENIS_CONTOH)) {
		await invoke("delete_question_type_scoped", { id: j.id, scope: "all", currentClass: j.class ?? "", currentSubjectId: j.subjectId ?? 0 });
	}
	const nisnContoh = new Set(SISWA_CONTOH.map((s) => s.nisn));
	const siswa = await invoke<{ id: number, nisn: string, name: string }[]>("list_students");
	for (const s of siswa.filter((x) => nisnContoh.has(x.nisn) && x.name.startsWith("Siswa Contoh"))) await invoke("delete_student", { id: s.id });
}

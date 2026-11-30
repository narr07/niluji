// Pilihan Kelas › Mapel › Jenis Ujian yang dipakai Bank Soal dan Hasil Ujian. Pilihan disimpan di
// URL (?kelas=&mapel=&jenis=) supaya tautan dari halaman lain langsung membuka paketnya, dan di
// localStorage supaya menu dibuka lagi tepat di paket terakhir.

interface Pilihan {
	kelas?: string
	pelajaran?: string
	jenis?: string
}

interface Validator {
	kelas: (v: string) => boolean
	pelajaran: (v: string) => boolean
	jenis: (v: string) => boolean
	// Dipakai kalau belum ada pilihan, mis. sekolah yang hanya punya satu kelas.
	defaultKelas?: string
}

const pick = (value: unknown, valid: (v: string) => boolean) => (typeof value === "string" && valid(value) ? value : undefined);

export const pilihanQuery = (p: Pilihan) => ({ kelas: p.kelas, mapel: p.pelajaran, jenis: p.jenis });

export const usePilihanPaket = (storageKey: string) => {
	const route = useRoute();
	const router = useRouter();
	const kelas = ref<string>();
	const pelajaran = ref<string>();
	const jenis = ref<string>();
	const restored = ref(false);

	const readLast = (): Pilihan => {
		try {
			return JSON.parse(localStorage.getItem(storageKey) ?? "{}");
		} catch {
			return {};
		}
	};

	const restore = async (valid: Validator) => {
		const q = route.query;
		const source: { kelas?: unknown, pelajaran?: unknown, jenis?: unknown } = q.kelas ? { kelas: q.kelas, pelajaran: q.mapel, jenis: q.jenis } : readLast();
		kelas.value = pick(source.kelas, valid.kelas) ?? valid.defaultKelas;
		pelajaran.value = pick(source.pelajaran, valid.pelajaran);
		// Daftar jenis bergantung pada kelas + mapel, jadi tunggu daftar itu dihitung ulang dulu.
		await nextTick();
		jenis.value = pick(source.jenis, valid.jenis);
		restored.value = true;
	};

	watch([kelas, pelajaran, jenis], () => {
		if (!restored.value) return;
		const current = { kelas: kelas.value, pelajaran: pelajaran.value, jenis: jenis.value };
		try {
			localStorage.setItem(storageKey, JSON.stringify(current));
		} catch {
			// Abaikan kalau localStorage tidak bisa diakses; pilihan cuma tidak diingat.
		}
		const query = pilihanQuery(current);
		if (query.kelas !== route.query.kelas || query.mapel !== route.query.mapel || query.jenis !== route.query.jenis)
			router.replace({ query: { ...route.query, ...query } });
	});

	const open = (p: { class: string, subject: string, jenis: string }) => {
		kelas.value = p.class;
		pelajaran.value = p.subject;
		jenis.value = p.jenis;
	};

	return { kelas, pelajaran, jenis, restore, open };
};

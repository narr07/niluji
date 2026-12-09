<script lang="ts" setup>
	import type { TableColumn } from "@nuxt/ui";
	import { invoke } from "@tauri-apps/api/core";
	import { createReusableTemplate } from "@vueuse/core";
	import { h, resolveComponent } from "vue";

	// Pantau Langsung: daftar ringkas siswa yang sedang ujian, dan "layar siswa" untuk melihat soal
	// persis seperti yang tampil di perangkat satu siswa (nomor dan pilihan yang sudah diacak).
	// Pencarian soal/jawaban membantu guru saat siswa bertanya "nomor 7 pilihan C maksudnya apa?":
	// guru cukup mengetik sepotong kalimat soal atau pilihan yang dibacakan siswa.

	definePageMeta({
		name: "Pantau Langsung",
		icon: "lucide:monitor",
		top: true,
		order: 3.5,
		description: "Pantau siswa yang sedang ujian dan lihat soal seperti di layar siswa"
	});

	interface Exam {
		id: number
		subject: string
		class: string | null
		scheduledAt: number | null
		windowEnd: number | null
	}
	interface NomorSoal {
		essay: boolean
		nomor: number
		jumlah: number
	}
	interface PesertaLive {
		sessionId: number
		studentName: string
		studentNisn: string
		pgSubmittedAt: number | null
		submittedAt: number | null
		autoSubmitted: boolean
		remainingSeconds: number | null
		extraMinutes: number
		leaveCount: number
		awaySince: number | null
		lastSeenAt: number | null
		deviceLocked: boolean
		answered: number
		doubtful: number
		total: number
		sedangDibuka: NomorSoal | null
	}
	interface PantauUjian {
		examId: number
		subject: string
		class: string | null
		now: number
		peserta: PesertaLive[]
		belumMasuk: { nisn: string, name: string, rombel: string | null }[]
	}
	interface OptionView {
		key: string
		text: string
		image: string | null
	}
	interface SoalLayar {
		questionId: number
		essay: boolean
		nomor: number
		questionText: string
		image: string | null
		options: OptionView[]
		jawaban: string | null
		ragu: boolean
		kunci: string | null
	}
	interface LayarSiswa {
		sessionId: number
		studentName: string
		studentNisn: string
		pgSubmittedAt: number | null
		submittedAt: number | null
		currentQuestionId: number | null
		soal: SoalLayar[]
	}

	const POLL_MS = 3000;
	const route = useRoute();
	const router = useRouter();
	const toast = useToast();

	const exams = ref<Exam[]>([]);
	const examId = ref<number | undefined>(undefined);
	const data = ref<PantauUjian | null>(null);
	const errorText = ref("");
	const cariSiswa = ref("");
	const filter = ref<"semua" | "perhatian" | "mengerjakan" | "selesai">("semua");

	// Hitung mundur sisa waktu di antara dua pengambilan data.
	const diambilPada = ref(Date.now());
	const detik = ref(Date.now());

	const nowSec = () => Math.floor(Date.now() / 1000);
	const sedangBerlangsung = (e: Exam) => {
		const now = nowSec();
		return (e.scheduledAt === null || now >= e.scheduledAt) && (e.windowEnd === null || now <= e.windowEnd);
	};
	const examItems = computed(() =>
		[...exams.value]
			.sort((a, b) => Number(sedangBerlangsung(b)) - Number(sedangBerlangsung(a)) || (a.scheduledAt ?? 0) - (b.scheduledAt ?? 0))
			.map((e) => ({
				label: `${e.subject}${e.class ? ` · Kelas ${e.class}` : ""}${sedangBerlangsung(e) ? " · berlangsung" : ""}`,
				value: e.id
			}))
	);

	const loadExams = async () => {
		exams.value = await invoke<Exam[]>("list_exams");
		const dariLink = Number(route.query.ujian);
		if (dariLink && exams.value.some((e) => e.id === dariLink)) examId.value = dariLink;
		else examId.value = (exams.value.find(sedangBerlangsung) ?? exams.value[0])?.id;
	};

	let memuat = false;
	const refresh = async () => {
		if (!examId.value || memuat) return;
		memuat = true;
		try {
			data.value = await invoke<PantauUjian>("pantau_ujian", { examId: examId.value });
			diambilPada.value = Date.now();
			errorText.value = "";
		} catch (e) {
			errorText.value = e instanceof Error ? e.message : String(e);
		} finally {
			memuat = false;
		}
	};

	// ---------- Status siswa ----------

	type Status = "selesai" | "di-luar" | "terputus" | "mengerjakan";
	const STATUS: Record<Status, { label: string, color: "success" | "warning" | "error" | "primary", icon: string }> = {
		"mengerjakan": { label: "Mengerjakan", color: "primary", icon: "i-lucide-pencil" },
		"di-luar": { label: "Di luar halaman", color: "warning", icon: "i-lucide-eye-off" },
		"terputus": { label: "Terputus", color: "error", icon: "i-lucide-wifi-off" },
		"selesai": { label: "Selesai", color: "success", icon: "i-lucide-check-circle-2" }
	};
	const kehadiran = (p: PesertaLive) => statusKehadiran({ ...p, now: data.value?.now });
	const statusOf = (p: PesertaLive): Status => {
		if (p.submittedAt) return "selesai";
		const icon = kehadiran(p)?.icon;
		if (icon === "i-lucide-eye-off") return "di-luar";
		if (icon === "i-lucide-wifi-off") return "terputus";
		return "mengerjakan";
	};

	const sisaDetik = (p: PesertaLive) =>
		p.remainingSeconds === null ? null : Math.max(0, p.remainingSeconds - Math.floor((detik.value - diambilPada.value) / 1000));
	const formatSisa = (s: number) => {
		const j = Math.floor(s / 3600);
		const m = Math.floor((s % 3600) / 60);
		const d = s % 60;
		return `${j ? `${j}:` : ""}${String(m).padStart(j ? 2 : 1, "0")}:${String(d).padStart(2, "0")}`;
	};
	const labelNomor = (n: NomorSoal) => `${n.essay ? "Esai" : "PG"} ${n.nomor}/${n.jumlah}`;

	const ringkasan = computed(() => {
		const r: Record<Status, number> = { "mengerjakan": 0, "di-luar": 0, "terputus": 0, "selesai": 0 };
		for (const p of data.value?.peserta ?? []) r[statusOf(p)]++;
		return r;
	});
	const filterItems = computed(() => [
		{ label: `Semua siswa (${data.value?.peserta.length ?? 0})`, value: "semua" },
		{ label: `Perlu perhatian (${ringkasan.value["di-luar"] + ringkasan.value.terputus})`, value: "perhatian" },
		{ label: `Masih mengerjakan (${(data.value?.peserta.length ?? 0) - ringkasan.value.selesai})`, value: "mengerjakan" },
		{ label: `Selesai (${ringkasan.value.selesai})`, value: "selesai" }
	]);
	const pesertaTampil = computed(() => {
		const q = cariSiswa.value.trim().toLowerCase();
		return (data.value?.peserta ?? []).filter((p) => {
			if (q && !p.studentName.toLowerCase().includes(q) && !p.studentNisn.includes(q)) return false;
			const s = statusOf(p);
			if (filter.value === "perhatian") return s === "di-luar" || s === "terputus";
			if (filter.value === "mengerjakan") return s !== "selesai";
			if (filter.value === "selesai") return s === "selesai";
			return true;
		});
	});

	// ---------- Tindakan pengawas (sama dengan di Hasil Ujian) ----------

	const showError = (title: string, error: unknown) =>
		toast.add({ title, description: error instanceof Error ? error.message : String(error), icon: "lucide:x", color: "error" });
	const tambahWaktu = async (p: PesertaLive) => {
		try {
			const total = await invoke<number>("add_exam_session_time", { sessionId: p.sessionId, minutes: 10 });
			toast.add({ title: "Waktu ditambahkan", description: `${p.studentName} mendapat +10 menit (total +${total} menit).`, icon: "lucide:clock-plus", color: "info" });
			await refresh();
		} catch (e) {
			showError("Gagal menambah waktu", e);
		}
	};
	const bukaKunciPerangkat = async (p: PesertaLive) => {
		try {
			await invoke("unlock_exam_session_device", { sessionId: p.sessionId });
			toast.add({ title: "Perangkat dibuka", description: `${p.studentName} bisa melanjutkan dari perangkat lain.`, icon: "lucide:smartphone", color: "success" });
			await refresh();
		} catch (e) {
			showError("Gagal membuka kunci perangkat", e);
		}
	};
	const paksaKumpulkan = async (p: PesertaLive) => {
		const ok = await confirmDelete({
			title: `Paksa kumpulkan ujian ${p.studentName}?`,
			description: "Sesi siswa ini langsung dikunci dan dinilai sesuai jawaban yang sudah masuk.",
			confirmLabel: "Paksa Selesai"
		});
		if (!ok) return;
		try {
			await invoke("force_submit_exam_session", { sessionId: p.sessionId });
			toast.add({ title: "Ujian dikumpulkan", description: `Ujian ${p.studentName} diselesaikan oleh pengawas.`, icon: "lucide:check-circle", color: "success" });
			await refresh();
		} catch (e) {
			showError("Gagal mengumpulkan", e);
		}
	};
	// Siswa yang minta mengulang (mis. tadi asal menjawab): sesinya dihapus, lalu ia masuk lagi
	// memakai token dan mendapat soal, acakan, dan waktu penuh yang baru. Backup dibuat lebih dulu.
	const resetUlang = async (p: PesertaLive) => {
		const ok = await confirmDelete({
			title: `Reset ujian ${p.studentName}?`,
			description: `Semua jawaban ${p.studentName} (${p.answered} terjawab) dihapus. Siswa lalu masuk lagi dengan token yang sama dan mengerjakan dari awal dengan waktu penuh. Salinan database dibuat otomatis sebelum reset.`,
			confirmLabel: "Reset"
		});
		if (!ok) return;
		try {
			await invoke("reset_exam_session", { sessionId: p.sessionId });
			if (sesiDipilih.value === p.sessionId) {
				sesiDipilih.value = null;
				layar.value = null;
			}
			toast.add({ title: "Ujian direset", description: `${p.studentName} bisa masuk lagi memakai token ujian ini dan mengerjakan dari awal.`, icon: "lucide:rotate-ccw", color: "success" });
			await refresh();
		} catch (e) {
			showError("Reset gagal", e);
		}
	};

	// ---------- Layar siswa ----------

	const sesiDipilih = ref<number | null>(null);
	const layar = ref<LayarSiswa | null>(null);
	const layarError = ref("");
	const soalDilihat = ref<number | null>(null);
	// Bila aktif, tampilan ikut pindah ke soal yang sedang dibuka siswa.
	const ikutiSiswa = ref(true);
	const tampilkanKunci = ref(false);
	const cariSoal = ref("");
	const gambar = ref<Record<string, string>>({});

	const muatGambar = async (path: string | null) => {
		if (!path || gambar.value[path]) return;
		try {
			gambar.value = { ...gambar.value, [path]: await invoke<string>("load_image_data_url", { path }) };
		} catch {
			// Gambar yang hilang cukup tidak ditampilkan.
		}
	};

	const muatLayar = async () => {
		const id = sesiDipilih.value;
		if (!id) return;
		try {
			const l = await invoke<LayarSiswa>("pantau_layar_siswa", { sessionId: id });
			if (sesiDipilih.value !== id) return;
			layar.value = l;
			layarError.value = "";
			const soalSiswa = l.currentQuestionId ?? l.soal.find((s) => s.essay === !!l.pgSubmittedAt)?.questionId ?? l.soal[0]?.questionId ?? null;
			if (ikutiSiswa.value || soalDilihat.value === null) soalDilihat.value = soalSiswa;
		} catch (e) {
			layarError.value = e instanceof Error ? e.message : String(e);
		}
	};

	const pilihSiswa = (sessionId: number) => {
		if (sesiDipilih.value === sessionId) return;
		sesiDipilih.value = sessionId;
		layar.value = null;
		soalDilihat.value = null;
		ikutiSiswa.value = true;
		cariSoal.value = "";
		void muatLayar();
	};

	const soalAktif = computed(() => layar.value?.soal.find((s) => s.questionId === soalDilihat.value) ?? null);
	watch(soalAktif, (s) => {
		if (!s) return;
		void muatGambar(s.image);
		for (const o of s.options) void muatGambar(o.image);
	});
	const jumlahSejenis = (essay: boolean) => layar.value?.soal.filter((s) => s.essay === essay).length ?? 0;
	const bagianSoal = computed(() => {
		const soal = layar.value?.soal ?? [];
		return [
			{ label: "PG", soal: soal.filter((s) => !s.essay) },
			{ label: "Esai", soal: soal.filter((s) => s.essay) }
		].filter((b) => b.soal.length);
	});
	const lihatSoal = (id: number) => {
		soalDilihat.value = id;
		ikutiSiswa.value = id === layar.value?.currentQuestionId;
	};
	const ikuti = () => {
		ikutiSiswa.value = true;
		soalDilihat.value = layar.value?.currentQuestionId ?? soalDilihat.value;
	};
	const geser = (arah: -1 | 1) => {
		const soal = layar.value?.soal ?? [];
		const i = soal.findIndex((s) => s.questionId === soalDilihat.value);
		const next = soal[i + arah];
		if (next) lihatSoal(next.questionId);
	};
	const huruf = (idx: number) => String.fromCharCode(65 + idx);

	// Pencarian di semua soal siswa ini: teks soal dan teks pilihan.
	const rapikan = (t: string) => stripSoalMarkdown(t).replace(/\s+/g, " ").trim();
	const potongan = (teks: string, kata: string) => {
		const polos = rapikan(teks);
		const i = polos.toLowerCase().indexOf(kata);
		const mulai = Math.max(0, i - 35);
		const akhir = i + kata.length;
		return {
			awal: `${mulai > 0 ? "…" : ""}${polos.slice(mulai, i)}`,
			cocok: polos.slice(i, akhir),
			akhir: `${polos.slice(akhir, akhir + 45)}${akhir + 45 < polos.length ? "…" : ""}`
		};
	};
	const hasilCari = computed(() => {
		const kata = cariSoal.value.toLowerCase().replace(/\s+/g, " ").trim();
		if (kata.length < 2 || !layar.value) return [];
		const hasil: { questionId: number, label: string, tempat: string, teks: ReturnType<typeof potongan> }[] = [];
		for (const s of layar.value.soal) {
			const label = `${s.essay ? "Esai" : "PG"} no. ${s.nomor}`;
			if (rapikan(s.questionText).toLowerCase().includes(kata)) hasil.push({ questionId: s.questionId, label, tempat: "di soal", teks: potongan(s.questionText, kata) });
			s.options.forEach((o, idx) => {
				if (rapikan(o.text).toLowerCase().includes(kata)) hasil.push({ questionId: s.questionId, label, tempat: `pilihan ${huruf(idx)}`, teks: potongan(o.text, kata) });
			});
		}
		return hasil.slice(0, 30);
	});
	const pilihHasil = (questionId: number) => {
		lihatSoal(questionId);
		cariSoal.value = "";
	};

	const pesertaDipilih = computed(() => data.value?.peserta.find((p) => p.sessionId === sesiDipilih.value) ?? null);

	// ---------- Tabel siswa ----------

	type WarnaAksi = "info" | "warning" | "success" | "error";
	// Satu daftar aksi untuk baris tabel (layar lebar) dan menu kartu (HP).
	const aksiPeserta = (p: PesertaLive): { label: string, icon: string, color: WarnaAksi, onSelect: () => void }[] => [
		...(!p.submittedAt || p.autoSubmitted
			? [{ label: p.autoSubmitted ? "Buka lagi dengan tambahan 10 menit" : "Tambah waktu +10 menit", icon: "i-lucide-clock-plus", color: "info" as const, onSelect: () => tambahWaktu(p) }]
			: []),
		...(!p.submittedAt && p.deviceLocked
			? [{ label: "Buka kunci perangkat (pindah HP/PC)", icon: "i-lucide-smartphone", color: "warning" as const, onSelect: () => bukaKunciPerangkat(p) }]
			: []),
		...(!p.submittedAt
			? [{ label: "Paksa selesai & kumpulkan", icon: "i-lucide-check-square", color: "success" as const, onSelect: () => paksaKumpulkan(p) }]
			: []),
		{ label: "Reset: hapus jawaban, siswa mengerjakan ulang dari awal", icon: "i-lucide-rotate-ccw", color: "error", onSelect: () => resetUlang(p) }
	];

	// HP tegak: siswa tampil sebagai kartu, dan layar siswa dibuka di panel geser.
	const sempit = useLayarSempit();
	const [DefineIsiLayar, IsiLayar] = createReusableTemplate();
	const layarHpTerbuka = computed({
		get: () => sempit.value && sesiDipilih.value !== null,
		set: (buka: boolean) => {
			if (buka) return;
			sesiDipilih.value = null;
			layar.value = null;
		}
	});
	const teksDibuka = (p: PesertaLive) => p.sedangDibuka ? labelNomor(p.sedangDibuka) : p.pgSubmittedAt ? "Esai" : "-";

	const UBadge = resolveComponent("UBadge");
	const UButton = resolveComponent("UButton");
	const UTooltip = resolveComponent("UTooltip");

	const columns: TableColumn<PesertaLive>[] = [
		{
			accessorKey: "studentName",
			header: "Siswa",
			cell: ({ row }) =>
				h("div", { class: "min-w-0" }, [
					h("p", { class: ["font-medium truncate max-w-48", row.original.sessionId === sesiDipilih.value ? "text-primary" : "text-highlighted"] }, row.original.studentName),
					h("p", { class: "text-xs text-dimmed font-mono" }, row.original.studentNisn)
				])
		},
		{
			id: "status",
			header: "Status",
			cell: ({ row }) => {
				const p = row.original;
				const s = STATUS[statusOf(p)];
				const teks = kehadiran(p)?.text ?? s.label;
				return h("div", { class: "flex flex-wrap items-center gap-1" }, [
					h(UBadge, { color: s.color, variant: s.color === "primary" || s.color === "success" ? "subtle" : "solid", size: "sm", icon: s.icon }, () => teks),
					p.leaveCount
						? h(UBadge, { color: "warning", variant: "outline", size: "sm", icon: "i-lucide-log-out", title: "Berapa kali keluar halaman ujian" }, () => `${p.leaveCount}×`)
						: null
				]);
			}
		},
		{
			id: "dibuka",
			header: "Sedang dibuka",
			cell: ({ row }) => {
				const p = row.original;
				if (p.submittedAt) return h("span", { class: "text-dimmed" }, "-");
				return h("span", { class: "font-mono text-sm" }, teksDibuka(p));
			}
		},
		{
			id: "terjawab",
			header: "Terjawab",
			cell: ({ row }) => {
				const p = row.original;
				return h("span", { class: "tabular-nums text-sm whitespace-nowrap" }, [
					`${p.answered}/${p.total}`,
					p.doubtful ? h("span", { class: "text-warning ms-1", title: "Ditandai ragu-ragu" }, `(${p.doubtful} ragu)`) : null
				]);
			}
		},
		{
			id: "sisa",
			header: "Sisa",
			cell: ({ row }) => {
				const p = row.original;
				const s = sisaDetik(p);
				if (s === null) return h("span", { class: "text-xs text-muted" }, p.autoSubmitted ? "otomatis" : "selesai");
				return h("span", { class: ["font-mono tabular-nums text-sm", s <= 300 ? "text-error font-semibold" : ""] }, formatSisa(s));
			}
		},
		{
			id: "aksi",
			header: "",
			cell: ({ row }) =>
				h("div", { class: "flex justify-end gap-0.5" }, aksiPeserta(row.original).map((a) =>
					h(UTooltip, { text: a.label }, () =>
						h(UButton, {
							size: "xs",
							variant: "ghost",
							color: a.color,
							icon: a.icon,
							onClick: (e: Event) => {
								// Tombol di dalam baris: jangan ikut memilih siswa.
								e.stopPropagation();
								a.onSelect();
							}
						}))))
		}
	];

	// ---------- Siklus ----------

	watch(examId, (id) => {
		data.value = null;
		sesiDipilih.value = null;
		layar.value = null;
		if (id) void router.replace({ query: { ...route.query, ujian: String(id) } });
		void refresh();
	});

	// Pantau Langsung diperbarui tiap 3 detik (5 detik di Mode Ringan) selama aplikasi terlihat.
	const pembaruan = usePolling(() => Promise.all([refresh(), muatLayar()]), POLL_MS, { ringanMs: 5000, segera: false, otomatis: false });
	let tick: ReturnType<typeof setInterval> | undefined;
	onMounted(async () => {
		try {
			await loadExams();
		} catch (e) {
			errorText.value = e instanceof Error ? e.message : String(e);
		}
		pembaruan.mulai();
		tick = setInterval(() => (detik.value = Date.now()), 1000);
	});
	onUnmounted(() => clearInterval(tick));
</script>

<template>
	<UDashboardPanel id="pantau">
		<template #header>
			<UDashboardNavbar title="Pantau Langsung">
				<template #leading>
					<UDashboardSidebarCollapse />
				</template>
				<template #right>
					<USelect
						v-model="examId"
						:items="examItems"
						placeholder="Pilih ujian"
						icon="lucide:calendar-clock"
						class="w-40 sm:w-72" />
					<UButton
						v-if="examId"
						:to="{ path: '/tayang', query: { ujian: String(examId) } }"
						icon="i-lucide-presentation"
						color="neutral"
						variant="soft"
						aria-label="Mode Tayang">
						<span class="hidden sm:inline">Mode Tayang</span>
					</UButton>
				</template>
			</UDashboardNavbar>

			<UDashboardToolbar v-if="data">
				<template #left>
					<div class="flex flex-wrap items-center gap-2 text-sm">
						<UBadge color="primary" variant="subtle" :icon="STATUS.mengerjakan.icon">
							{{ ringkasan.mengerjakan }} mengerjakan
						</UBadge>
						<UBadge
							v-if="ringkasan['di-luar']"
							color="warning"
							variant="solid"
							:icon="STATUS['di-luar'].icon">
							{{ ringkasan['di-luar'] }} di luar halaman
						</UBadge>
						<UBadge
							v-if="ringkasan.terputus"
							color="error"
							variant="solid"
							:icon="STATUS.terputus.icon">
							{{ ringkasan.terputus }} terputus
						</UBadge>
						<UBadge color="success" variant="subtle" :icon="STATUS.selesai.icon">
							{{ ringkasan.selesai }} selesai
						</UBadge>
						<UPopover v-if="data.class" mode="hover">
							<UBadge color="neutral" variant="outline" icon="i-lucide-user-x">
								{{ data.belumMasuk.length }} belum masuk
							</UBadge>
							<template #content>
								<div class="p-3 max-w-sm text-sm space-y-1">
									<p class="font-medium text-highlighted">
										Siswa Kelas {{ data.class }} yang belum masuk
									</p>
									<p class="text-muted">
										{{ data.belumMasuk.length ? data.belumMasuk.map((s) => s.name).join(", ") : "Semua siswa sudah masuk." }}
									</p>
								</div>
							</template>
						</UPopover>
					</div>
				</template>
				<template #right>
					<USelect v-model="filter" :items="filterItems" class="w-52" />
					<UInput
						v-model="cariSiswa"
						icon="lucide:search"
						placeholder="Cari siswa"
						class="w-44" />
				</template>
			</UDashboardToolbar>
		</template>

		<template #body>
			<DefineIsiLayar>
				<UEmpty
					v-if="!sesiDipilih"
					icon="lucide:mouse-pointer-click"
					title="Klik nama siswa di daftar"
					description="Soal tampil persis seperti di layar siswa itu: nomor dan urutan pilihannya sudah sesuai acakan siswa."
					variant="naked" />
				<UAlert
					v-else-if="layarError"
					color="error"
					variant="subtle"
					icon="lucide:alert-circle"
					:title="layarError" />
				<USkeleton v-else-if="!layar" class="h-64 w-full" />

				<template v-else>
					<UInput
						v-model="cariSoal"
						icon="lucide:search"
						placeholder="Cari kata di soal atau pilihan jawaban"
						class="w-full">
						<template v-if="cariSoal" #trailing>
							<UButton
								color="neutral"
								variant="link"
								size="sm"
								icon="lucide:x"
								aria-label="Hapus pencarian"
								@click="cariSoal = ''" />
						</template>
					</UInput>

					<div v-if="cariSoal.trim().length >= 2" class="rounded-md border border-default divide-y divide-default max-h-56 overflow-y-auto">
						<p v-if="!hasilCari.length" class="p-3 text-sm text-muted">
							Tidak ada soal atau pilihan yang memuat kata itu.
						</p>
						<UButton
							v-for="(r, i) in hasilCari"
							:key="i"
							color="neutral"
							variant="ghost"
							class="w-full rounded-none justify-start text-left items-start"
							@click="pilihHasil(r.questionId)">
							<div class="min-w-0 text-sm">
								<p class="font-semibold text-highlighted">
									{{ r.label }} <span class="font-normal text-muted">· {{ r.tempat }}</span>
								</p>
								<p class="text-muted truncate">
									{{ r.teks.awal }}<mark class="bg-warning/30 text-highlighted rounded-sm">{{ r.teks.cocok }}</mark>{{ r.teks.akhir }}
								</p>
							</div>
						</UButton>
					</div>

					<div class="flex flex-wrap items-center gap-1">
						<UBadge
							v-if="pesertaDipilih"
							:color="STATUS[statusOf(pesertaDipilih)].color"
							variant="subtle"
							:icon="STATUS[statusOf(pesertaDipilih)].icon">
							{{ kehadiran(pesertaDipilih)?.text ?? STATUS[statusOf(pesertaDipilih)].label }}
						</UBadge>
						<template v-if="layar.currentQuestionId && !layar.submittedAt">
							<UBadge
								v-if="ikutiSiswa"
								color="info"
								variant="outline"
								icon="i-lucide-locate-fixed">
								Mengikuti soal yang dibuka siswa
							</UBadge>
							<UButton
								v-else
								size="xs"
								variant="soft"
								icon="lucide:locate-fixed"
								@click="ikuti">
								Ikuti soal yang dibuka siswa
							</UButton>
						</template>
					</div>

					<!-- Panel nomor seperti di layar siswa. Tombol nomor ini sengaja elemen biasa:
					     Nuxt UI tidak punya komponen grid nomor yang sepadat ini. -->
					<div v-for="b in bagianSoal" :key="b.label" class="flex items-start gap-2">
						<span class="text-xs text-dimmed w-7 pt-1.5 shrink-0">{{ b.label }}</span>
						<div class="flex flex-wrap gap-1">
							<button
								v-for="s in b.soal"
								:key="s.questionId"
								type="button"
								:title="`${b.label} no. ${s.nomor}${s.jawaban ? ' · sudah dijawab' : ''}${s.ragu ? ' · ragu-ragu' : ''}${s.questionId === layar.currentQuestionId ? ' · sedang dibuka siswa' : ''}`"
								class="size-7 rounded text-xs font-medium tabular-nums"
								:class="[
									s.ragu ? 'bg-warning text-inverted' : s.jawaban ? 'bg-primary text-inverted' : 'bg-elevated text-muted border border-default',
									s.questionId === soalDilihat ? 'ring-2 ring-offset-1 ring-offset-default ring-inverted' : '',
									s.questionId === layar.currentQuestionId && !layar.submittedAt ? 'outline-2 outline-dashed outline-info outline-offset-2' : ''
								]"
								@click="lihatSoal(s.questionId)">
								{{ s.nomor }}
							</button>
						</div>
					</div>

					<UCard v-if="soalAktif" variant="subtle">
						<template #header>
							<div class="flex items-center justify-between gap-2 mb-2">
								<span class="text-sm font-semibold text-highlighted">
									Soal {{ soalAktif.essay ? "Esai" : "PG" }} no. {{ soalAktif.nomor }} dari {{ jumlahSejenis(soalAktif.essay) }}
								</span>
								<div class="flex items-center gap-1">
									<UBadge
										v-if="soalAktif.ragu"
										color="warning"
										variant="subtle"
										size="sm"
										icon="i-lucide-flag">
										Ragu-ragu
									</UBadge>
									<UButton
										size="xs"
										color="neutral"
										variant="ghost"
										icon="lucide:chevron-left"
										aria-label="Soal sebelumnya"
										@click="geser(-1)" />
									<UButton
										size="xs"
										color="neutral"
										variant="ghost"
										icon="lucide:chevron-right"
										aria-label="Soal berikutnya"
										@click="geser(1)" />
								</div>
							</div>
							<!-- eslint-disable-next-line vue/no-v-html -->
							<div class="text-sm" v-html="renderSoalMarkdown(soalAktif.questionText, soalAktif.image ? gambar[soalAktif.image] : undefined)" />
						</template>
						<img
							v-if="soalAktif.image && gambar[soalAktif.image] && !hasSoalImagePlaceholder(soalAktif.questionText)"
							:src="gambar[soalAktif.image]"
							class="max-w-full rounded-md mb-3"
							alt="">

						<UTextarea
							v-if="soalAktif.essay"
							:model-value="soalAktif.jawaban ?? ''"
							:rows="4"
							placeholder="Siswa belum menulis jawaban."
							disabled
							class="w-full" />
						<div v-else class="space-y-1.5">
							<div
								v-for="(opt, idx) in soalAktif.options"
								:key="opt.key"
								class="flex items-center justify-between gap-2 p-2 rounded-md border text-sm"
								:class="opt.key === soalAktif.jawaban ? 'border-primary bg-primary/10' : 'border-default'">
								<div class="flex items-center gap-2 min-w-0">
									<span class="font-semibold w-4 shrink-0">{{ huruf(idx) }}.</span>
									<span>{{ opt.text }}</span>
									<img
										v-if="opt.image && gambar[opt.image]"
										:src="gambar[opt.image]"
										class="h-10 rounded border border-default"
										alt="">
								</div>
								<div class="flex gap-1 shrink-0">
									<UBadge v-if="opt.key === soalAktif.jawaban" color="primary" size="xs">
										Jawaban siswa
									</UBadge>
									<UBadge
										v-if="tampilkanKunci && opt.key === soalAktif.kunci"
										color="success"
										variant="subtle"
										size="xs">
										Kunci
									</UBadge>
								</div>
							</div>
						</div>
					</UCard>
					<p class="text-xs text-muted">
						Nomor dan huruf pilihan di sini sama dengan yang dilihat siswa ini. Kotak bergaris putus-putus adalah soal yang sedang dibuka siswa. Tampilan ini hanya untuk dilihat, tidak mengubah jawaban.
					</p>
				</template>
			</DefineIsiLayar>

			<UAlert
				v-if="errorText"
				color="error"
				variant="subtle"
				icon="lucide:alert-circle"
				:title="errorText"
				class="mb-4" />

			<UEmpty
				v-if="!exams.length"
				icon="lucide:calendar-x"
				title="Belum ada ujian"
				description="Buat jadwal ujian dulu di Kelola Ujian, lalu pantau siswanya di sini."
				:actions="[{ label: 'Kelola Ujian', icon: 'lucide:calendar-plus', to: '/ujian' }]" />

			<div v-else-if="data && sempit" class="flex flex-col gap-2">
				<div v-if="!pesertaTampil.length" class="flex flex-col items-center gap-2 py-10 text-muted">
					<UIcon name="i-lucide-users" class="size-6" />
					<span>{{ data.peserta.length ? "Tidak ada siswa yang cocok." : "Belum ada siswa yang masuk ujian ini." }}</span>
				</div>
				<UCard v-for="p in pesertaTampil" :key="p.sessionId" :ui="{ body: 'flex flex-col gap-2 p-3 sm:p-3' }">
					<div class="flex items-start gap-2">
						<div class="min-w-0 flex-1">
							<p class="truncate font-medium text-highlighted">
								{{ p.studentName }}
							</p>
							<p class="font-mono text-xs text-dimmed">
								{{ p.studentNisn }}
							</p>
						</div>
						<div class="shrink-0 text-right">
							<p
								v-if="sisaDetik(p) !== null"
								class="font-mono text-sm tabular-nums"
								:class="(sisaDetik(p) ?? 0) <= 300 ? 'font-semibold text-error' : 'text-default'">
								{{ formatSisa(sisaDetik(p) ?? 0) }}
							</p>
							<p v-else class="text-xs text-muted">
								{{ p.autoSubmitted ? "otomatis" : "selesai" }}
							</p>
						</div>
					</div>
					<div class="flex flex-wrap items-center gap-1">
						<UBadge
							:color="STATUS[statusOf(p)].color"
							:variant="STATUS[statusOf(p)].color === 'primary' || STATUS[statusOf(p)].color === 'success' ? 'subtle' : 'solid'"
							size="sm"
							:icon="STATUS[statusOf(p)].icon">
							{{ kehadiran(p)?.text ?? STATUS[statusOf(p)].label }}
						</UBadge>
						<UBadge
							v-if="p.leaveCount"
							color="warning"
							variant="outline"
							size="sm"
							icon="i-lucide-log-out">
							Keluar {{ p.leaveCount }}×
						</UBadge>
					</div>
					<div class="flex items-center gap-2">
						<p class="flex-1 text-xs text-muted tabular-nums">
							{{ p.answered }}/{{ p.total }} terjawab<span v-if="p.doubtful" class="text-warning"> · {{ p.doubtful }} ragu</span>
							<template v-if="!p.submittedAt">
								· buka {{ teksDibuka(p) }}
							</template>
						</p>
						<UButton
							size="sm"
							variant="soft"
							color="neutral"
							icon="lucide:monitor"
							@click="pilihSiswa(p.sessionId)">
							Layar
						</UButton>
						<UDropdownMenu :items="[aksiPeserta(p)]" :content="{ align: 'end' }">
							<UButton
								size="sm"
								variant="ghost"
								color="neutral"
								icon="i-lucide-ellipsis-vertical"
								aria-label="Aksi lainnya" />
						</UDropdownMenu>
					</div>
				</UCard>

				<USlideover v-model:open="layarHpTerbuka" :title="layar ? `Layar ${layar.studentName}` : 'Layar siswa'">
					<template #body>
						<div class="space-y-3">
							<USwitch
								v-if="layar"
								v-model="tampilkanKunci"
								label="Tampilkan kunci"
								size="sm" />
							<IsiLayar />
						</div>
					</template>
				</USlideover>
			</div>

			<div v-else-if="data" class="grid gap-4 xl:grid-cols-5 items-start">
				<!-- Daftar siswa: klik baris untuk melihat layarnya. -->
				<UCard class="xl:col-span-3" :ui="{ body: 'p-0 sm:p-0' }">
					<UTable
						:data="pesertaTampil"
						:columns="columns"
						:ui="{ tr: 'cursor-pointer' }"
						@select="(_e: Event, row: { original: PesertaLive }) => pilihSiswa(row.original.sessionId)">
						<template #empty>
							<div class="flex flex-col items-center gap-2 py-10 text-muted">
								<UIcon name="i-lucide-users" class="size-6" />
								<span>{{ data.peserta.length ? "Tidak ada siswa yang cocok." : "Belum ada siswa yang masuk ujian ini." }}</span>
							</div>
						</template>
					</UTable>
				</UCard>

				<!-- Layar siswa: tetap di tempat (sticky) saat tabel di kiri digulir; isinya bisa digulir sendiri
				     bila lebih tinggi dari layar. -->
				<UCard class="xl:col-span-2 xl:sticky xl:top-0 xl:max-h-[calc(100vh-9rem)] xl:overflow-y-auto" :ui="{ body: 'space-y-3' }">
					<template #header>
						<div class="flex items-center justify-between gap-2">
							<div class="flex items-center gap-2 min-w-0">
								<UIcon name="lucide:monitor" class="size-4 text-primary shrink-0" />
								<span class="font-semibold text-highlighted truncate">
									{{ layar ? `Layar ${layar.studentName}` : "Layar siswa" }}
								</span>
							</div>
							<USwitch
								v-if="layar"
								v-model="tampilkanKunci"
								label="Tampilkan kunci"
								size="sm" />
						</div>
					</template>

					<IsiLayar />
				</UCard>
			</div>

			<USkeleton v-else-if="examId" class="h-48 w-full" />
		</template>
	</UDashboardPanel>
</template>

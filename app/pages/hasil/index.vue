<script lang="ts" setup>
	import type { HasilSessionRow, TargetAnalisis } from "~/composables/useHasilExport";
	import { invoke } from "@tauri-apps/api/core";

	definePageMeta({
		name: "Hasil Ujian",
		icon: "lucide:bar-chart-3",
		top: true,
		order: 4,
		description: "Hasil ujian per kelas dan mata pelajaran"
	});

	interface Subject {
		id: number
		name: string
		code: string | null
	}

	interface QuestionTypeRecord {
		id: number
		name: string
		class: string | null
		subjectId: number | null
	}

	interface Exam {
		id: number
		subject: string
		class: string | null
		jenis: string | null
		scheduledAt: number | null
		windowEnd: number | null
	}

	type SessionProgress = HasilSessionRow & {
		sessionId: number
		extraMinutes?: number
		deviceLocked?: boolean
	};

	const route = useRoute();
	const router = useRouter();
	const toast = useToast();

	const classes = ref<string[]>([]);
	const subjects = ref<Subject[]>([]);
	const questionTypes = ref<QuestionTypeRecord[]>([]);
	const exams = ref<Exam[]>([]);
	const allSessions = ref<SessionProgress[]>([]);
	const loading = ref(true);

	// Dulu hasil dibuka lewat Kelas → Mapel → Jenis → tab. Sekarang semuanya satu halaman, sama
	// seperti Bank Soal, dan pilihan terakhir diingat.
	const { kelas, pelajaran, jenis, restore, open: openPackage } = usePilihanPaket("niluji-hasil-terakhir");

	const subject = computed(() => subjects.value.find((s) => s.name === pelajaran.value));
	const codeFor = (name: string) => subjects.value.find((s) => s.name === name)?.code || name;
	const countSessions = (filter: (s: SessionProgress) => boolean) => allSessions.value.filter(filter).length;

	const kelasItems = computed(() =>
		classes.value.map((c) => ({ label: `Kelas ${c}`, value: c, count: countSessions((s) => s.class === c) }))
	);

	const pelajaranItems = computed(() =>
		subjects.value.map((s) => ({
			label: s.code ? `${s.code} · ${s.name}` : s.name,
			value: s.name,
			count: kelas.value ? countSessions((x) => x.class === kelas.value && x.subject === s.name) : 0
		}))
	);

	// Jenis yang terdaftar ditambah jenis yang benar-benar dipakai di sesi ujian, supaya hasil lama
	// tetap terlihat walaupun jenisnya sudah dihapus dari Bank Soal.
	const jenisItems = computed(() => {
		if (!kelas.value || !subject.value) return [];
		const sid = subject.value.id;
		const map = new Map<string, { label: string, value: string, count: number }>();
		for (const t of questionTypes.value) {
			if ((t.class === null || t.class === kelas.value) && (t.subjectId === null || t.subjectId === sid) && !map.has(t.name))
				map.set(t.name, { label: t.name, value: t.name, count: 0 });
		}
		for (const s of allSessions.value) {
			if (s.class !== kelas.value || s.subject !== pelajaran.value || !s.jenis) continue;
			const entry = map.get(s.jenis) ?? { label: s.jenis, value: s.jenis, count: 0 };
			entry.count++;
			map.set(s.jenis, entry);
		}
		return [...map.values()].sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
	});

	const ready = computed(() => Boolean(kelas.value && subject.value && jenis.value));

	const sessions = computed(() =>
		ready.value
			? allSessions.value.filter((s) => s.class === kelas.value && s.subject === pelajaran.value && s.jenis === jenis.value)
			: []
	);
	const kelasSessions = computed(() => allSessions.value.filter((s) => s.class === kelas.value));
	const doneCount = computed(() => sessions.value.filter((s) => s.submittedAt).length);

	watch([kelas, pelajaran], () => {
		if (jenis.value && !jenisItems.value.some((j) => j.value === jenis.value)) jenis.value = undefined;
	});

	// ---------- Tab Daftar Siswa / Analisis Soal ----------

	const tabItems = [
		{ label: "Daftar Siswa", icon: "i-lucide-users", value: "siswa" },
		{ label: "Analisis Soal", icon: "i-lucide-bar-chart-3", value: "analisis" }
	];
	const tab = computed({
		get: () => (route.query.tab === "analisis" ? "analisis" : "siswa"),
		set: (value: string) => router.replace({ query: { ...route.query, tab: value === "analisis" ? "analisis" : undefined } })
	});

	// ---------- Ringkasan paket (saat pilihan belum lengkap) ----------

	const now = ref(Math.floor(Date.now() / 1000));
	const searchQuery = ref("");

	const packages = computed(() => {
		type Pkg = { class: string, subject: string, jenis: string, total: number, done: number, active: boolean };
		const map = new Map<string, Pkg>();
		const get = (cls: string, subj: string, jns: string) => {
			const key = `${cls}::${subj}::${jns}`;
			let p = map.get(key);
			if (!p) map.set(key, (p = { class: cls, subject: subj, jenis: jns, total: 0, done: 0, active: false }));
			return p;
		};
		// Ujian yang sedang dalam jadwal ikut tampil walaupun belum ada siswa yang masuk.
		for (const e of exams.value) {
			if (!e.class || !e.jenis) continue;
			const p = get(e.class, e.subject, e.jenis);
			if ((e.scheduledAt ?? 0) <= now.value && now.value <= (e.windowEnd ?? 0)) p.active = true;
		}
		for (const s of allSessions.value) {
			if (!s.class || !s.jenis) continue;
			const p = get(s.class, s.subject, s.jenis);
			p.total++;
			if (s.submittedAt) p.done++;
		}
		const term = searchQuery.value.trim().toLowerCase();
		return [...map.values()]
			.filter((p) => (!kelas.value || p.class === kelas.value) && (!pelajaran.value || p.subject === pelajaran.value))
			.filter((p) => p.total > 0 || p.active)
			.filter((p) => !term || `kelas ${p.class} ${p.subject} ${codeFor(p.subject)} ${p.jenis}`.toLowerCase().includes(term))
			.sort((a, b) => Number(b.active) - Number(a.active) || a.class.localeCompare(b.class) || a.subject.localeCompare(b.subject) || a.jenis.localeCompare(b.jenis));
	});

	const nextStep = computed(() => {
		if (!kelas.value) return "Pilih kelas";
		if (!pelajaran.value) return "Pilih mata pelajaran";
		return "Pilih jenis ujian";
	});

	// ---------- Data ----------

	const refreshSessions = async () => {
		[allSessions.value, exams.value] = await Promise.all([
			invoke<SessionProgress[]>("list_exam_sessions"),
			invoke<Exam[]>("list_exams")
		]);
		now.value = Math.floor(Date.now() / 1000);
	};

	// Progres siswa yang sedang ujian diperbarui terus (berhenti saat aplikasi tidak terlihat).
	const pembaruan = usePolling(refreshSessions, 3000, { segera: false, otomatis: false });

	onMounted(async () => {
		try {
			[classes.value, subjects.value, questionTypes.value] = await Promise.all([
				invoke<string[]>("list_classes"),
				invoke<Subject[]>("list_subjects"),
				invoke<QuestionTypeRecord[]>("list_question_types", { class: null, subjectId: null })
			]);
			await refreshSessions();
			await restore({
				kelas: (v) => classes.value.includes(v),
				pelajaran: (v) => subjects.value.some((s) => s.name === v),
				jenis: (v) => jenisItems.value.some((j) => j.value === v),
				defaultKelas: classes.value.length === 1 ? classes.value[0] : undefined
			});
		} finally {
			loading.value = false;
		}
		pembaruan.mulai();
	});

	// ---------- Export ----------

	const { exportOneXlsx, exportStudentDetailXlsx, exportStudentDetailZip, exportZipOfXlsx, exportAnalisisXlsx, exportAnalisisZip, safeName } = useHasilExport();

	// Ujian unik (kelas + mapel + jenis) dari daftar sesi. Dipakai export analisis gabungan, misalnya
	// satu laptop yang menjalankan ujian dua kelas: hasilnya satu file analisis per kelas.
	const targetAnalisis = (rows: SessionProgress[]): TargetAnalisis[] => {
		const map = new Map<string, TargetAnalisis>();
		for (const s of rows) {
			const subjectId = subjects.value.find((x) => x.name === s.subject)?.id;
			if (!s.class || !s.jenis || subjectId === undefined) continue;
			map.set(`${s.class}::${subjectId}::${s.jenis}`, { class: s.class, subjectId, subject: s.subject, jenis: s.jenis });
		}
		return [...map.values()].sort((a, b) =>
			a.class.localeCompare(b.class, "id", { numeric: true }) || a.subject.localeCompare(b.subject) || a.jenis.localeCompare(b.jenis));
	};
	const jenisSessions = computed(() => (jenis.value ? allSessions.value.filter((s) => s.jenis === jenis.value) : []));
	const kelasDenganJenis = computed(() => new Set(jenisSessions.value.map((s) => s.class)).size);

	const groupByStudent = (rows: SessionProgress[]) => {
		const byStudent = new Map<string, SessionProgress[]>();
		for (const s of rows) {
			if (!byStudent.has(s.studentName)) byStudent.set(s.studentName, []);
			byStudent.get(s.studentName)!.push(s);
		}
		return [...byStudent.entries()].map(([name, list]) => ({ name, sessions: list.map((s) => ({ sessionId: s.sessionId, jenis: s.jenis })) }));
	};

	const paketName = computed(() => `${kelas.value}-${pelajaran.value}-${jenis.value}`);

	const studentExportOpen = ref(false);
	const studentOptions = computed(() => [...new Set(sessions.value.map((s) => s.studentName))].sort());
	const studentToExport = ref("");

	const exportStudent = async () => {
		if (!studentToExport.value) return;
		const rows = sessions.value.filter((s) => s.studentName === studentToExport.value);
		await exportStudentDetailXlsx(`hasil-${studentToExport.value}-${paketName.value}.xlsx`, rows.map((s) => ({ sessionId: s.sessionId, jenis: s.jenis })));
		studentExportOpen.value = false;
	};

	const exportKelasZip = async () => {
		const byGroup = new Map<string, HasilSessionRow[]>();
		for (const s of kelasSessions.value) {
			const key = `${s.subject} - ${s.jenis ?? "Tanpa Jenis"}`;
			if (!byGroup.has(key)) byGroup.set(key, []);
			byGroup.get(key)!.push(s);
		}
		await exportZipOfXlsx(`hasil-kelas-${kelas.value}.zip`, [...byGroup.entries()].map(([name, rows]) => ({ name: safeName(name), sessions: rows })));
	};

	const exportMenuItems = computed(() => [
		ready.value
			? [
				{ label: "Export jenis ujian ini (.xlsx)", icon: "lucide:download", onSelect: () => exportOneXlsx(`hasil-kelas-${paketName.value}.xlsx`, sessions.value) },
				{ label: "Export per siswa...", icon: "lucide:user", onSelect: () => (studentExportOpen.value = true) },
				{ label: "Export per siswa (semua, .zip)", icon: "lucide:users", onSelect: () => exportStudentDetailZip(`hasil-per-siswa-${paketName.value}.zip`, groupByStudent(sessions.value)) }
			]
			: [],
		[
			{ label: `Export semua Kelas ${kelas.value ?? ""} (per mapel + jenis, .zip)`, icon: "lucide:folder-down", disabled: !kelasSessions.value.length, onSelect: exportKelasZip },
			{ label: `Export per siswa Kelas ${kelas.value ?? ""} (.zip)`, icon: "lucide:users", disabled: !kelasSessions.value.length, onSelect: () => exportStudentDetailZip(`hasil-kelas-${kelas.value}-per-siswa.zip`, groupByStudent(kelasSessions.value)) }
		],
		[
			{ type: "label" as const, label: "Analisis Soal" },
			...(ready.value && subject.value
				? [{
					label: "Analisis soal ujian ini (.xlsx)",
					icon: "lucide:chart-column",
					onSelect: () => exportAnalisisXlsx(`analisis-soal-kelas-${paketName.value}.xlsx`, { class: kelas.value!, subjectId: subject.value!.id, subject: pelajaran.value!, jenis: jenis.value! })
				}]
				: []),
			...(jenis.value
				? [{
					label: `Analisis ${jenis.value} semua kelas & mapel (.zip)${kelasDenganJenis.value > 1 ? ` · ${kelasDenganJenis.value} kelas` : ""}`,
					icon: "lucide:folder-down",
					disabled: !jenisSessions.value.length,
					onSelect: () => exportAnalisisZip(`analisis-soal-${safeName(jenis.value!)}-semua-kelas.zip`, targetAnalisis(jenisSessions.value))
				}]
				: []),
			{
				label: `Analisis semua ujian Kelas ${kelas.value ?? ""} (.zip)`,
				icon: "lucide:folder-down",
				disabled: !kelasSessions.value.length,
				onSelect: () => exportAnalisisZip(`analisis-soal-kelas-${kelas.value}.zip`, targetAnalisis(kelasSessions.value))
			}
		]
	].filter((g) => g.length));

	// ---------- Aksi pengawas ----------

	const showError = (title: string, error: unknown) => {
		toast.add({ title, description: error instanceof Error ? error.message : String(error), icon: "lucide:x", color: "error" });
	};

	const resetSession = async (sessionId: number, studentName: string) => {
		const ok = await confirmDelete({
			title: `Reset ujian ${studentName}?`,
			description: "Semua jawaban siswa ini akan dihapus. Salinan database dibuat otomatis sebelum reset.",
			confirmLabel: "Reset"
		});
		if (!ok) return;
		try {
			await invoke("reset_exam_session", { sessionId });
			await refreshSessions();
		} catch (error) {
			showError("Reset gagal", error);
		}
	};

	const regrading = ref(false);
	const regrade = async () => {
		const ok = await confirmDelete({
			title: "Nilai ulang dari Bank Soal?",
			description: "Kunci jawaban dan skor terbaru di Bank Soal diterapkan ke semua hasil pada jenis ujian ini. Teks soal yang dilihat siswa tidak berubah. Salinan database dibuat otomatis lebih dulu.",
			confirmLabel: "Nilai Ulang"
		});
		if (!ok || !subject.value) return;
		regrading.value = true;
		try {
			const count = await invoke<number>("regrade_exam_sessions", { class: kelas.value, subjectId: subject.value.id, jenis: jenis.value });
			toast.add({ title: "Nilai diperbarui", description: `${count} sesi ujian dinilai ulang.`, icon: "lucide:check", color: "success" });
			await refreshSessions();
		} catch (error) {
			showError("Nilai ulang gagal", error);
		} finally {
			regrading.value = false;
		}
	};

	const unlockDevice = async (sessionId: number, studentName: string) => {
		await invoke("unlock_exam_session_device", { sessionId });
		toast.add({ title: "Perangkat dibuka", description: `${studentName} kini dapat melanjutkan ujian dari perangkat baru.`, icon: "lucide:smartphone", color: "success" });
		await refreshSessions();
	};

	const addTime = async (sessionId: number, studentName: string, minutes: number) => {
		const totalExtra = await invoke<number>("add_exam_session_time", { sessionId, minutes });
		toast.add({ title: "Waktu ditambahkan", description: `${studentName} mendapat tambahan +${minutes} menit (total +${totalExtra} menit).`, icon: "lucide:clock-plus", color: "info" });
		await refreshSessions();
	};

	const forceSubmit = async (sessionId: number, studentName: string) => {
		const ok = await confirmDelete({
			title: `Paksa kumpulkan ujian ${studentName}?`,
			description: "Sesi siswa ini akan langsung dikunci dan dinilai sesuai jawaban yang sudah masuk.",
			confirmLabel: "Paksa Selesai"
		});
		if (!ok) return;
		await invoke("force_submit_exam_session", { sessionId });
		toast.add({ title: "Ujian dikumpulkan", description: `Sesi ujian ${studentName} telah diselesaikan oleh pengawas.`, icon: "lucide:check-circle", color: "success" });
		await refreshSessions();
	};
</script>

<template>
	<UDashboardPanel id="hasil">
		<template #header>
			<UDashboardNavbar title="Hasil Ujian">
				<template #leading>
					<UDashboardSidebarCollapse />
				</template>

				<template #right>
					<UButton
						v-if="ready"
						icon="lucide:refresh-cw"
						variant="soft"
						color="neutral"
						:loading="regrading"
						:disabled="!sessions.length"
						@click="regrade">
						Nilai Ulang
					</UButton>
					<UDropdownMenu :items="exportMenuItems" :disabled="!kelas">
						<UButton
							icon="lucide:download"
							variant="soft"
							trailing-icon="lucide:chevron-down"
							:disabled="!kelas || !kelasSessions.length">
							Export
						</UButton>
					</UDropdownMenu>
				</template>
			</UDashboardNavbar>

			<UDashboardToolbar>
				<div class="flex flex-wrap items-center gap-2 py-1 w-full">
					<USelectMenu
						v-model="kelas"
						:items="kelasItems"
						value-key="value"
						placeholder="Pilih kelas"
						icon="i-lucide-layers"
						:search-input="false"
						:loading="loading"
						class="w-full sm:w-40">
						<template #item-trailing="{ item }">
							<UBadge color="neutral" variant="subtle" size="sm">
								{{ item.count }}
							</UBadge>
						</template>
					</USelectMenu>

					<UIcon name="i-lucide-chevron-right" class="hidden sm:block size-4 text-dimmed" />

					<USelectMenu
						v-model="pelajaran"
						:items="pelajaranItems"
						value-key="value"
						placeholder="Pilih mata pelajaran"
						icon="i-lucide-book-open"
						:disabled="!kelas"
						:search-input="{ placeholder: 'Cari mapel...' }"
						class="w-full sm:w-60">
						<template #item-trailing="{ item }">
							<UBadge color="neutral" variant="subtle" size="sm">
								{{ item.count }}
							</UBadge>
						</template>
					</USelectMenu>

					<UIcon name="i-lucide-chevron-right" class="hidden sm:block size-4 text-dimmed" />

					<USelectMenu
						v-model="jenis"
						:items="jenisItems"
						value-key="value"
						placeholder="Pilih jenis ujian"
						icon="i-lucide-clipboard-list"
						:disabled="!kelas || !subject"
						:search-input="{ placeholder: 'Cari jenis ujian...' }"
						class="w-full sm:w-60">
						<template #item-trailing="{ item }">
							<UBadge color="neutral" variant="subtle" size="sm">
								{{ item.count }}
							</UBadge>
						</template>
						<template #empty>
							<span class="text-sm text-muted">Belum ada jenis ujian untuk mapel ini.</span>
						</template>
					</USelectMenu>

					<span v-if="ready" class="ms-auto text-sm text-muted">
						{{ sessions.length }} peserta · {{ doneCount }} selesai · {{ sessions.length - doneCount }} mengerjakan
					</span>
				</div>
			</UDashboardToolbar>
		</template>

		<template #body>
			<div v-if="loading" class="space-y-3">
				<USkeleton v-for="i in 4" :key="i" class="h-12 rounded-lg" />
			</div>

			<UEmpty
				v-else-if="!classes.length"
				icon="i-lucide-inbox"
				title="Belum ada kelas"
				description="Tambahkan kelas terlebih dahulu di halaman Pengaturan."
				:actions="[{ label: 'Buka Pengaturan', icon: 'i-lucide-settings', to: '/pengaturan' }]"
				variant="subtle" />

			<div v-else-if="ready" class="space-y-4">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<UTabs
						v-model="tab"
						:items="tabItems"
						:content="false"
						variant="pill"
						color="neutral"
						class="w-fit" />
					<UButton
						v-if="tab === 'analisis' && subject"
						icon="lucide:file-spreadsheet"
						variant="soft"
						@click="exportAnalisisXlsx(`analisis-soal-kelas-${paketName}.xlsx`, { class: kelas!, subjectId: subject.id, subject: pelajaran!, jenis: jenis! })">
						Export Analisis (.xlsx)
					</UButton>
				</div>

				<HasilTable
					v-if="tab === 'siswa'"
					:sessions="sessions"
					@detail="(id) => navigateTo(`/hasil/sesi/${id}`)"
					@reset="resetSession"
					@unlock-device="unlockDevice"
					@add-time="addTime"
					@force-submit="forceSubmit" />

				<HasilAnalytics
					v-else
					:kelas="kelas!"
					:subject-id="subject?.id"
					:jenis="jenis!" />
			</div>

			<div v-else class="space-y-4">
				<UAlert
					icon="i-lucide-mouse-pointer-click"
					color="primary"
					variant="subtle"
					:title="`Langkah berikutnya: ${nextStep}`"
					:description="packages.length || searchQuery
						? 'Pilih di baris atas, atau buka langsung salah satu ujian di bawah. Pilihan terakhir akan diingat.'
						: 'Pilih di baris atas. Hasil akan muncul di sini setelah siswa mulai mengerjakan ujian.'" />

				<div v-if="packages.length || searchQuery" class="flex items-center justify-between flex-wrap gap-3">
					<h2 class="font-semibold text-highlighted">
						Ujian{{ kelas ? ` Kelas ${kelas}` : "" }}{{ pelajaran ? ` · ${codeFor(pelajaran)}` : "" }}
					</h2>
					<UInput
						v-model="searchQuery"
						icon="i-lucide-search"
						size="sm"
						placeholder="Cari kelas, mapel, atau jenis..."
						class="w-full sm:w-64" />
				</div>

				<div v-if="packages.length" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
					<UCard
						v-for="pkg in packages"
						:key="`${pkg.class}-${pkg.subject}-${pkg.jenis}`"
						variant="subtle"
						class="cursor-pointer hover:ring-primary transition-colors"
						:ui="{ body: 'p-3 sm:p-3 space-y-2' }"
						role="button"
						tabindex="0"
						@click="openPackage(pkg)"
						@keydown.enter="openPackage(pkg)">
						<div class="flex items-start justify-between gap-2">
							<div class="min-w-0">
								<div class="flex items-center gap-1.5">
									<UBadge color="neutral" variant="subtle" size="sm">
										Kelas {{ pkg.class }}
									</UBadge>
									<span class="text-xs text-muted truncate">{{ codeFor(pkg.subject) }}</span>
								</div>
								<p class="font-semibold text-sm text-highlighted mt-1 truncate">
									{{ pkg.jenis }}
								</p>
							</div>
							<UBadge
								v-if="pkg.active"
								color="success"
								variant="subtle"
								size="sm"
								icon="i-lucide-radio">
								Berlangsung
							</UBadge>
						</div>
						<UProgress :model-value="pkg.total ? (pkg.done / pkg.total) * 100 : 0" size="xs" />
						<p class="text-xs text-muted">
							{{ pkg.total }} peserta · {{ pkg.done }} selesai · {{ pkg.total - pkg.done }} mengerjakan
						</p>
					</UCard>
				</div>
				<UEmpty
					v-else-if="searchQuery"
					icon="i-lucide-folder-search"
					title="Tidak ada ujian yang cocok"
					:description="`Tidak ada hasil ujian untuk pencarian &quot;${searchQuery}&quot;.`"
					variant="naked" />
			</div>
		</template>
	</UDashboardPanel>

	<UModal v-model:open="studentExportOpen" title="Export per Siswa">
		<template #body>
			<div class="space-y-4">
				<UFormField label="Pilih siswa">
					<USelectMenu
						v-model="studentToExport"
						:items="studentOptions"
						placeholder="Pilih siswa"
						class="w-full" />
				</UFormField>
				<UButton
					icon="lucide:download"
					block
					:disabled="!studentToExport"
					@click="exportStudent">
					Export
				</UButton>
			</div>
		</template>
	</UModal>
</template>

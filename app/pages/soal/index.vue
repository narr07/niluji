<script lang="ts" setup>
	import type { JenisOption } from "~/components/soal/JenisPicker.vue";
	import { invoke } from "@tauri-apps/api/core";

	definePageMeta({
		name: "Bank Soal",
		icon: "lucide:list-checks",
		top: true,
		order: 2,
		description: "Soal per kelas dan mata pelajaran"
	});

	interface QuestionSummary {
		id: number
		subject: string
		class: string | null
		jenis: string | null
		questionText: string
		questionType: string
		image: string | null
		score: number
		optionCount: number
	}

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

	const classes = ref<string[]>([]);
	const subjects = ref<Subject[]>([]);
	const questionTypes = ref<QuestionTypeRecord[]>([]);
	const allQuestions = ref<QuestionSummary[]>([]);
	const loading = ref(true);

	// Bank soal dulu dibuka lewat empat halaman berjenjang (kelas → mapel → jenis → soal). Sekarang
	// ketiganya cukup dipilih di toolbar, dan pilihan terakhir diingat supaya guru langsung kembali
	// ke paket yang sedang dikerjakan.
	const { kelas, pelajaran, jenis, restore, open: openPackage } = usePilihanPaket("niluji-bank-soal-terakhir");

	const subject = computed(() => subjects.value.find((s) => s.name === pelajaran.value));
	const subjectLabel = (s: Subject) => (s.code ? `${s.code} · ${s.name}` : s.name);

	const countFor = (filter: (q: QuestionSummary) => boolean) => allQuestions.value.filter(filter).length;

	const kelasItems = computed(() =>
		classes.value.map((c) => ({ label: `Kelas ${c}`, value: c, count: countFor((q) => q.class === c) }))
	);

	const pelajaranItems = computed(() =>
		subjects.value.map((s) => ({
			label: subjectLabel(s),
			value: s.name,
			count: kelas.value ? countFor((q) => q.class === kelas.value && q.subject === s.name) : 0
		}))
	);

	// Jenis yang terdaftar untuk kelas + mapel ini, ditambah nama jenis yang hanya ada di soal
	// (misalnya hasil import lama) supaya soal tersebut tetap bisa dibuka.
	const jenisItems = computed<JenisOption[]>(() => {
		if (!kelas.value || !subject.value) return [];
		const sid = subject.value.id;
		const inScope = (q: QuestionSummary) => q.class === kelas.value && q.subject === pelajaran.value;
		const map = new Map<string, JenisOption>();
		for (const t of questionTypes.value) {
			if ((t.class === null || t.class === kelas.value) && (t.subjectId === null || t.subjectId === sid) && !map.has(t.name))
				map.set(t.name, { label: t.name, value: t.name, id: t.id, count: 0 });
		}
		for (const q of allQuestions.value) {
			if (!inScope(q) || !q.jenis) continue;
			const entry = map.get(q.jenis) ?? { label: q.jenis, value: q.jenis, id: null, count: 0 };
			entry.count++;
			map.set(q.jenis, entry);
		}
		return [...map.values()].sort((a, b) => a.label.localeCompare(b.label));
	});

	const ready = computed(() => Boolean(kelas.value && subject.value && jenis.value));

	const questions = computed(() =>
		ready.value
			? allQuestions.value.filter((q) => q.class === kelas.value && q.subject === pelajaran.value && q.jenis === jenis.value)
			: []
	);
	const essayCount = computed(() => questions.value.filter((q) => q.questionType === "essay").length);

	// ---------- Paket soal yang sudah ada (pintasan saat belum memilih lengkap) ----------

	const searchQuery = ref("");
	const packages = computed(() => {
		const map = new Map<string, { class: string, subject: string, jenis: string, pgCount: number, essayCount: number }>();
		for (const q of allQuestions.value) {
			if (!q.class || !q.jenis) continue;
			if (kelas.value && q.class !== kelas.value) continue;
			if (pelajaran.value && q.subject !== pelajaran.value) continue;
			const key = `${q.class}::${q.subject}::${q.jenis}`;
			let entry = map.get(key);
			if (!entry) {
				entry = { class: q.class, subject: q.subject, jenis: q.jenis, pgCount: 0, essayCount: 0 };
				map.set(key, entry);
			}
			if (q.questionType === "essay") entry.essayCount++;
			else entry.pgCount++;
		}
		const all = [...map.values()].sort((a, b) => a.class.localeCompare(b.class) || a.subject.localeCompare(b.subject) || a.jenis.localeCompare(b.jenis));
		const term = searchQuery.value.trim().toLowerCase();
		if (!term) return all;
		return all.filter((p) => `kelas ${p.class} ${p.subject} ${subjects.value.find((s) => s.name === p.subject)?.code ?? ""} ${p.jenis}`.toLowerCase().includes(term));
	});

	const codeFor = (name: string) => subjects.value.find((s) => s.name === name)?.code || name;

	// Petunjuk langkah berikutnya, supaya guru tidak perlu menghafal urutan.
	const nextStep = computed(() => {
		if (!kelas.value) return "Pilih kelas";
		if (!pelajaran.value) return "Pilih mata pelajaran";
		return "Pilih atau buat jenis ujian";
	});

	// Jenis yang tidak berlaku di kelas/mapel baru dikosongkan.
	watch([kelas, pelajaran], () => {
		if (jenis.value && !jenisItems.value.some((j) => j.value === jenis.value)) jenis.value = undefined;
	});

	// ---------- Data ----------

	const loadData = async () => {
		[classes.value, subjects.value, questionTypes.value, allQuestions.value] = await Promise.all([
			invoke<string[]>("list_classes"),
			invoke<Subject[]>("list_subjects"),
			// Tanpa class/subjectId backend mengembalikan semua jenis; pencocokan dilakukan di jenisItems.
			invoke<QuestionTypeRecord[]>("list_question_types", { class: null, subjectId: null }),
			invoke<QuestionSummary[]>("list_questions")
		]);
	};

	onMounted(async () => {
		try {
			await loadData();
			await restore({
				kelas: (v) => classes.value.includes(v),
				pelajaran: (v) => subjects.value.some((s) => s.name === v),
				jenis: (v) => jenisItems.value.some((j) => j.value === v),
				defaultKelas: classes.value.length === 1 ? classes.value[0] : undefined
			});
		} finally {
			loading.value = false;
		}
	});

	// ---------- Soal: tambah, import, edit, hapus ----------

	const formOpen = ref(false);
	const importOpen = ref(false);
	const importNaskahOpen = ref(false);
	const importNaskahFormat = ref<"docx" | "pdf">("docx");
	const importMarkdownOpen = ref(false);
	const editingId = ref<number | null>(null);
	const previewOpen = ref(false);
	const previewId = ref<number | null>(null);
	const importMenuOpen = ref(false);
	const templateMenuOpen = ref(false);
	// HP tegak: tombol navbar hanya ikon supaya muat.
	const sempit = useLayarSempit();
	// Contoh file tidak butuh pilihan kelas/mapel, jadi tombolnya selalu aktif.
	const templateItems = useTemplateUnduh().menuItems(TEMPLATE_SOAL);

	const openImportNaskah = (format: "docx" | "pdf") => {
		importNaskahFormat.value = format;
		importNaskahOpen.value = true;
	};

	// Modal di halaman ini membawa pustaka besar (editor TipTap, pembaca Word/PDF, dll.). Kodenya
	// baru dimuat saat modal pertama kali dibuka, lalu modal tetap terpasang supaya pembukaan
	// berikutnya instan.
	const mountedOnFirstOpen = (open: Ref<boolean>) => {
		const mounted = ref(false);
		watch(open, (isOpen) => {
			if (isOpen) mounted.value = true;
		}, { immediate: true });
		return mounted;
	};
	const formMounted = mountedOnFirstOpen(formOpen);
	const importMounted = mountedOnFirstOpen(importOpen);
	const importNaskahMounted = mountedOnFirstOpen(importNaskahOpen);
	const importMarkdownMounted = mountedOnFirstOpen(importMarkdownOpen);
	const previewMounted = mountedOnFirstOpen(previewOpen);

	const importItems = [[
		{ label: "Dari Naskah Word (.docx)", icon: "lucide:file-text", onSelect: () => openImportNaskah("docx") },
		{ label: "Dari PDF Soal (.pdf)", icon: "lucide:file-scan", onSelect: () => openImportNaskah("pdf") },
		{ label: "Dari CSV / Excel", icon: "lucide:file-spreadsheet", onSelect: () => (importOpen.value = true) },
		{ label: "Dari file Markdown (.md)", icon: "lucide:file-code", onSelect: () => (importMarkdownOpen.value = true) }
	]];

	const openCreate = () => {
		editingId.value = null;
		formOpen.value = true;
	};

	const openEdit = (id: number) => {
		editingId.value = id;
		formOpen.value = true;
	};

	const openPreview = (id: number) => {
		previewId.value = id;
		previewOpen.value = true;
	};

	const deleteManyQuestions = async (ids: number[]) => {
		const results = await Promise.allSettled(ids.map((id) => invoke("delete_question", { id })));
		const failed = results.filter((r): r is PromiseRejectedResult => r.status === "rejected");
		if (failed.length) {
			useToast().add({
				title: `${failed.length} soal tidak dihapus`,
				description: String(failed[0]!.reason),
				icon: "lucide:triangle-alert",
				color: "warning"
			});
		}
		await loadData();
	};

	const deleteQuestion = async (question: QuestionSummary) => {
		const ok = await confirmDelete({ title: "Hapus soal ini?", description: stripSoalMarkdown(question.questionText) });
		if (!ok) return;
		await deleteManyQuestions([question.id]);
	};

	const jenisPicker = useTemplateRef<{ openCreate: (name?: string) => void }>("jenisPicker");
</script>

<template>
	<UDashboardPanel id="soal">
		<template #header>
			<UDashboardNavbar title="Bank Soal">
				<template #leading>
					<UDashboardSidebarCollapse />
				</template>

				<template #right>
					<UDropdownMenu v-model:open="templateMenuOpen" :items="templateItems" :content="{ align: 'end' }">
						<UButton
							icon="lucide:file-down"
							variant="subtle"
							:label="sempit ? undefined : 'Template'"
							aria-label="Template"
							:trailing-icon="sempit ? undefined : templateMenuOpen ? 'lucide:chevron-up' : 'lucide:chevron-down'" />
					</UDropdownMenu>
					<UTooltip :text="ready ? '' : 'Pilih kelas, mapel, dan jenis ujian dulu'" :disabled="ready">
						<UDropdownMenu v-model:open="importMenuOpen" :items="importItems" :disabled="!ready">
							<UButton
								icon="lucide:upload"
								variant="soft"
								:disabled="!ready"
								:label="sempit ? undefined : 'Import Soal'"
								aria-label="Import Soal"
								:trailing-icon="sempit ? undefined : importMenuOpen ? 'lucide:chevron-up' : 'lucide:chevron-down'" />
						</UDropdownMenu>
					</UTooltip>
					<UTooltip :text="ready ? '' : 'Pilih kelas, mapel, dan jenis ujian dulu'" :disabled="ready">
						<UButton
							icon="lucide:plus"
							:disabled="!ready"
							:label="sempit ? undefined : 'Tambah Soal'"
							aria-label="Tambah Soal"
							@click="openCreate" />
					</UTooltip>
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

					<SoalJenisPicker
						ref="jenisPicker"
						v-model="jenis"
						:kelas="kelas ?? ''"
						:subject-id="subject?.id"
						:subject-name="pelajaran ?? ''"
						:options="jenisItems"
						:disabled="!kelas || !subject"
						class="w-full sm:w-auto"
						@changed="loadData" />

					<span v-if="ready" class="ms-auto text-sm text-muted">
						{{ questions.length - essayCount }} PG · {{ essayCount }} Esai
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

			<SoalTable
				v-else-if="ready"
				:questions="questions"
				:loading="false"
				@edit="openEdit"
				@delete="deleteQuestion"
				@delete-many="deleteManyQuestions"
				@preview="openPreview" />

			<div v-else class="space-y-4">
				<UAlert
					icon="i-lucide-mouse-pointer-click"
					color="primary"
					variant="subtle"
					:title="`Langkah berikutnya: ${nextStep}`"
					:description="packages.length || searchQuery
						? 'Pilih di baris atas, atau buka langsung salah satu paket soal di bawah. Pilihan terakhir akan diingat.'
						: 'Pilih di baris atas. Setelah jenis ujian dipilih, daftar soal tampil di sini dan pilihan terakhir akan diingat.'"
					:actions="kelas && subject && !jenisItems.length
						? [{ label: 'Buat jenis ujian', icon: 'i-lucide-plus', onClick: () => jenisPicker?.openCreate() }]
						: undefined" />

				<!-- Daftar paket hanya tampil kalau ada isinya, supaya tidak mengulang petunjuk di atas. -->
				<div v-if="packages.length || searchQuery" class="flex items-center justify-between flex-wrap gap-3">
					<h2 class="font-semibold text-highlighted">
						Paket soal{{ kelas ? ` Kelas ${kelas}` : "" }}{{ pelajaran ? ` · ${codeFor(pelajaran)}` : "" }}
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
						:ui="{ body: 'p-3 sm:p-3 flex items-start justify-between gap-2' }"
						role="button"
						tabindex="0"
						@click="openPackage(pkg)"
						@keydown.enter="openPackage(pkg)">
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
							<p class="text-xs text-muted mt-0.5">
								{{ pkg.pgCount }} PG · {{ pkg.essayCount }} Esai
							</p>
						</div>
						<UIcon name="i-lucide-arrow-right" class="size-4 text-muted shrink-0 mt-1" />
					</UCard>
				</div>
				<UEmpty
					v-else-if="searchQuery"
					icon="i-lucide-folder-search"
					title="Tidak ada paket yang cocok"
					:description="`Tidak ada paket soal untuk pencarian &quot;${searchQuery}&quot;.`"
					variant="naked" />
			</div>
		</template>
	</UDashboardPanel>

	<template v-if="ready">
		<LazySoalFormModal
			v-if="formMounted"
			v-model:open="formOpen"
			:kelas="kelas!"
			:jenis="jenis!"
			:subject-id="subject?.id"
			:editing-id="editingId"
			@saved="loadData" />

		<LazySoalImportModal
			v-if="importMounted"
			v-model:open="importOpen"
			:kelas="kelas!"
			:jenis="jenis!"
			:subject-id="subject?.id"
			@saved="loadData" />

		<LazySoalImportNaskahModal
			v-if="importNaskahMounted"
			v-model:open="importNaskahOpen"
			:format="importNaskahFormat"
			:kelas="kelas!"
			:jenis="jenis!"
			:subject-id="subject?.id"
			@saved="loadData" />

		<LazySoalImportMarkdownModal
			v-if="importMarkdownMounted"
			v-model:open="importMarkdownOpen"
			:kelas="kelas!"
			:jenis="jenis!"
			:subject-id="subject?.id"
			@saved="loadData" />
	</template>

	<LazySoalPreviewModal v-if="previewMounted" v-model:open="previewOpen" :question-id="previewId" />
</template>

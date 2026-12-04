<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	definePageMeta({
		hideFromNav: true
	});

	interface AnswerDetail {
		questionId: number
		questionText: string
		questionType: string
		studentAnswer: string | null
		correctAnswer: string | null
		isCorrect: boolean
		essayScore: number | null
		maxScore: number
	}

	interface SessionDetail {
		studentName: string
		studentNisn?: string
		examTitle: string
		class: string | null
		subject: string
		jenis?: string | null
		score: number | null
		essayScore?: number | null
		finalScore?: number | null
		essayPending?: number
		pgWeight?: number
		essayMin?: number
		essayDefault?: number | null
		pgSubmittedAt: number | null
		submittedAt: number | null
		items: AnswerDetail[]
		presence?: { kind: "keluar" | "kembali", at: number, duration: number | null }[]
	}

	const route = useRoute();
	const sessionId = computed(() => Number(route.params.sessionId));

	const detail = ref<SessionDetail | null>(null);
	const loading = ref(false);
	const activeTab = ref("0");

	const breadcrumbItems = computed(() => [
		{ label: "Hasil Ujian", icon: "lucide:bar-chart-3", to: "/hasil" },
		// /hasil tanpa query membuka lagi paket terakhir yang dilihat guru.
		...(detail.value?.class ? [{ label: `Kelas ${detail.value.class} · ${detail.value.subject}`, to: "/hasil" }] : []),
		{ label: detail.value?.studentName ?? "Detail" }
	]);

	const pgItems = computed(() => detail.value?.items.filter((i) => i.questionType !== "essay") ?? []);
	const essayItems = computed(() => detail.value?.items.filter((i) => i.questionType === "essay") ?? []);

	const finalScoreText = computed(() => {
		const value = detail.value?.finalScore;
		if (value !== null && value !== undefined) return value.toFixed(0);
		return detail.value?.submittedAt && detail.value.essayPending ? "Menunggu" : "-";
	});

	// Server mencatat keluar dan kembali selalu bergantian, jadi "kembali" untuk sebuah "keluar"
	// adalah kejadian tepat sesudahnya. Pengawas langsung melihat lamanya.
	const jam = (detik: number) => new Date(detik * 1000).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
	const riwayatKeluar = computed(() => {
		const events = detail.value?.presence ?? [];
		return events.flatMap((e, i) => {
			if (e.kind !== "keluar") return [];
			const kembali = events[i + 1];
			return [{
				at: jam(e.at),
				keterangan: kembali?.kind === "kembali" && kembali.duration !== null
					? `kembali setelah ${lamaWaktu(kembali.duration)}`
					: "belum tercatat kembali (masih di luar, halaman ditutup, atau perangkat terputus)"
			}];
		});
	});

	const tabs = computed(() => [
		{ label: `Pilihan Ganda (${pgItems.value.length})`, slot: "pg" as const },
		{ label: `Esai (${essayItems.value.length})`, slot: "essay" as const }
	]);

	const load = async () => {
		loading.value = true;
		try {
			detail.value = await invoke<SessionDetail>("get_exam_session_detail", { sessionId: sessionId.value });
		} finally {
			loading.value = false;
		}
	};

	// Kolom nilai langsung terisi: nilai yang tersimpan, nilai awal ujian untuk jawaban yang
	// belum dinilai, atau nilai minimal untuk soal yang tidak dijawab. Tetap harus disimpan guru.
	const nilaiAwal = (item: AnswerDetail) => {
		if (item.essayScore !== null) return item.essayScore;
		const range = detail.value?.essayDefault;
		if (range === null || range === undefined) return undefined;
		return item.studentAnswer?.trim() ? range : (detail.value?.essayMin ?? 0);
	};

	const drafts = reactive<Record<number, number | undefined>>({});
	watch(essayItems, (items) => {
		for (const item of items) {
			if (!(item.questionId in drafts)) drafts[item.questionId] = nilaiAwal(item);
		}
	}, { immediate: true });

	const essayMin = computed(() => detail.value?.essayMin ?? 0);
	const draftValid = (item: AnswerDetail) => {
		const value = drafts[item.questionId];
		return value !== undefined && !Number.isNaN(value);
	};
	const belumDisimpan = (item: AnswerDetail) => draftValid(item) && drafts[item.questionId] !== item.essayScore;
	const perluDisimpan = computed(() => essayItems.value.filter(belumDisimpan));

	const savingId = ref<number | null>(null);
	const savingAll = ref(false);
	const gradeError = ref("");

	const kirimNilai = (item: AnswerDetail) =>
		invoke("grade_essay_answer", { sessionId: sessionId.value, questionId: item.questionId, score: drafts[item.questionId] });

	const saveGrade = async (item: AnswerDetail) => {
		gradeError.value = "";
		if (!draftValid(item)) {
			gradeError.value = "Nilai wajib diisi.";
			return;
		}
		savingId.value = item.questionId;
		try {
			await kirimNilai(item);
			await load();
		} catch (e) {
			gradeError.value = e instanceof Error ? e.message : String(e);
		} finally {
			savingId.value = null;
		}
	};

	const saveAllGrades = async () => {
		gradeError.value = "";
		savingAll.value = true;
		try {
			for (const item of perluDisimpan.value) await kirimNilai(item);
		} catch (e) {
			gradeError.value = e instanceof Error ? e.message : String(e);
		} finally {
			await load();
			savingAll.value = false;
		}
	};

	const { exportStudentDetailXlsx, safeName } = useHasilExport();
	const exporting = ref(false);

	const exportDetail = async () => {
		if (!detail.value) return;
		exporting.value = true;
		try {
			const bagian = [detail.value.studentName, detail.value.subject, detail.value.jenis].filter(Boolean).join(" ");
			await exportStudentDetailXlsx(`hasil-${safeName(bagian)}.xlsx`, [{ sessionId: sessionId.value }]);
		} finally {
			exporting.value = false;
		}
	};

	onMounted(load);
</script>

<template>
	<UDashboardPanel id="hasil-sesi">
		<template #header>
			<UDashboardNavbar :title="detail ? `Hasil: ${detail.studentName}` : 'Hasil'">
				<template #leading>
					<UDashboardSidebarCollapse />
					<UButton icon="lucide:arrow-left" variant="ghost" @click="$router.back()" />
				</template>

				<template #right>
					<UButton
						icon="lucide:download"
						variant="soft"
						:disabled="!detail"
						:loading="exporting"
						@click="exportDetail">
						Export (Excel)
					</UButton>
				</template>
			</UDashboardNavbar>
		</template>

		<template #body>
			<UBreadcrumb :items="breadcrumbItems" class="mb-4" />

			<div v-if="detail" class="space-y-6">
				<UCard>
					<div class="flex items-center justify-between flex-wrap gap-4">
						<div>
							<p class="text-muted text-sm">
								{{ detail.examTitle }}
							</p>
							<div class="flex flex-wrap items-baseline gap-6 mt-2">
								<div>
									<p class="text-xs text-muted uppercase">
										Nilai PG
									</p>
									<p class="text-2xl font-bold text-default">
										{{ pgItems.length ? (detail.score?.toFixed(0) ?? "-") : "-" }}
									</p>
								</div>
								<div v-if="essayItems.length">
									<p class="text-xs text-muted uppercase">
										Nilai Esai
									</p>
									<p class="text-2xl font-bold text-default">
										{{ detail.essayScore !== null && detail.essayScore !== undefined ? detail.essayScore.toFixed(0) : "-" }}
									</p>
								</div>
								<div>
									<p class="text-xs text-muted uppercase">
										Nilai Akhir ({{ detail.pgWeight ?? 100 }}% PG)
									</p>
									<p class="text-2xl font-bold text-primary">
										{{ finalScoreText }}
									</p>
								</div>
							</div>
						</div>
						<div class="flex gap-2">
							<UBadge v-if="detail.pgSubmittedAt" color="success" variant="subtle">
								Sesi PG selesai
							</UBadge>
							<UBadge v-if="detail.submittedAt" color="success" variant="subtle">
								Ujian selesai
							</UBadge>
							<UBadge v-else color="warning" variant="subtle">
								Belum dikumpulkan
							</UBadge>
						</div>
					</div>
				</UCard>

				<UAlert
					v-if="detail.submittedAt && detail.essayPending"
					color="warning"
					variant="subtle"
					icon="lucide:clipboard-pen"
					:title="`${detail.essayPending} jawaban esai belum dinilai`"
					description="Nilai akhir muncul setelah semua jawaban esai diberi nilai." />

				<UCard v-if="riwayatKeluar.length" :ui="{ body: 'space-y-2' }">
					<template #header>
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-eye-off" class="size-4 text-warning" />
							<span class="font-semibold text-highlighted">Meninggalkan halaman ujian {{ riwayatKeluar.length }}×</span>
						</div>
						<p class="text-xs text-muted mt-1">
							Pindah tab atau aplikasi, layar HP dikunci, atau membuka jendela lain. Hanya dicatat; siswa tetap bisa melanjutkan ujian.
						</p>
					</template>
					<div v-for="(r, i) in riwayatKeluar" :key="i" class="flex items-center gap-3 text-sm">
						<span class="font-mono text-muted w-20 shrink-0">{{ r.at }}</span>
						<span>Keluar, {{ r.keterangan }}</span>
					</div>
				</UCard>

				<UTabs v-model="activeTab" :items="tabs">
					<template #pg>
						<div class="space-y-2 mt-4">
							<div
								v-for="(item, i) in pgItems"
								:key="item.questionId"
								class="p-3 rounded-md border"
								:class="item.isCorrect ? 'border-success/50 bg-success/5' : 'border-error/50 bg-error/5'">
								<p class="font-medium">
									{{ i + 1 }}. <span v-html="renderSoalMarkdown(item.questionText)" />
								</p>
								<p class="text-sm mt-1">
									Jawaban siswa: <strong>{{ item.studentAnswer ?? "(tidak dijawab)" }}</strong>
									&middot; Kunci: <strong>{{ item.correctAnswer ?? "-" }}</strong>
								</p>
								<UBadge :color="item.isCorrect ? 'success' : 'error'" variant="subtle" class="mt-1">
									{{ item.isCorrect ? "Benar" : "Salah" }}
								</UBadge>
							</div>
							<p v-if="!pgItems.length" class="text-center text-muted py-10">
								Tidak ada soal Pilihan Ganda.
							</p>
						</div>
					</template>

					<template #essay>
						<div class="space-y-3 mt-4">
							<div v-if="perluDisimpan.length" class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-warning/40 bg-warning/10 p-3">
								<p class="text-sm">
									{{ perluDisimpan.length }} nilai esai belum disimpan.
								</p>
								<UButton
									icon="lucide:save"
									size="sm"
									:loading="savingAll"
									@click="saveAllGrades">
									Simpan semua nilai
								</UButton>
							</div>
							<div v-for="(item, i) in essayItems" :key="item.questionId" class="p-3 rounded-md border border-default">
								<p class="font-medium">
									{{ i + 1 }}. <span v-html="renderSoalMarkdown(item.questionText)" />
								</p>
								<p class="text-sm mt-1 whitespace-pre-wrap">
									Jawaban siswa: <strong>{{ item.studentAnswer || "(tidak dijawab)" }}</strong>
								</p>

								<div class="flex flex-wrap items-end gap-3 mt-3">
									<UFormField label="Nilai" :description="`${essayMin} sampai ${item.maxScore}`">
										<!-- Tombol simpan menempel di kolom nilai: tekan +/− lalu langsung simpan. -->
										<UFieldGroup>
											<UInputNumber
												v-model="drafts[item.questionId]"
												:min="essayMin"
												:max="item.maxScore"
												:step="0.5"
												class="w-36"
												@keydown.enter.prevent="saveGrade(item)" />
											<UButton
												:icon="belumDisimpan(item) ? 'lucide:save' : 'lucide:check'"
												:color="belumDisimpan(item) ? 'primary' : 'success'"
												:variant="belumDisimpan(item) ? 'solid' : 'soft'"
												:disabled="!belumDisimpan(item)"
												:loading="savingId === item.questionId"
												@click="saveGrade(item)">
												{{ belumDisimpan(item) ? "Simpan" : "Tersimpan" }}
											</UButton>
										</UFieldGroup>
									</UFormField>
									<UBadge
										v-if="item.essayScore !== null && !belumDisimpan(item)"
										color="success"
										variant="subtle"
										class="mb-1.5">
										Sudah dinilai
									</UBadge>
									<UBadge
										v-else-if="belumDisimpan(item)"
										color="warning"
										variant="subtle"
										class="mb-1.5">
										Belum disimpan
									</UBadge>
									<UBadge
										v-else-if="item.studentAnswer?.trim()"
										color="warning"
										variant="subtle"
										class="mb-1.5">
										Perlu dinilai
									</UBadge>
									<UBadge
										v-else
										color="neutral"
										variant="subtle"
										class="mb-1.5">
										Tidak dijawab
									</UBadge>
								</div>
							</div>
							<p v-if="!essayItems.length" class="text-center text-muted py-10">
								Tidak ada soal Esai.
							</p>
						</div>
					</template>
				</UTabs>

				<UAlert
					v-if="gradeError"
					color="error"
					variant="subtle"
					:title="gradeError" />
			</div>
			<div v-else-if="loading" class="text-center text-muted py-20">
				Memuat...
			</div>
		</template>
	</UDashboardPanel>
</template>

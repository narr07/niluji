<script lang="ts" setup>
	import type { AnalisisData, HasilAnalisis, StatButir, StatOpsi } from "~/utils/analisisSoal";
	import { invoke } from "@tauri-apps/api/core";
	import { analisisSoal, ATURAN, kategoriReliabilitas } from "~/utils/analisisSoal";

	// Angka di tab ini dihitung dengan rumus yang sama dengan file Excel Analisis Soal
	// (app/utils/analisisSoal.ts), jadi layar dan file selalu sama.
	const horizontalBars = Orientation.Horizontal;

	const props = defineProps<{
		kelas: string
		subjectId: number | undefined
		jenis: string
	}>();

	const hasil = ref<HasilAnalisis | null>(null);
	const loading = ref(false);
	const galat = ref("");

	const load = async () => {
		if (!props.subjectId) return;
		loading.value = true;
		galat.value = "";
		try {
			const data = await invoke<AnalisisData>("get_item_analysis_data", {
				class: props.kelas,
				subjectId: props.subjectId,
				jenis: props.jenis
			});
			hasil.value = analisisSoal(data);
		} catch (error) {
			galat.value = error instanceof Error ? error.message : String(error);
		} finally {
			loading.value = false;
		}
	};

	watch(() => [props.kelas, props.subjectId, props.jenis], load, { immediate: true });

	const angka = (n: number | null, digit = 2) =>
		n === null ? "-" : n.toLocaleString("id-ID", { minimumFractionDigits: digit, maximumFractionDigits: digit });
	const persen = (n: number) => `${Math.round(n * 100)}%`;

	const butir = computed(() => hasil.value?.butir ?? []);
	const pg = computed(() => butir.value.filter((b) => !b.esai));
	const ringkasan = computed(() => hasil.value?.ringkasan);

	// ---------- Ringkasan keputusan ----------

	const hitung = (cocok: (b: StatButir) => boolean) => butir.value.filter(cocok).length;
	const rekapKeputusan = computed(() => ({
		diterima: hitung((b) => b.keputusan === "Diterima"),
		perbaikiPengecoh: hitung((b) => b.keputusan === "Diterima, perbaiki pengecoh"),
		revisi: hitung((b) => b.keputusan === "Revisi"),
		dibuang: hitung((b) => b.keputusan.startsWith("Dibuang") || b.keputusan === "Cek kunci")
	}));

	// Soal yang kemungkinan kuncinya salah: daya beda negatif, kunci kosong, atau kunci lebih banyak
	// dipilih kelompok bawah. Guru bisa membetulkan kunci di Bank Soal lalu menekan Nilai Ulang.
	const cekKunci = computed(() =>
		pg.value.filter((b) =>
			(b.d !== null && b.d < 0)
			|| !b.soal.answerKey
			|| b.opsi.some((o) => o.kunci && o.status !== "Kunci")));

	// ---------- Daftar butir ----------

	type Saring = "semua" | "perhatian";
	const saring = ref<Saring>("semua");
	const saringItems = computed(() => [
		{ label: `Semua soal (${butir.value.length})`, value: "semua" },
		{ label: `Perlu perhatian (${butir.value.filter(perluPerhatian).length})`, value: "perhatian" }
	]);
	function perluPerhatian(b: StatButir) {
		return b.keputusan !== "Diterima";
	}
	const butirTampil = computed(() => (saring.value === "perhatian" ? butir.value.filter(perluPerhatian) : butir.value));

	type Warna = "success" | "warning" | "error" | "neutral";
	const warnaP = (k: string): Warna => (k === "Sedang" ? "success" : k === "-" ? "neutral" : "warning");
	const warnaD = (k: string): Warna => {
		if (k === "Baik" || k === "Baik Sekali") return "success";
		if (k === "Cukup") return "warning";
		return k === "-" ? "neutral" : "error";
	};
	const warnaKeputusan = (k: string): Warna => {
		if (k === "Diterima") return "success";
		if (k.startsWith("Dibuang") || k === "Cek kunci") return "error";
		if (k === "Data belum cukup") return "neutral";
		return "warning";
	};
	const kelasOpsi = (o: StatOpsi) => {
		if (o.kunci) return o.status === "Kunci" ? "border-success/60 bg-success/10 text-success" : "border-error/60 bg-error/10 text-error";
		if (o.status === "Berfungsi") return "border-default bg-elevated/40 text-default";
		if (o.status === "Tidak berfungsi") return "border-warning/50 bg-warning/10 text-warning";
		return "border-error/50 bg-error/10 text-error";
	};

	// ---------- Grafik (sama seperti sebelumnya) ----------

	const categories = {
		benar: { name: "Benar", color: "#22c55e" },
		salah: { name: "Salah / kosong", color: "#ef4444" }
	};

	const questionDifficultyData = computed(() =>
		[...pg.value]
			.sort((a, b) => (b.salah + b.kosong) - (a.salah + a.kosong))
			.map((b) => ({ label: `Soal ${b.nomor}`, benar: b.benar, salah: b.salah + b.kosong })));

	const studentRankingData = computed(() =>
		(hasil.value?.siswa ?? [])
			.filter((s) => s.pgDiterima > 0)
			.map((s) => ({ label: s.sesi.studentName, benar: s.pgBenar, salah: s.pgDiterima - s.pgBenar })));

	const questionChartHeight = computed(() => Math.max(120, questionDifficultyData.value.length * 24));
	const studentChartHeight = computed(() => Math.max(120, studentRankingData.value.length * 24));

	const pct = (benar: number, salah: number) => {
		const total = benar + salah;
		return total > 0 ? Math.round((benar / total) * 100) : 0;
	};

	const easiestQuestions = computed(() => questionDifficultyData.value.slice(-5).reverse());
	const hardestQuestions = computed(() => questionDifficultyData.value.slice(0, 5));
	const topStudents = computed(() => studentRankingData.value.slice(0, 5));
	const bottomStudents = computed(() => studentRankingData.value.slice(-5).reverse());
</script>

<template>
	<div class="space-y-6">
		<UAlert
			v-if="galat"
			color="error"
			variant="subtle"
			icon="i-lucide-circle-x"
			title="Analisis gagal dimuat"
			:description="galat"
			:actions="[{ label: 'Coba lagi', icon: 'i-lucide-refresh-cw', onClick: load }]" />

		<div v-if="loading && !hasil" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
			<USkeleton v-for="i in 4" :key="i" class="h-24 rounded-lg" />
		</div>

		<UEmpty
			v-else-if="hasil && !ringkasan?.peserta"
			icon="i-lucide-bar-chart-3"
			title="Belum ada data analisis"
			description="Analisis muncul setelah ada siswa yang mengumpulkan jawaban Pilihan Ganda."
			variant="subtle" />

		<template v-else-if="hasil && ringkasan">
			<!-- Ringkasan -->
			<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
				<UCard :ui="{ body: 'p-4 sm:p-4' }">
					<p class="text-xs text-muted">
						Peserta dianalisis
					</p>
					<p class="text-2xl font-semibold text-highlighted">
						{{ ringkasan.peserta }}
					</p>
					<p class="text-xs" :class="ringkasan.belumSelesai ? 'text-warning' : 'text-muted'">
						{{ ringkasan.belumSelesai ? `${ringkasan.belumSelesai} belum selesai, belum dihitung` : "Semua peserta sudah selesai" }}
					</p>
				</UCard>
				<UCard :ui="{ body: 'p-4 sm:p-4' }">
					<p class="text-xs text-muted">
						Rata-rata nilai PG
					</p>
					<p class="text-2xl font-semibold text-highlighted">
						{{ angka(ringkasan.rataRata, 1) }}
					</p>
					<p class="text-xs text-muted">
						Tertinggi {{ angka(ringkasan.tertinggi, 0) }} · terendah {{ angka(ringkasan.terendah, 0) }}
					</p>
				</UCard>
				<UCard :ui="{ body: 'p-4 sm:p-4' }">
					<p class="text-xs text-muted">
						Reliabilitas (KR-20)
					</p>
					<p class="text-2xl font-semibold text-highlighted">
						{{ angka(ringkasan.kr20) }}
					</p>
					<p class="text-xs text-muted">
						{{ ringkasan.kr20 === null ? ringkasan.kr20Catatan : kategoriReliabilitas(ringkasan.kr20) }}
					</p>
				</UCard>
				<UCard :ui="{ body: 'p-4 sm:p-4' }">
					<p class="text-xs text-muted">
						Keputusan soal
					</p>
					<div class="flex flex-wrap gap-1.5 mt-2">
						<UBadge color="success" variant="subtle">
							{{ rekapKeputusan.diterima }} diterima
						</UBadge>
						<UBadge v-if="rekapKeputusan.perbaikiPengecoh" color="warning" variant="subtle">
							{{ rekapKeputusan.perbaikiPengecoh }} perbaiki pengecoh
						</UBadge>
						<UBadge v-if="rekapKeputusan.revisi" color="warning" variant="subtle">
							{{ rekapKeputusan.revisi }} revisi
						</UBadge>
						<UBadge v-if="rekapKeputusan.dibuang" color="error" variant="subtle">
							{{ rekapKeputusan.dibuang }} dibuang / cek kunci
						</UBadge>
					</div>
				</UCard>
			</div>

			<UAlert
				v-if="cekKunci.length"
				color="error"
				variant="subtle"
				icon="i-lucide-key-round"
				:title="`Kunci perlu dicek: soal ${cekKunci.map((b) => b.nomor).join(', ')}`"
				description="Siswa yang nilainya tinggi justru banyak yang salah di soal ini, atau kuncinya kosong. Bila kuncinya memang keliru, betulkan di Bank Soal lalu tekan Nilai Ulang di atas." />

			<!-- Analisis per butir -->
			<UCard>
				<template #header>
					<div class="flex items-center justify-between flex-wrap gap-2">
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-list-checks" class="size-4 text-muted" />
							<span class="font-semibold">Analisis Butir Soal</span>
						</div>
						<UTabs
							v-model="saring"
							:items="saringItems"
							:content="false"
							size="xs"
							variant="pill"
							color="neutral" />
					</div>
				</template>

				<div class="divide-y divide-default max-h-[36rem] overflow-y-auto pr-1">
					<div v-for="b in butirTampil" :key="b.soal.questionId" class="py-3 first:pt-0 last:pb-0 space-y-2">
						<div class="flex items-start justify-between gap-3">
							<div class="min-w-0 flex-1">
								<span class="font-semibold text-sm text-highlighted">Soal {{ b.nomor }}{{ b.esai ? " (esai)" : "" }}. </span>
								<span class="text-sm text-default line-clamp-2">{{ stripSoalMarkdown(b.soal.questionText) }}</span>
							</div>
							<UBadge :color="warnaKeputusan(b.keputusan)" variant="subtle" class="shrink-0">
								{{ b.keputusan }}
							</UBadge>
						</div>

						<div class="flex flex-wrap items-center gap-1.5 text-xs">
							<UBadge :color="warnaP(b.kategoriP)" variant="outline" size="sm">
								Kesukaran {{ angka(b.p) }} · {{ b.kategoriP }}
							</UBadge>
							<UBadge :color="warnaD(b.kategoriD)" variant="outline" size="sm">
								Daya beda {{ angka(b.d) }} · {{ b.kategoriD }}
							</UBadge>
							<span v-if="b.esai" class="text-muted">
								Rata-rata {{ angka(b.rataRata) }} dari {{ b.soal.maxScore }} · {{ b.peserta - b.belumDinilai - b.kosong }} dinilai
							</span>
							<span v-else class="text-muted">
								{{ b.benar }} benar · {{ b.salah }} salah · {{ b.kosong }} kosong · pengecoh berfungsi {{ b.pengecohBerfungsi }}/{{ b.jumlahPengecoh }}
							</span>
						</div>

						<div v-if="!b.esai" class="flex flex-wrap items-center gap-2 text-xs">
							<UTooltip
								v-for="o in b.opsi"
								:key="o.key"
								:text="`${o.status}. Kelompok atas ${o.atas}, kelompok bawah ${o.bawah}.`">
								<span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded border" :class="[kelasOpsi(o), o.kunci && 'font-semibold']">
									<span>{{ o.key }}{{ o.kunci ? " (Kunci)" : "" }}:</span>
									<span class="font-mono font-bold">{{ o.pemilih }}</span>
									<span class="opacity-70">{{ persen(o.proporsi) }}</span>
								</span>
							</UTooltip>
							<span
								v-if="b.kosong"
								class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded border border-default bg-elevated/40 text-muted">
								Kosong: <span class="font-mono font-bold">{{ b.kosong }}</span>
							</span>
						</div>

						<p v-if="b.catatan.length" class="text-xs text-muted">
							{{ b.catatan.join(" · ") }}
						</p>
					</div>
					<UEmpty
						v-if="!butirTampil.length"
						icon="i-lucide-check-check"
						title="Tidak ada soal yang perlu perhatian"
						variant="naked" />
				</div>

				<template #footer>
					<p class="text-xs text-muted">
						Kesukaran: &lt; 0,30 sukar, 0,30–0,70 sedang, &gt; 0,70 mudah. Daya beda: selisih kelompok
						{{ Math.round(ATURAN.kelompok * 100) }}% nilai tertinggi dan terendah ({{ ringkasan.ukuranKelompok }} siswa);
						≥ 0,20 diterima, 0–0,19 revisi, negatif dibuang atau cek kunci. Pengecoh berfungsi bila dipilih
						minimal {{ Math.round(ATURAN.pengecohMin * 100) }}% siswa. Kuning: pengecoh tidak berfungsi; merah: pengecoh
						lebih banyak dipilih kelompok atas.
					</p>
				</template>
			</UCard>

			<UCard>
				<template #header>
					<div class="flex items-center gap-2">
						<UIcon name="i-lucide-bar-chart-3" class="size-4 text-muted" />
						<span class="font-semibold">Tingkat Kesulitan Soal</span>
					</div>
				</template>
				<BarChart
					v-if="questionDifficultyData.length"
					:data="questionDifficultyData"
					:categories="categories"
					:height="questionChartHeight"
					:stacked="true"
					:orientation="horizontalBars"
					x-axis="label"
					:y-axis="['benar', 'salah']" />
				<p v-else class="text-sm text-muted py-6 text-center">
					Ujian ini tidak memiliki soal Pilihan Ganda.
				</p>
			</UCard>

			<UCard v-if="studentRankingData.length">
				<template #header>
					<div class="flex items-center gap-2">
						<UIcon name="i-lucide-trophy" class="size-4 text-muted" />
						<span class="font-semibold">Peringkat Siswa</span>
					</div>
				</template>
				<BarChart
					:data="studentRankingData"
					:categories="categories"
					:height="studentChartHeight"
					:stacked="true"
					:orientation="horizontalBars"
					x-axis="label"
					:y-axis="['benar', 'salah']" />
			</UCard>

			<div v-if="questionDifficultyData.length" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
				<UCard>
					<template #header>
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-smile" class="size-4 text-success" />
							<span class="font-semibold text-sm">5 Soal Termudah</span>
						</div>
					</template>
					<ul class="space-y-3 text-sm">
						<li v-for="q in easiestQuestions" :key="q.label">
							<div class="flex items-center justify-between mb-1">
								<span class="font-medium">{{ q.label }}</span>
								<span class="text-xs text-muted">{{ pct(q.benar, q.salah) }}% benar</span>
							</div>
							<UProgress :model-value="pct(q.benar, q.salah)" size="sm" color="success" />
						</li>
					</ul>
				</UCard>

				<UCard>
					<template #header>
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-frown" class="size-4 text-error" />
							<span class="font-semibold text-sm">5 Soal Tersulit</span>
						</div>
					</template>
					<ul class="space-y-3 text-sm">
						<li v-for="q in hardestQuestions" :key="q.label">
							<div class="flex items-center justify-between mb-1">
								<span class="font-medium">{{ q.label }}</span>
								<span class="text-xs text-muted">{{ pct(q.benar, q.salah) }}% benar</span>
							</div>
							<UProgress :model-value="pct(q.benar, q.salah)" size="sm" color="error" />
						</li>
					</ul>
				</UCard>

				<UCard>
					<template #header>
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-trending-up" class="size-4 text-success" />
							<span class="font-semibold text-sm">5 Siswa Nilai Tertinggi</span>
						</div>
					</template>
					<ul class="space-y-2 text-sm">
						<li v-for="(s, i) in topStudents" :key="s.label" class="flex items-center gap-2">
							<UBadge
								color="success"
								variant="subtle"
								size="sm"
								class="shrink-0 w-6 justify-center">
								{{ i + 1 }}
							</UBadge>
							<span class="truncate flex-1">{{ s.label }}</span>
							<span class="text-xs text-muted shrink-0">{{ pct(s.benar, s.salah) }}%</span>
						</li>
					</ul>
				</UCard>

				<UCard>
					<template #header>
						<div class="flex items-center gap-2">
							<UIcon name="i-lucide-trending-down" class="size-4 text-error" />
							<span class="font-semibold text-sm">5 Siswa Nilai Terendah</span>
						</div>
					</template>
					<ul class="space-y-2 text-sm">
						<li v-for="s in bottomStudents" :key="s.label" class="flex items-center gap-2">
							<UBadge
								color="error"
								variant="subtle"
								size="sm"
								class="shrink-0 w-6 justify-center">
								!
							</UBadge>
							<span class="truncate flex-1">{{ s.label }}</span>
							<span class="text-xs text-muted shrink-0">{{ pct(s.benar, s.salah) }}%</span>
						</li>
					</ul>
				</UCard>
			</div>
		</template>
	</div>
</template>

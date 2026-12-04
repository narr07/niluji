<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	// Reset Semua Data dengan dua konfirmasi: (1) daftar data yang dihapus + centang "saya mengerti",
	// (2) ketik RESET. Backend memeriksa frasa yang sama, menolak bila ada siswa yang sedang ujian,
	// dan membuat backup "sebelum reset" lebih dulu; bila backup gagal, tidak ada yang dihapus.

	interface ResetSummary {
		students: number
		questions: number
		questionTypes: number
		exams: number
		sessions: number
		classes: number
		subjects: number
	}
	interface ResetResult {
		backupFile: string
		removed: ResetSummary
	}

	const KONFIRMASI = "RESET";

	const open = ref(false);
	const langkah = ref<1 | 2 | 3>(1);
	const summary = ref<ResetSummary | null>(null);
	const loadingSummary = ref(false);
	const mengerti = ref(false);
	const ketikan = ref("");
	const resetting = ref(false);
	const errorText = ref("");
	const hasil = ref<ResetResult | null>(null);

	const pesan = (e: unknown) => (e instanceof Error ? e.message : String(e));

	const dihapus = computed(() => {
		const s = summary.value;
		if (!s) return [];
		return [
			{ label: "Data siswa", jumlah: s.students },
			{ label: "Soal di Bank Soal", jumlah: s.questions },
			{ label: "Jenis soal", jumlah: s.questionTypes },
			{ label: "Jadwal ujian", jumlah: s.exams },
			{ label: "Sesi, jawaban, dan nilai siswa", jumlah: s.sessions },
			{ label: "Data Kelas", jumlah: s.classes, catatan: "diisi ulang Kelas 4, 5, 6" },
			{ label: "Data Pelajaran", jumlah: s.subjects, catatan: "diisi ulang mapel bawaan" }
		];
	});
	const tetap = [
		"Data Sekolah (nama, NPSN, alamat, kepala sekolah)",
		"Pengaturan aplikasi dan token",
		"Daftar sekolah per gugus",
		"File gambar soal dan semua backup"
	];
	const totalHasil = computed(() => {
		const r = hasil.value?.removed;
		return r ? r.students + r.questions + r.exams + r.sessions : 0;
	});
	const judul = computed(() => {
		if (langkah.value === 3) return "Reset selesai";
		return langkah.value === 1 ? "Reset semua data? (langkah 1 dari 2)" : "Konfirmasi terakhir (langkah 2 dari 2)";
	});

	const buka = async () => {
		langkah.value = 1;
		mengerti.value = false;
		ketikan.value = "";
		errorText.value = "";
		hasil.value = null;
		summary.value = null;
		open.value = true;
		loadingSummary.value = true;
		try {
			summary.value = await invoke<ResetSummary>("reset_summary");
		} catch (e) {
			errorText.value = pesan(e);
		} finally {
			loadingSummary.value = false;
		}
	};

	const jalankan = async () => {
		if (ketikan.value.trim() !== KONFIRMASI) return;
		resetting.value = true;
		errorText.value = "";
		try {
			hasil.value = await invoke<ResetResult>("reset_all_data", { confirm: ketikan.value });
			langkah.value = 3;
		} catch (e) {
			errorText.value = pesan(e);
		} finally {
			resetting.value = false;
		}
	};

	// Semua halaman memuat ulang datanya dari database yang sudah kosong.
	const selesai = () => reloadNuxtApp({ force: true });
</script>

<template>
	<div>
		<UPageCard
			title="Reset Semua Data"
			description="Kosongkan data siswa, soal, jadwal, dan hasil ujian untuk memulai dari awal, misalnya di tahun ajaran baru. Backup lengkap dibuat otomatis lebih dulu, jadi data masih bisa dipulihkan."
			icon="i-lucide-rotate-ccw">
			<UButton
				icon="lucide:trash-2"
				color="error"
				variant="soft"
				size="sm"
				class="mt-3"
				@click="buka">
				Reset Semua Data...
			</UButton>
		</UPageCard>

		<UModal
			v-model:open="open"
			:title="judul"
			:dismissible="!resetting && langkah !== 3"
			:close="langkah !== 3">
			<template #body>
				<div v-if="langkah === 1" class="space-y-4 text-sm">
					<USkeleton v-if="loadingSummary" class="h-40 w-full" />
					<template v-else-if="summary">
						<div>
							<p class="font-medium text-highlighted mb-2">
								Data berikut akan dihapus dari aplikasi ini:
							</p>
							<div class="rounded-md border border-default divide-y divide-default">
								<div v-for="d in dihapus" :key="d.label" class="flex items-center justify-between gap-3 px-3 py-2">
									<span>
										{{ d.label }}
										<span v-if="d.catatan" class="text-xs text-muted">({{ d.catatan }})</span>
									</span>
									<UBadge color="error" variant="subtle">
										{{ d.jumlah }}
									</UBadge>
								</div>
							</div>
						</div>
						<div>
							<p class="font-medium text-highlighted mb-1">
								Yang tetap disimpan:
							</p>
							<p v-for="t in tetap" :key="t" class="text-muted flex items-start gap-2">
								<UIcon name="lucide:check" class="size-4 text-success mt-0.5 shrink-0" />
								{{ t }}
							</p>
						</div>
						<UAlert
							color="info"
							variant="subtle"
							icon="lucide:database-backup"
							title="Backup dibuat otomatis sebelum reset"
							description="Bila backup gagal dibuat, reset dibatalkan. Data bisa dikembalikan lewat Pulihkan dari backup, pilih jenis &quot;Sebelum reset&quot;." />
						<UCheckbox v-model="mengerti" label="Saya mengerti semua data di atas akan dihapus." />
					</template>
				</div>

				<div v-else-if="langkah === 2" class="space-y-3 text-sm">
					<p>
						Ketik <span class="font-mono font-semibold text-error">{{ KONFIRMASI }}</span> (huruf besar) untuk mereset semua data.
					</p>
					<UInput
						v-model="ketikan"
						size="lg"
						color="error"
						:placeholder="KONFIRMASI"
						autocomplete="off"
						autofocus
						class="w-full font-mono"
						@keydown.enter="jalankan" />
				</div>

				<div v-else-if="hasil" class="space-y-3 text-sm">
					<UAlert
						color="success"
						variant="subtle"
						icon="lucide:check-circle-2"
						:title="`${totalHasil} data siswa, soal, jadwal, dan sesi ujian sudah dihapus.`"
						:description="`Backup sebelum reset: ${hasil.backupFile}. Bila perlu, pulihkan dari Backup Database.`" />
					<p class="text-muted">
						Aplikasi akan dimuat ulang supaya semua halaman memakai data yang baru.
					</p>
				</div>

				<UAlert
					v-if="errorText"
					color="error"
					variant="subtle"
					icon="lucide:alert-circle"
					class="mt-4"
					:title="errorText" />
			</template>

			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<template v-if="langkah === 1">
						<UButton color="neutral" variant="ghost" @click="open = false">
							Batal
						</UButton>
						<UButton
							color="error"
							icon="lucide:arrow-right"
							:disabled="!summary || !mengerti"
							@click="langkah = 2">
							Lanjut
						</UButton>
					</template>
					<template v-else-if="langkah === 2">
						<UButton
							color="neutral"
							variant="ghost"
							:disabled="resetting"
							@click="langkah = 1">
							Kembali
						</UButton>
						<UButton
							color="error"
							icon="lucide:trash-2"
							:loading="resetting"
							:disabled="ketikan.trim() !== KONFIRMASI"
							@click="jalankan">
							Reset Sekarang
						</UButton>
					</template>
					<UButton v-else icon="lucide:refresh-cw" @click="selesai">
						Selesai
					</UButton>
				</div>
			</template>
		</UModal>
	</div>
</template>

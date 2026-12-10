<script lang="ts" setup>
	import type { RadioGroupItem, TableColumn } from "@nuxt/ui";
	import { invoke } from "@tauri-apps/api/core";

	// Pindah perangkat (laptop atau HP) di tengah minggu ujian lewat satu file .niluji
	// (src-tauri/src/pindah.rs dan gabung.rs). Isinya sama di desktop dan Android, jadi file dari
	// laptop bisa diambil di HP dan sebaliknya. Perangkat lama: simpan file. Perangkat baru:
	// gabungkan hasil ujiannya, atau ganti semua data bila perangkat itu belum dipakai.

	interface IsiData {
		sekolah: string
		siswa: number
		soal: number
		ujian: number
		sesi: number
	}

	interface FilePindahan {
		path: string
		nama: string
		ukuran: number
		gambar: number
		isi: IsiData
	}

	interface UjianGabung {
		judul: string
		mapel: string
		kelas: string | null
		jenis: string | null
		sesiSumber: number
		sesiBaru: number
		sesiSudahAda: number
		masalah: string | null
	}

	interface HasilGabung {
		file: string
		isiFile: IsiData
		isiLaptop: IsiData
		ujian: UjianGabung[]
		sesiBaru: number
		sesiSudahAda: number
		siswaBaru: number
		gambarDisalin: number
		gambarDiganti: number
		gambarHilang: number
		peringatan: string[]
	}

	interface HasilPulihkan {
		isi: IsiData
		gambar: number
		cadangan: string
	}

	type Cara = "gabung" | "ganti";

	const emit = defineEmits<{ selesai: [] }>();
	const toast = useToast();
	const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error));
	const formatSize = (bytes: number) => (bytes >= 1024 * 1024 ? `${(bytes / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`);
	const ringkas = (isi: IsiData) => `${isi.siswa} siswa, ${isi.soal} soal, ${isi.ujian} jadwal ujian, ${isi.sesi} hasil ujian`;
	const kosong = (isi: IsiData) => isi.siswa === 0 && isi.soal === 0 && isi.ujian === 0 && isi.sesi === 0;

	// ---------- Perangkat lama: simpan file pindahan ----------
	const simpanOpen = ref(false);
	const menyimpan = ref(false);
	const simpanError = ref("");
	const tersimpan = ref<FilePindahan>();

	const bukaSimpan = () => {
		simpanError.value = "";
		tersimpan.value = undefined;
		simpanOpen.value = true;
	};

	// Android tidak punya "tampilkan di folder"; file tersimpan di lokasi yang dipilih guru sendiri.
	const android = isAndroidApp();

	const simpanFile = async () => {
		simpanError.value = "";
		menyimpan.value = true;
		try {
			const hasil = await simpanBerkas({
				namaBawaan: await invoke<string>("pindah_nama_file"),
				filter: { name: "File pindahan NILUJI", extensions: ["niluji"] },
				buat: (path) => invoke<FilePindahan>("pindah_simpan", { path })
			});
			if (!hasil) return;
			tersimpan.value = hasil;
			emit("selesai");
		} catch (error) {
			simpanError.value = errorText(error);
		} finally {
			menyimpan.value = false;
		}
	};
	const tampilkanDiFolder = async () => {
		if (!tersimpan.value) return;
		try {
			await invoke("pindah_tampilkan", { path: tersimpan.value.path });
		} catch (error) {
			toast.add({ title: "Folder tidak bisa dibuka", description: errorText(error), icon: "lucide:x", color: "error" });
		}
	};

	// ---------- Perangkat baru: ambil dari file pindahan ----------
	const ambilOpen = ref(false);
	const path = ref("");
	const rencana = ref<HasilGabung>();
	const memeriksa = ref(false);
	const memproses = ref(false);
	const ambilError = ref("");
	const cara = ref<Cara>("gabung");
	const mengerti = ref(false);

	const laptopKosong = computed(() => (rencana.value ? kosong(rencana.value.isiLaptop) : false));
	const caraItems = computed<RadioGroupItem[]>(() => [
		{
			value: "gabung",
			label: laptopKosong.value ? "Gabungkan hasil ujian" : "Gabungkan hasil ujian (disarankan)",
			description: "Pilih bila perangkat ini sudah dipakai kelas lain. Hanya hasil ujian dari file yang ditambahkan; data perangkat ini tetap utuh."
		},
		{
			value: "ganti",
			label: laptopKosong.value ? "Pakai semua data dari file (disarankan)" : "Ganti semua data perangkat ini",
			description: "Pilih bila perangkat ini belum dipakai. Siswa, soal, jadwal, dan hasil ujian dari file dipindahkan seluruhnya."
		}
	]);

	const columns: TableColumn<UjianGabung>[] = [
		{ id: "ujian", header: "Ujian" },
		{ accessorKey: "sesiSumber", header: "Di file" },
		{ accessorKey: "sesiBaru", header: "Ditambahkan" },
		{ id: "status", header: "Keterangan" }
	];
	const dilewati = computed(() => rencana.value?.ujian.filter((u) => u.masalah).length ?? 0);
	const bisaLanjut = computed(() => {
		if (!rencana.value || memeriksa.value) return false;
		if (cara.value === "gabung") return rencana.value.sesiBaru > 0;
		return laptopKosong.value || mengerti.value;
	});

	const pilihFile = async () => {
		let picked: string | undefined;
		try {
			picked = await pilihBerkas({ filter: { name: "File pindahan NILUJI", extensions: ["niluji", "sqlite"] }, namaSementara: "pindahan.niluji" });
		} catch (error) {
			toast.add({ title: "File tidak bisa dibuka", description: errorText(error), icon: "lucide:x", color: "error" });
			return;
		}
		if (!picked) return;
		path.value = picked;
		rencana.value = undefined;
		ambilError.value = "";
		mengerti.value = false;
		ambilOpen.value = true;
		memeriksa.value = true;
		try {
			rencana.value = await invoke<HasilGabung>("gabung_hasil_rencana", { path: picked });
			cara.value = kosong(rencana.value.isiLaptop) ? "ganti" : "gabung";
		} catch (error) {
			ambilError.value = errorText(error);
		} finally {
			memeriksa.value = false;
		}
	};

	const lanjutkan = async () => {
		memproses.value = true;
		ambilError.value = "";
		try {
			if (cara.value === "gabung") {
				const hasil = await invoke<HasilGabung>("gabung_hasil", { path: path.value });
				ambilOpen.value = false;
				toast.add({
					title: "Hasil ujian digabungkan",
					description: `${hasil.sesiBaru} hasil ujian ditambahkan${hasil.siswaBaru ? `, ${hasil.siswaBaru} siswa baru` : ""}.`,
					icon: "lucide:check",
					color: "success"
				});
				emit("selesai");
			} else {
				const hasil = await invoke<HasilPulihkan>("pindah_pulihkan", { path: path.value });
				toast.add({ title: "Data dipindahkan", description: ringkas(hasil.isi), icon: "lucide:check", color: "success" });
				reloadNuxtApp({ force: true });
			}
		} catch (error) {
			ambilError.value = errorText(error);
		} finally {
			memproses.value = false;
		}
	};
</script>

<template>
	<div class="mt-4 space-y-2 border-t border-default pt-3">
		<p class="text-sm font-medium text-highlighted">
			Pindah laptop atau HP
		</p>
		<p class="text-xs text-muted">
			Untuk kelas yang harus pindah perangkat di tengah minggu ujian, dari laptop ke laptop, laptop ke HP, atau sebaliknya. Semua data dan hasil ujian dibawa dalam satu file.
		</p>
		<div class="flex flex-wrap gap-2">
			<UButton
				icon="lucide:hard-drive-download"
				variant="soft"
				size="sm"
				@click="bukaSimpan">
				Simpan untuk pindah perangkat
			</UButton>
			<UButton
				icon="lucide:hard-drive-upload"
				variant="soft"
				size="sm"
				:loading="memeriksa"
				@click="pilihFile">
				Ambil dari perangkat lain
			</UButton>
		</div>

		<!-- Perangkat lama -->
		<UModal
			v-model:open="simpanOpen"
			title="Simpan untuk pindah perangkat"
			:description="`Dikerjakan di ${android ? 'HP' : 'laptop'} lama, sebelum ujian dipindahkan.`"
			:dismissible="!menyimpan"
			:ui="{ content: 'max-w-lg' }">
			<template #body>
				<div v-if="!tersimpan" class="space-y-3">
					<ol class="list-decimal space-y-1.5 pl-5 text-sm">
						<li>Pastikan tidak ada siswa yang masih mengerjakan ujian. Bila sempat, selesaikan dulu penilaian esai.</li>
						<template v-if="android">
							<li>Klik <b>Simpan file</b>, pilih folder (mis. <b>Download</b> atau flashdisk OTG), lalu ketuk <b>Simpan</b>.</li>
							<li>Kirim file itu ke perangkat baru: lewat kabel, flashdisk, atau Google Drive.</li>
						</template>
						<template v-else>
							<li>Colokkan flashdisk.</li>
							<li>Klik <b>Simpan file</b>, pilih flashdisk di panel kiri jendela Simpan, lalu klik <b>Save</b>.</li>
						</template>
					</ol>
					<p class="text-xs text-muted">
						Namanya otomatis diawali <b>NILUJI pindahan</b>, jadi mudah dikenali walau ekstensi file tidak terlihat. Data perangkat ini juga dicadangkan sekalian.
					</p>
					<UAlert
						v-if="simpanError"
						color="error"
						variant="subtle"
						icon="lucide:circle-alert"
						title="Belum tersimpan"
						:description="simpanError" />
				</div>
				<div v-else class="space-y-3">
					<UAlert
						color="success"
						variant="subtle"
						icon="lucide:check"
						title="File pindahan tersimpan"
						:description="`${tersimpan.nama} (${formatSize(tersimpan.ukuran)}): ${ringkas(tersimpan.isi)}, ${tersimpan.gambar} gambar soal.`" />
					<p v-if="!android" class="font-mono text-xs text-muted break-all">
						{{ tersimpan.path }}
					</p>
					<div class="space-y-1 text-sm">
						<p class="font-medium text-highlighted">
							Di perangkat baru:
						</p>
						<ol class="list-decimal space-y-1 pl-5">
							<li>Pasang NILUJI di laptop, atau NILUJI Server di HP, dengan versi yang sama.</li>
							<li>Buka <b>Pengaturan › Backup & Reset › Ambil dari perangkat lain</b>.</li>
							<li>Pilih file <b>{{ tersimpan.nama.replace(/\.niluji$/, "") }}</b>.</li>
						</ol>
					</div>
				</div>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<template v-if="!tersimpan">
						<UButton
							color="neutral"
							variant="ghost"
							:disabled="menyimpan"
							@click="simpanOpen = false">
							Batal
						</UButton>
						<UButton icon="lucide:save" :loading="menyimpan" @click="simpanFile">
							Simpan file
						</UButton>
					</template>
					<template v-else>
						<UButton
							v-if="!android"
							color="neutral"
							variant="soft"
							icon="lucide:folder-open"
							@click="tampilkanDiFolder">
							Tampilkan di folder
						</UButton>
						<UButton @click="simpanOpen = false">
							Selesai
						</UButton>
					</template>
				</div>
			</template>
		</UModal>

		<!-- Perangkat baru -->
		<UModal
			v-model:open="ambilOpen"
			title="Ambil dari perangkat lain"
			:description="rencana && !android ? rencana.file : undefined"
			:dismissible="!memproses"
			:ui="{ content: 'max-w-3xl' }">
			<template #body>
				<div class="space-y-3">
					<div v-if="memeriksa" class="space-y-2">
						<USkeleton class="h-6 w-2/3" />
						<USkeleton class="h-32 w-full" />
					</div>

					<template v-if="rencana">
						<div class="grid gap-2 sm:grid-cols-2">
							<UCard :ui="{ body: 'p-3 sm:p-3' }">
								<p class="text-xs text-muted">
									Isi file
								</p>
								<p class="text-sm font-medium text-highlighted">
									{{ rencana.isiFile.sekolah || "-" }}
								</p>
								<p class="text-xs">
									{{ ringkas(rencana.isiFile) }}
								</p>
							</UCard>
							<UCard :ui="{ body: 'p-3 sm:p-3' }">
								<p class="text-xs text-muted">
									Perangkat ini
								</p>
								<p class="text-sm font-medium text-highlighted">
									{{ laptopKosong ? "Belum dipakai" : (rencana.isiLaptop.sekolah || "-") }}
								</p>
								<p class="text-xs">
									{{ ringkas(rencana.isiLaptop) }}
								</p>
							</UCard>
						</div>

						<URadioGroup v-model="cara" :items="caraItems" variant="card" />

						<template v-if="cara === 'gabung'">
							<UAlert
								v-if="rencana.sesiBaru > 0"
								color="primary"
								variant="subtle"
								icon="lucide:info"
								:title="`${rencana.sesiBaru} hasil ujian akan ditambahkan`"
								:description="`${rencana.siswaBaru} siswa baru. ${rencana.sesiSudahAda} hasil sudah ada di perangkat ini dan tidak diubah. Cadangan dibuat otomatis lebih dulu.`" />
							<UEmpty
								v-else
								icon="lucide:check-check"
								title="Tidak ada hasil baru untuk digabungkan"
								:description="rencana.ujian.length ? 'Semua hasil di file ini sudah ada di perangkat ini, atau ujiannya belum bisa dicocokkan (lihat keterangan).' : 'File ini belum berisi hasil ujian.'" />
							<UTable
								v-if="rencana.ujian.length"
								:data="rencana.ujian"
								:columns="columns"
								class="max-h-72">
								<template #ujian-cell="{ row }">
									<p class="font-medium text-highlighted">
										{{ row.original.mapel }}
									</p>
									<p class="text-xs text-muted">
										Kelas {{ row.original.kelas ?? "-" }} · {{ row.original.jenis ?? row.original.judul }}
									</p>
								</template>
								<template #status-cell="{ row }">
									<p v-if="row.original.masalah" class="max-w-xs whitespace-normal text-xs text-warning">
										{{ row.original.masalah }}
									</p>
									<UBadge
										v-else-if="row.original.sesiBaru"
										color="success"
										variant="subtle"
										label="Siap" />
									<UBadge
										v-else
										color="neutral"
										variant="subtle"
										label="Sudah ada" />
								</template>
							</UTable>
							<UAlert
								v-if="dilewati"
								color="warning"
								variant="subtle"
								icon="lucide:triangle-alert"
								:title="`${dilewati} ujian dilewati`"
								description="Tarik Paket Sekolah kelas yang sama di perangkat ini dulu, lalu ambil file ini lagi. Hasil yang sudah masuk tidak akan tergandakan." />
							<UAlert
								v-for="pesan in rencana.peringatan"
								:key="pesan"
								color="warning"
								variant="subtle"
								icon="lucide:triangle-alert"
								:description="pesan" />
						</template>

						<template v-else>
							<UAlert
								v-if="!laptopKosong"
								color="error"
								variant="subtle"
								icon="lucide:triangle-alert"
								title="Data perangkat ini akan diganti"
								:description="`${ringkas(rencana.isiLaptop)} di perangkat ini diganti dengan isi file. Cadangan dibuat otomatis lebih dulu dan bisa dikembalikan lewat Pulihkan › Sebelum perubahan. Bila perangkat ini dipakai kelas lain, pilih Gabungkan.`" />
							<UCheckbox
								v-if="!laptopKosong"
								v-model="mengerti"
								label="Saya mengerti data perangkat ini akan diganti" />
							<UAlert
								v-else
								color="primary"
								variant="subtle"
								icon="lucide:info"
								title="Semua data dari file akan dipakai di perangkat ini"
								description="Setelah selesai, aplikasi dimuat ulang. Siswa menyambung lagi lewat QR baru karena alamat perangkatnya berbeda." />
						</template>
					</template>

					<UAlert
						v-if="ambilError"
						color="error"
						variant="subtle"
						icon="lucide:circle-alert"
						title="Tidak bisa diproses"
						:description="ambilError" />
				</div>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton
						color="neutral"
						variant="ghost"
						:disabled="memproses"
						@click="ambilOpen = false">
						Batal
					</UButton>
					<UButton
						:icon="cara === 'gabung' ? 'lucide:git-merge' : 'lucide:hard-drive-upload'"
						:color="cara === 'ganti' && !laptopKosong ? 'error' : 'primary'"
						:loading="memproses"
						:disabled="!bisaLanjut"
						@click="lanjutkan">
						{{ cara === "gabung" ? "Gabungkan" : "Pindahkan data" }}
					</UButton>
				</div>
			</template>
		</UModal>
	</div>
</template>

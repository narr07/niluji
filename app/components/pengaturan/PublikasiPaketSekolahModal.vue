<script lang="ts" setup>
	import type { Katalog } from "~/composables/useBankSoalGugus";
	import type { JadwalPaket, MapelPaket, PaketSekolahEntry, SiswaPaket } from "~/composables/usePaketSekolah";
	import { invoke } from "@tauri-apps/api/core";
	import { SUMBER_SISWA_CSV } from "~/utils/sumberSiswa";

	// Khusus admin: menerbitkan paket sekolah (soal per mapel dan jadwal) untuk semua sekolah di satu
	// gugus sekaligus. Daftar sekolah dan jumlah siswa dibaca langsung dari Google Sheet data siswa,
	// jadi admin tidak perlu menarik siswa semua sekolah ke database dulu. Data siswa tidak ikut
	// diterbitkan; NILUJI di sekolah mengambilnya dari Google Sheet yang sama saat paket ditarik.

	const props = defineProps<{ open: boolean }>();
	const emit = defineEmits<{ "update:open": [value: boolean] }>();
	const openModel = computed({
		get: () => props.open,
		set: (value) => emit("update:open", value)
	});

	interface Rencana {
		sekolah: string
		kelas: string
		folder: string
		menggantikan: boolean
		mapel: MapelPaket[]
		jadwal: JadwalPaket[]
		siswa: SiswaPaket[]
		peringatan: string[]
	}

	interface SekolahGugus {
		sekolah: string
		kecamatan: string
		gugus: string
	}

	interface ExamRecord {
		class: string | null
		jenis: string | null
	}

	const toast = useToast();
	const errorText = (e: unknown) => (e instanceof Error ? e.message : String(e));
	const urut = (a: string, b: string) => a.localeCompare(b, "id", { numeric: true });

	const tokenTersimpan = ref(false);
	const katalog = ref<Katalog | null>(null);
	const loading = ref(false);
	const loadError = ref("");

	const schools = ref<string[]>([]);
	const classes = ref<string[]>([]);
	const exams = ref<ExamRecord[]>([]);

	// ---------- Sekolah per gugus (diatur sekali) ----------
	const aturOpen = ref(false);
	const daftarSekolah = ref<SekolahGugus[]>([]);
	const savingDaftar = ref(false);
	const daftarError = ref("");

	// ---------- Publikasi ----------
	const kecamatanId = ref("");
	const gugusId = ref("");
	const kelasDipilih = ref<string[]>([]);
	const jenis = ref("");
	const sekolahDipilih = ref(new Set<string>());

	const rencana = ref<Rencana[]>([]);
	const rencanaDipilih = ref(new Set<string>());
	const checking = ref(false);
	const publishing = ref(false);
	const publishError = ref("");
	const deleting = ref("");

	const kecamatan = computed(() => katalog.value?.kecamatan.find((k) => k.id === kecamatanId.value));
	const kecamatanItems = computed(() => (katalog.value?.kecamatan ?? []).map((k) => ({ label: k.nama, value: k.id })));
	const gugusItems = computed(() => (kecamatan.value?.gugus ?? []).map((g) => ({ label: g.nama, value: g.id })));
	// Nilai kosong tidak boleh dipakai item pilihan, jadi "belum diatur" memakai penanda sendiri.
	const TANPA_GUGUS = "-";
	const gugusPilihan = computed(() => [{ label: "Belum diatur", value: TANPA_GUGUS }, ...gugusItems.value]);
	const gugusNama = (id: string) => kecamatan.value?.gugus.find((g) => g.id === id)?.nama ?? id;
	const kelasItems = computed(() => classes.value.map((k) => ({ label: `Kelas ${k}`, value: k })));
	const jenisItems = computed(() => {
		const kelas = kelasDipilih.value.length ? kelasDipilih.value : classes.value;
		return [...new Set(exams.value.filter((e) => e.class && kelas.includes(e.class)).map((e) => e.jenis?.trim()).filter((j): j is string => Boolean(j)))].sort(urut);
	});

	const sekolahGugus = computed(() =>
		daftarSekolah.value.filter((s) => s.kecamatan === kecamatanId.value && s.gugus === gugusId.value).sort((a, b) => urut(a.sekolah, b.sekolah))
	);
	const belumDiatur = computed(() => schools.value.filter((nama) => !daftarSekolah.value.some((s) => s.sekolah.toLowerCase() === nama.toLowerCase() && s.gugus)).length);
	const terbit = computed(() => (katalog.value?.paketSekolah ?? []).filter((p) => p.kecamatan === kecamatanId.value && p.gugus === gugusId.value));

	const kunci = (r: { sekolah: string, kelas: string }) => `${r.sekolah}|${r.kelas}`;
	const rencanaTerpilih = computed(() => rencana.value.filter((r) => rencanaDipilih.value.has(kunci(r))));
	const bisaPeriksa = computed(() => Boolean(kecamatanId.value && gugusId.value && kelasDipilih.value.length && jenis.value && sekolahDipilih.value.size));

	// Sekolah di gugus terpilih langsung tercentang semua.
	watch(sekolahGugus, (list) => {
		sekolahDipilih.value = new Set(list.map((s) => s.sekolah));
	});
	watch(jenisItems, (items) => {
		if (!items.includes(jenis.value)) jenis.value = items.find((j) => /sas/i.test(j)) ?? items[0] ?? "";
	});
	watch([gugusId, kelasDipilih, jenis, sekolahDipilih], () => {
		rencana.value = [];
	}, { deep: true });

	const load = async () => {
		loading.value = true;
		loadError.value = "";
		try {
			const status = await invoke<{ tokenTersimpan: boolean }>("bank_soal_status");
			tokenTersimpan.value = status.tokenTersimpan;
			[schools.value, classes.value, exams.value, daftarSekolah.value] = await Promise.all([
				invoke<string[]>("list_schools_from_source", { csvUrl: SUMBER_SISWA_CSV }).catch((e) => {
					throw new Error(`Gagal membaca daftar sekolah dari Google Sheet: ${errorText(e)} Pastikan terhubung ke internet.`);
				}),
				invoke<string[]>("list_classes"),
				invoke<ExamRecord[]>("list_exams"),
				invoke<SekolahGugus[]>("paket_sekolah_daftar_sekolah")
			]);
			if (!tokenTersimpan.value) return;
			katalog.value = await invoke<Katalog>("bank_soal_katalog_terbaru");
			if (!kecamatanId.value) kecamatanId.value = katalog.value.kecamatan[0]?.id ?? "";
		} catch (e) {
			loadError.value = errorText(e);
		} finally {
			loading.value = false;
		}
	};

	watch(() => props.open, (isOpen) => {
		if (!isOpen) return;
		publishError.value = "";
		rencana.value = [];
		void load();
	}, { immediate: true });

	// ---------- Atur sekolah per gugus ----------
	const barisAtur = ref<SekolahGugus[]>([]);
	const cariSekolah = ref("");
	const barisTampil = computed(() => {
		const q = cariSekolah.value.trim().toLowerCase();
		return q ? barisAtur.value.filter((s) => s.sekolah.toLowerCase().includes(q)) : barisAtur.value;
	});
	const bukaAtur = () => {
		daftarError.value = "";
		cariSekolah.value = "";
		barisAtur.value = [...schools.value].sort(urut).map((nama) => {
			const ada = daftarSekolah.value.find((s) => s.sekolah.toLowerCase() === nama.toLowerCase() && s.kecamatan === kecamatanId.value);
			return { sekolah: nama, kecamatan: kecamatanId.value, gugus: ada?.gugus ?? "" };
		});
		aturOpen.value = true;
	};

	const simpanAtur = async () => {
		savingDaftar.value = true;
		daftarError.value = "";
		try {
			await invoke("paket_sekolah_simpan_sekolah", { daftar: barisAtur.value });
			daftarSekolah.value = await invoke<SekolahGugus[]>("paket_sekolah_daftar_sekolah");
			aturOpen.value = false;
			toast.add({ title: "Daftar sekolah per gugus disimpan", icon: "lucide:check", color: "success" });
		} catch (e) {
			daftarError.value = errorText(e);
		} finally {
			savingDaftar.value = false;
		}
	};

	// ---------- Periksa & publikasi ----------
	const permintaan = (list: { sekolah: string, kelas: string }[]) =>
		list.map((r) => ({ kecamatan: kecamatanId.value, gugus: gugusId.value, sekolah: r.sekolah, kelas: r.kelas, jenis: jenis.value }));

	const periksa = async () => {
		checking.value = true;
		publishError.value = "";
		try {
			const kombinasi = [...sekolahDipilih.value].sort(urut).flatMap((sekolah) => [...kelasDipilih.value].sort(urut).map((kelas) => ({ sekolah, kelas })));
			rencana.value = await invoke<Rencana[]>("paket_sekolah_rencana", { csvUrl: SUMBER_SISWA_CSV, reqs: permintaan(kombinasi) });
			// Paket tanpa siswa tidak dicentang: biasanya sekolah itu tidak punya kelas tersebut.
			rencanaDipilih.value = new Set(rencana.value.filter((r) => r.siswa.length).map(kunci));
		} catch (e) {
			publishError.value = errorText(e);
		} finally {
			checking.value = false;
		}
	};

	const toggleRencana = (r: Rencana, value: boolean | "indeterminate") => {
		const next = new Set(rencanaDipilih.value);
		if (value === true) next.add(kunci(r));
		else next.delete(kunci(r));
		rencanaDipilih.value = next;
	};

	const publikasikan = async () => {
		if (!rencanaTerpilih.value.length) return;
		publishing.value = true;
		publishError.value = "";
		try {
			const hasil = await invoke<{ paket: number, menggantikan: number }>("paket_sekolah_publikasikan", {
				csvUrl: SUMBER_SISWA_CSV,
				reqs: permintaan(rencanaTerpilih.value)
			});
			toast.add({
				title: `${hasil.paket} paket dipublikasikan`,
				description: hasil.menggantikan ? `${hasil.menggantikan} di antaranya memperbarui paket lama.` : `${jenis.value} untuk ${gugusNama(gugusId.value)}.`,
				icon: "lucide:check",
				color: "success"
			});
			rencana.value = [];
			katalog.value = await invoke<Katalog>("bank_soal_katalog_terbaru");
		} catch (e) {
			publishError.value = errorText(e);
		} finally {
			publishing.value = false;
		}
	};

	const hapus = async (target: PaketSekolahEntry) => {
		deleting.value = target.folder;
		try {
			katalog.value = await invoke<Katalog>("paket_sekolah_hapus", { folder: target.folder });
			toast.add({ title: "Paket dihapus", description: `${target.jenis} Kelas ${target.kelas} ${target.sekolah}`, icon: "lucide:check", color: "success" });
		} catch (e) {
			publishError.value = errorText(e);
		} finally {
			deleting.value = "";
		}
	};

	const toggleSekolah = (nama: string, value: boolean | "indeterminate") => {
		const next = new Set(sekolahDipilih.value);
		if (value === true) next.add(nama);
		else next.delete(nama);
		sekolahDipilih.value = next;
	};
	const jumlahSoal = (r: Rencana) => r.mapel.reduce((n, m) => n + m.pg + m.esai, 0);
</script>

<template>
	<UModal
		v-model:open="openModel"
		title="Publikasikan Paket Sekolah"
		description="Siswa, soal per mapel, dan jadwal untuk semua sekolah di satu gugus sekaligus. Guru menariknya lewat Pengaturan › Tarik Paket Sekolah."
		:ui="{ content: 'max-w-4xl' }">
		<template #body>
			<div v-if="loading" class="py-10 text-center text-muted">
				Memuat...
			</div>
			<div v-else class="space-y-5">
				<UAlert
					v-if="loadError"
					color="error"
					variant="subtle"
					:title="loadError" />
				<UAlert
					v-if="!tokenTersimpan"
					color="warning"
					variant="subtle"
					icon="lucide:key-round"
					title="Simpan token pembuat soal dulu"
					description="Buka Publikasikan Bank Soal Gugus, simpan token GitHub dan daftar gugus, lalu kembali ke sini." />
				<UAlert
					v-else-if="!kecamatanItems.length"
					color="warning"
					variant="subtle"
					title="Daftar kecamatan dan gugus belum ada"
					description="Isi dulu di Publikasikan Bank Soal Gugus › Kecamatan dan gugus." />

				<template v-if="tokenTersimpan && kecamatanItems.length">
					<!-- Sekolah per gugus -->
					<div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-default p-3">
						<div class="text-sm">
							<p class="font-medium">
								Sekolah per gugus
							</p>
							<p class="text-muted">
								{{ daftarSekolah.length }} sekolah sudah punya gugus<template v-if="belumDiatur">
									, {{ belumDiatur }} belum diatur
								</template>.
							</p>
						</div>
						<UButton
							icon="lucide:list-checks"
							variant="soft"
							@click="bukaAtur">
							Atur gugus sekolah
						</UButton>
					</div>

					<div class="grid gap-4 sm:grid-cols-2">
						<UFormField v-if="kecamatanItems.length > 1" label="Kecamatan">
							<USelectMenu
								v-model="kecamatanId"
								:items="kecamatanItems"
								value-key="value"
								class="w-full" />
						</UFormField>
						<UFormField label="Gugus">
							<USelectMenu
								v-model="gugusId"
								:items="gugusItems"
								value-key="value"
								placeholder="Pilih gugus"
								class="w-full" />
						</UFormField>
						<UFormField label="Kelas">
							<USelectMenu
								v-model="kelasDipilih"
								:items="kelasItems"
								value-key="value"
								multiple
								placeholder="Pilih satu atau beberapa kelas"
								class="w-full" />
						</UFormField>
						<UFormField label="Jenis ujian" help="Dari jadwal di Kelola Ujian.">
							<USelectMenu
								v-model="jenis"
								:items="jenisItems"
								placeholder="Pilih jenis ujian"
								class="w-full" />
						</UFormField>
					</div>

					<div v-if="gugusId" class="space-y-2">
						<p class="text-sm font-medium">
							Sekolah di {{ gugusNama(gugusId) }} ({{ sekolahDipilih.size }} dari {{ sekolahGugus.length }} dipilih)
						</p>
						<p v-if="!sekolahGugus.length" class="text-sm text-muted">
							Belum ada sekolah di gugus ini. Klik Atur gugus sekolah.
						</p>
						<div class="grid gap-2 sm:grid-cols-2">
							<label
								v-for="s in sekolahGugus"
								:key="s.sekolah"
								class="flex items-center gap-2 rounded-md border border-default px-3 py-2 text-sm cursor-pointer">
								<UCheckbox :model-value="sekolahDipilih.has(s.sekolah)" @update:model-value="toggleSekolah(s.sekolah, $event)" />
								{{ s.sekolah }}
							</label>
						</div>
					</div>

					<div class="flex justify-end">
						<UButton
							icon="lucide:search-check"
							variant="soft"
							:loading="checking"
							:disabled="!bisaPeriksa"
							@click="periksa">
							Periksa isi paket
						</UButton>
					</div>

					<div v-if="rencana.length" class="space-y-3">
						<div class="overflow-x-auto rounded-lg border border-default">
							<table class="w-full text-sm">
								<thead class="bg-elevated/50 text-left">
									<tr>
										<th class="p-2" />
										<th class="p-2">
											Sekolah
										</th>
										<th class="p-2">
											Kelas
										</th>
										<th class="p-2 text-center">
											Siswa
										</th>
										<th class="p-2 text-center">
											Soal
										</th>
										<th class="p-2 text-center">
											Jadwal
										</th>
										<th class="p-2">
											Catatan
										</th>
									</tr>
								</thead>
								<tbody>
									<tr v-for="r in rencana" :key="kunci(r)" class="border-t border-default align-top">
										<td class="p-2">
											<UCheckbox :model-value="rencanaDipilih.has(kunci(r))" @update:model-value="toggleRencana(r, $event)" />
										</td>
										<td class="p-2">
											{{ r.sekolah }}
										</td>
										<td class="p-2">
											{{ r.kelas }}
										</td>
										<td class="p-2 text-center">
											{{ r.siswa.length }}
										</td>
										<td class="p-2 text-center">
											{{ jumlahSoal(r) }} <span class="text-muted">({{ r.mapel.length }} mapel)</span>
										</td>
										<td class="p-2 text-center">
											{{ r.jadwal.length }}
										</td>
										<td class="p-2 text-xs">
											<span v-if="r.menggantikan" class="text-muted">Memperbarui paket lama. </span>
											<span v-for="p in r.peringatan" :key="p" class="block text-warning">{{ p }}</span>
										</td>
									</tr>
								</tbody>
							</table>
						</div>
						<div class="flex flex-wrap items-center justify-between gap-3">
							<p class="text-xs text-muted">
								Yang diterbitkan hanya soal dan jadwal. Siswa diambil sekolah dari Google Sheet saat menarik paket, dengan NPSN sekolahnya.
							</p>
							<UButton
								icon="lucide:upload-cloud"
								:loading="publishing"
								:disabled="!rencanaTerpilih.length"
								@click="publikasikan">
								Publikasikan {{ rencanaTerpilih.length }} paket
							</UButton>
						</div>
					</div>

					<UAlert
						v-if="publishError"
						color="error"
						variant="subtle"
						:title="publishError" />

					<section v-if="terbit.length" class="space-y-2">
						<h3 class="font-semibold text-highlighted">
							Sudah terbit di {{ gugusNama(gugusId) }}
						</h3>
						<div
							v-for="p in terbit"
							:key="p.folder"
							class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-default p-2 text-sm">
							<span>
								<b>{{ p.sekolah }}</b> · Kelas {{ p.kelas }} · {{ p.jenis }}
								<span class="text-muted">({{ p.siswa }} siswa, {{ p.mapel }} mapel, {{ p.jadwal }} jadwal)</span>
							</span>
							<UButton
								size="xs"
								color="error"
								variant="ghost"
								icon="lucide:trash-2"
								:loading="deleting === p.folder"
								@click="hapus(p)">
								Hapus
							</UButton>
						</div>
					</section>
				</template>
			</div>
		</template>
	</UModal>

	<UModal
		v-model:open="aturOpen"
		title="Sekolah per gugus"
		description="Sekolah diambil dari Google Sheet data siswa. Pilih gugus tiap sekolah; cukup sekali, tersimpan di komputer ini."
		:ui="{ content: 'max-w-3xl' }">
		<template #body>
			<div class="space-y-3">
				<p v-if="!barisAtur.length" class="text-sm text-muted">
					Google Sheet data siswa belum berisi sekolah.
				</p>
				<UInput
					v-else
					v-model="cariSekolah"
					icon="lucide:search"
					placeholder="Cari sekolah..."
					class="w-full" />
				<div
					v-for="s in barisTampil"
					:key="s.sekolah"
					class="grid items-center gap-2 sm:grid-cols-[1fr_14rem]">
					<span class="text-sm">{{ s.sekolah }}</span>
					<USelectMenu
						:model-value="s.gugus || TANPA_GUGUS"
						:items="gugusPilihan"
						value-key="value"
						class="w-full"
						@update:model-value="s.gugus = $event === TANPA_GUGUS ? '' : $event" />
				</div>
				<UAlert
					v-if="daftarError"
					color="error"
					variant="subtle"
					:title="daftarError" />
			</div>
		</template>
		<template #footer>
			<div class="flex w-full justify-end gap-2">
				<UButton color="neutral" variant="ghost" @click="aturOpen = false">
					Batal
				</UButton>
				<UButton icon="lucide:save" :loading="savingDaftar" @click="simpanAtur">
					Simpan
				</UButton>
			</div>
		</template>
	</UModal>
</template>

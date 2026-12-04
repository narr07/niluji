<script lang="ts" setup>
	import type { Katalog } from "~/composables/useBankSoalGugus";
	import type { HasilTarik, PaketSekolahEntry, PaketTerbuka } from "~/composables/usePaketSekolah";
	import { invoke } from "@tauri-apps/api/core";
	import { open as openUrl } from "@tauri-apps/plugin-shell";
	import { fetchKatalog } from "~/composables/useBankSoalGugus";
	import { bukaPaketSekolah, tarikPaketSekolah } from "~/composables/usePaketSekolah";

	// Guru menarik satu paket dari admin: siswa (dari Google Sheet), soal per mapel, dan jadwal ujian
	// sekaligus. Guru wajib mengetik NPSN sekolahnya, dan NPSN itu harus sama dengan NPSN di
	// Data Sekolah aplikasi ini.

	// Paket sekolah disiapkan admin; sekolah yang ingin memakainya menghubungi kontak ini.
	const KONTAK_PAKET = "dinar@permadi.dev";
	const emailKontak = () => openUrl(`mailto:${KONTAK_PAKET}?subject=${encodeURIComponent("Paket Sekolah NILUJI")}`);

	const toast = useToast();
	const errorText = (e: unknown) => (e instanceof Error ? e.message : String(e));

	const katalog = ref<Katalog | null>(null);
	const loading = ref(false);
	const loadError = ref("");

	const kecamatanId = ref("");
	const gugusId = ref("");
	const sekolah = ref("");
	const kelas = ref("");
	const jenis = ref("");
	const npsn = ref("");
	const npsnBelumDiisi = ref(false);

	const paket = ref<PaketTerbuka | null>(null);
	const opening = ref(false);
	const openError = ref("");

	const pulling = ref(false);
	const progres = ref(0);
	const progresTeks = ref("");
	const hasil = ref<HasilTarik | null>(null);
	const confirmOpen = ref(false);

	const urut = (a: string, b: string) => a.localeCompare(b, "id", { numeric: true });
	const unik = (values: string[]) => [...new Set(values)].sort(urut);

	const kecamatan = computed(() => katalog.value?.kecamatan.find((k) => k.id === kecamatanId.value));
	const kecamatanItems = computed(() => (katalog.value?.kecamatan ?? []).map((k) => ({ label: k.nama, value: k.id })));
	const gugusItems = computed(() => (kecamatan.value?.gugus ?? []).map((g) => ({ label: g.nama, value: g.id })));
	const diGugus = computed(() => (katalog.value?.paketSekolah ?? []).filter((p) => p.kecamatan === kecamatanId.value && p.gugus === gugusId.value));
	const sekolahItems = computed(() => unik(diGugus.value.map((p) => p.sekolah)));
	const diSekolah = computed(() => diGugus.value.filter((p) => p.sekolah === sekolah.value));
	const kelasItems = computed(() => unik(diSekolah.value.map((p) => p.kelas)).map((k) => ({ label: `Kelas ${k}`, value: k })));
	const jenisItems = computed(() => unik(diSekolah.value.filter((p) => p.kelas === kelas.value).map((p) => p.jenis)));
	const entry = computed<PaketSekolahEntry | undefined>(() => diSekolah.value.find((p) => p.kelas === kelas.value && p.jenis === jenis.value));

	// Pilihan berikutnya otomatis terisi bila hanya ada satu.
	const pilihSatu = <T extends string>(target: Ref<string>, items: T[]) => {
		if (!items.includes(target.value as T)) target.value = items.length === 1 ? items[0]! : "";
	};
	watch(gugusItems, (items) => pilihSatu(gugusId, items.map((i) => i.value)));
	watch(sekolahItems, (items) => pilihSatu(sekolah, items));
	watch(kelasItems, (items) => pilihSatu(kelas, items.map((i) => i.value)));
	watch(jenisItems, (items) => pilihSatu(jenis, items));
	watch([entry, npsn], () => {
		paket.value = null;
		hasil.value = null;
		openError.value = "";
		npsnBelumDiisi.value = false;
	});

	const load = async () => {
		loading.value = true;
		loadError.value = "";
		try {
			const [k, pilihan] = await Promise.all([
				fetchKatalog(),
				invoke<{ kecamatan: string | null, gugus: string | null }>("bank_soal_pilihan_sekolah").catch(() => null)
			]);
			katalog.value = k;
			kecamatanId.value = pilihan?.kecamatan && k.kecamatan.some((x) => x.id === pilihan.kecamatan) ? pilihan.kecamatan : (k.kecamatan[0]?.id ?? "");
			await nextTick();
			if (pilihan?.gugus && gugusItems.value.some((g) => g.value === pilihan.gugus)) gugusId.value = pilihan.gugus;
		} catch (e) {
			loadError.value = `${errorText(e)} Pastikan komputer terhubung ke internet.`;
		} finally {
			loading.value = false;
		}
	};
	onMounted(load);

	const npsnValid = computed(() => /^\d{8}$/.test(npsn.value.trim()));

	// NPSN yang diketik guru harus sama dengan NPSN di Data Sekolah. Data Sekolah dibaca ulang
	// setiap kali agar perubahan di halaman itu langsung berlaku.
	const buka = async () => {
		if (!entry.value) return;
		openError.value = "";
		npsnBelumDiisi.value = false;
		hasil.value = null;
		if (!npsnValid.value) {
			openError.value = "NPSN harus 8 digit angka.";
			return;
		}
		opening.value = true;
		try {
			const sekolahIni = await invoke<{ npsn: string | null }>("get_school");
			const npsnSekolah = (sekolahIni.npsn ?? "").trim();
			if (!npsnSekolah) {
				npsnBelumDiisi.value = true;
				openError.value = "NPSN di Data Sekolah belum diisi. Isi dulu di Pengaturan › Data Sekolah, lalu coba lagi.";
				return;
			}
			if (npsnSekolah !== npsn.value.trim()) {
				openError.value = "NPSN tidak sama dengan NPSN di Data Sekolah. Periksa kembali NPSN yang Anda ketik.";
				return;
			}
			paket.value = await bukaPaketSekolah(entry.value);
		} catch (e) {
			openError.value = errorText(e);
		} finally {
			opening.value = false;
		}
	};

	const tarik = async () => {
		if (!paket.value) return;
		confirmOpen.value = false;
		pulling.value = true;
		hasil.value = null;
		try {
			hasil.value = await tarikPaketSekolah(paket.value, (teks, persen) => {
				progresTeks.value = teks;
				progres.value = persen;
			});
			toast.add({
				title: "Paket berhasil ditarik",
				description: `${hasil.value.siswa} siswa, ${hasil.value.soal} soal, ${hasil.value.jadwalBaru + hasil.value.jadwalDiperbarui} jadwal.`,
				icon: "lucide:check",
				color: hasil.value.peringatan.length ? "warning" : "success"
			});
		} catch (e) {
			openError.value = errorText(e);
		} finally {
			pulling.value = false;
		}
	};

	const tanggal = (detik: number | null) =>
		detik ? new Date(detik * 1000).toLocaleString("id-ID", { weekday: "long", day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" }) : "-";
	const rombelRingkas = computed(() => {
		const hitung = new Map<string, number>();
		for (const s of paket.value?.siswa ?? []) hitung.set(s.rombel || "", (hitung.get(s.rombel || "") ?? 0) + 1);
		return [...hitung.entries()].sort((a, b) => urut(a[0], b[0])).map(([r, n]) => (r ? `Rombel ${r}: ${n}` : `Tanpa rombel: ${n}`));
	});
</script>

<template>
	<div class="space-y-4">
		<UPageCard
			title="Tarik Paket Sekolah"
			description="Ambil siswa, soal per mata pelajaran, dan jadwal ujian yang sudah disiapkan admin, sekali jalan. Butuh internet hanya saat menarik."
			icon="i-lucide-package">
			<UAlert
				color="neutral"
				variant="subtle"
				icon="lucide:mail"
				class="mb-4"
				title="Ingin mengimpor paket sekolah?"
				:description="`Paket soal dan jadwal ujian disiapkan oleh admin. Untuk mengimpor paket ke sekolah Anda, hubungi ${KONTAK_PAKET}.`"
				:actions="[{ label: 'Kirim email', icon: 'lucide:mail', color: 'neutral', variant: 'outline', onClick: emailKontak }]" />
			<div v-if="loading" class="py-6 text-center text-muted">
				Memuat daftar paket...
			</div>
			<UAlert
				v-else-if="loadError"
				color="error"
				variant="subtle"
				:title="loadError"
				:actions="[{ label: 'Coba lagi', icon: 'lucide:refresh-cw', onClick: load }]" />
			<div v-else class="space-y-4">
				<div class="grid gap-4 sm:grid-cols-2">
					<UFormField label="Kecamatan">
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
					<UFormField label="Sekolah">
						<USelectMenu
							v-model="sekolah"
							:items="sekolahItems"
							:placeholder="gugusId && !sekolahItems.length ? 'Belum ada paket di gugus ini' : 'Pilih sekolah'"
							class="w-full" />
					</UFormField>
					<UFormField label="Kelas">
						<USelectMenu
							v-model="kelas"
							:items="kelasItems"
							value-key="value"
							placeholder="Pilih kelas"
							class="w-full" />
					</UFormField>
					<UFormField label="Jenis ujian">
						<USelectMenu
							v-model="jenis"
							:items="jenisItems"
							placeholder="Pilih jenis ujian"
							class="w-full" />
					</UFormField>
					<UFormField label="NPSN sekolah" help="Ketik NPSN sekolah Anda. Harus sama dengan NPSN di Data Sekolah.">
						<UFieldGroup class="w-full">
							<UInput
								v-model="npsn"
								inputmode="numeric"
								maxlength="8"
								placeholder="8 digit"
								class="flex-1 font-mono"
								@keydown.enter.prevent="buka" />
							<UButton
								icon="lucide:download"
								:loading="opening"
								:disabled="!entry || !npsnValid"
								@click="buka">
								Buka
							</UButton>
						</UFieldGroup>
					</UFormField>
				</div>

				<UAlert
					v-if="openError"
					color="error"
					variant="subtle"
					:title="openError"
					:actions="npsnBelumDiisi ? [{ label: 'Buka Data Sekolah', icon: 'lucide:school', to: '/pengaturan' }] : undefined" />

				<div v-if="paket" class="space-y-3 rounded-lg border border-default p-4">
					<p class="font-medium">
						{{ paket.info.jenis }} · Kelas {{ paket.info.kelas }} · {{ paket.info.sekolah }}
					</p>
					<div class="grid gap-4 sm:grid-cols-3">
						<div>
							<p class="text-sm font-medium">
								<UIcon name="lucide:users" class="size-4 align-middle" />
								{{ paket.siswa.length }} siswa
							</p>
							<p v-for="r in rombelRingkas" :key="r" class="text-xs text-muted">
								{{ r }}
							</p>
						</div>
						<div>
							<p class="text-sm font-medium">
								<UIcon name="lucide:book-open" class="size-4 align-middle" />
								{{ paket.info.mapel.length }} mata pelajaran
							</p>
							<p v-for="m in paket.info.mapel" :key="m.kode" class="text-xs text-muted">
								{{ m.nama }}: {{ m.pg }} PG, {{ m.esai }} esai
							</p>
						</div>
						<div>
							<p class="text-sm font-medium">
								<UIcon name="lucide:calendar-clock" class="size-4 align-middle" />
								{{ paket.info.jadwal.length }} jadwal
							</p>
							<p v-for="j in paket.info.jadwal" :key="`${j.mapelKode}-${j.scheduledAt}`" class="text-xs text-muted">
								{{ j.mapelNama }}: {{ tanggal(j.scheduledAt) }}
							</p>
						</div>
					</div>

					<div v-if="pulling" class="space-y-1">
						<UProgress v-model="progres" />
						<p class="text-xs text-muted">
							{{ progresTeks }}
						</p>
					</div>
					<div v-else class="flex justify-end">
						<UButton icon="lucide:cloud-download" @click="confirmOpen = true">
							Tarik semua
						</UButton>
					</div>
				</div>

				<UAlert
					v-if="hasil"
					:color="hasil.peringatan.length ? 'warning' : 'success'"
					variant="subtle"
					icon="lucide:check"
					:title="`Tersimpan: ${hasil.siswa} siswa, ${hasil.soal} soal, ${hasil.jadwalBaru} jadwal baru, ${hasil.jadwalDiperbarui} jadwal diperbarui.`">
					<template v-if="hasil.peringatan.length" #description>
						<ul class="list-disc pl-4">
							<li v-for="p in hasil.peringatan" :key="p">
								{{ p }}
							</li>
						</ul>
					</template>
				</UAlert>
			</div>
		</UPageCard>

		<UModal
			v-model:open="confirmOpen"
			title="Tarik paket ini?"
			:description="paket ? `${paket.info.jenis} Kelas ${paket.info.kelas}` : ''">
			<template #body>
				<ul class="list-disc pl-5 text-sm space-y-1">
					<li>Siswa dengan NISN yang sama diperbarui, bukan digandakan.</li>
					<li>Soal {{ paket?.info.jenis }} Kelas {{ paket?.info.kelas }} di mapel paket ini diganti dengan soal dari admin, kecuali yang sudah dipakai ujian.</li>
					<li>Jadwal ujian dengan mapel, kelas, dan jenis yang sama diperbarui mengikuti admin.</li>
					<li>Database dicadangkan otomatis sebelum soal diganti.</li>
				</ul>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton color="neutral" variant="ghost" @click="confirmOpen = false">
						Batal
					</UButton>
					<UButton icon="lucide:cloud-download" @click="tarik">
						Tarik semua
					</UButton>
				</div>
			</template>
		</UModal>
	</div>
</template>

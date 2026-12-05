<script lang="ts" setup>
	import type { TableColumn } from "@nuxt/ui";
	import type { Katalog, PaketEntry } from "~/composables/useBankSoalGugus";
	import type { BankSoalOnlineRow, OnlineSubject } from "~/composables/useBankSoalOnline";
	import { invoke } from "@tauri-apps/api/core";
	import { fetch as tauriFetch } from "@tauri-apps/plugin-http";
	import { fetchKatalog, fetchPaketRows, paketImageUrl, paketUntukGugus, SEMUA_GUGUS } from "~/composables/useBankSoalGugus";
	import { checkBankSoalConnection } from "~/composables/useBankSoalOnline";
	import { paketSoalDariPaketSekolah } from "~/composables/usePaketSekolah";

	const emit = defineEmits<{
		selected: [rows: BankSoalOnlineRow[]]
	}>();

	interface PilihanSekolah {
		kecamatan: string | null
		gugus: string | null
	}

	// Soal pratinjau dari beberapa paket sekaligus. `id` diberi awalan folder paket supaya unik.
	type PreviewRow = BankSoalOnlineRow & { folder: string };

	// Tujuan simpan per paket: mapel sekolah dan nama jenis ujian.
	interface PaketSetting {
		paket: PaketEntry
		subjectId: number | undefined
		jenis: string
	}

	const toast = useToast();
	const katalog = ref<Katalog | null>(null);
	const loadingKatalog = ref(false);
	const localSubjects = ref<OnlineSubject[]>([]);
	const localClasses = ref<string[]>([]);

	const selectedKecamatan = ref("");
	const selectedGugus = ref("");
	// Saringan daftar paket. Kosong berarti semua.
	const filterKelas = ref<string[]>([]);
	const filterMapel = ref<string[]>([]);
	const chosenFolders = ref(new Set<string>());

	const rows = ref<PreviewRow[]>([]);
	const settings = ref<PaketSetting[]>([]);
	const loadingRows = ref(false);
	const checkingConnection = ref(false);
	const errorMessage = ref("");
	const fetchWarnings = ref<string[]>([]);
	const selectedRows = ref(new Set<string>());
	const connectionStatus = ref<"checking" | "online" | "offline">("checking");
	const connectionMessage = ref("Memeriksa koneksi internet...");
	const connectionCheckedAt = ref<Date>();
	const scopeOptions = [
		{ label: "Kelas & mata pelajaran ini saja", value: "narrow" as const },
		{ label: "Semua pelajaran di kelas ini saja", value: "class" as const },
		{ label: "Semua kelas, mata pelajaran ini saja", value: "subject" as const },
		{ label: "Semua kelas & semua mata pelajaran", value: "global" as const }
	];
	const scope = ref<"narrow" | "class" | "subject" | "global">("narrow");
	const importing = ref(false);
	const importError = ref("");
	const importedIds = ref(new Set<string>());

	const kecamatan = computed(() => katalog.value?.kecamatan.find((k) => k.id === selectedKecamatan.value));
	const kecamatanItems = computed(() => (katalog.value?.kecamatan ?? []).map((k) => ({ label: k.nama, value: k.id })));
	const gugusItems = computed(() => (kecamatan.value?.gugus ?? []).map((g) => ({ label: g.nama, value: g.id })));
	// Soal dari Paket Sekolah yang sudah dipublikasikan untuk gugus ini juga bisa ditarik per mapel.
	const paketDariSekolah = ref<PaketEntry[]>([]);
	watch([katalog, selectedKecamatan, selectedGugus], async ([k, kec, gugus]) => {
		paketDariSekolah.value = [];
		if (!k || !gugus) return;
		const hasil = await paketSoalDariPaketSekolah(k, kec, gugus);
		if (k === katalog.value && gugus === selectedGugus.value) paketDariSekolah.value = hasil;
	});
	const paketGugus = computed(() => (katalog.value && selectedGugus.value
		? [...paketUntukGugus(katalog.value, selectedKecamatan.value, selectedGugus.value), ...paketDariSekolah.value]
		: []));

	const byKelas = (a: string, b: string) => a.localeCompare(b, "id", { numeric: true });
	const kelasItems = computed(() =>
		[...new Set(paketGugus.value.map((p) => p.kelas))].sort(byKelas).map((k) => ({ label: `Kelas ${k}`, value: k }))
	);
	const inKelas = (p: PaketEntry) => !filterKelas.value.length || filterKelas.value.includes(p.kelas);
	// Pilihan mapel mengikuti kelas yang dipilih.
	const mapelItems = computed(() => {
		const seen = new Map<string, string>();
		for (const p of paketGugus.value.filter(inKelas)) seen.set(p.mapelKode, `${p.mapelKode} - ${p.mapelNama}`);
		return [...seen.entries()].sort((a, b) => a[1].localeCompare(b[1], "id")).map(([value, label]) => ({ label, value }));
	});
	const paketTampil = computed(() =>
		paketGugus.value
			.filter((p) => inKelas(p) && (!filterMapel.value.length || filterMapel.value.includes(p.mapelKode)))
			.sort((a, b) => byKelas(a.kelas, b.kelas) || a.mapelNama.localeCompare(b.mapelNama, "id") || a.jenis.localeCompare(b.jenis, "id"))
	);
	// Paket yang tercentang tetapi tersembunyi oleh saringan tidak ikut ditarik.
	const paketDipilih = computed(() => paketTampil.value.filter((p) => chosenFolders.value.has(p.folder)));
	const semuaTampilDipilih = computed(() => paketTampil.value.length > 0 && paketDipilih.value.length === paketTampil.value.length);

	const paketLabel = (p: PaketEntry) => `Kelas ${p.kelas} · ${p.mapelNama} · ${p.jenis}`;
	const settingOf = (folder: string) => settings.value.find((s) => s.paket.folder === folder);

	const subjectItems = computed(() => localSubjects.value.map((s) => ({ label: s.code ? `${s.code} - ${s.name}` : s.name, value: s.id })));
	const kelasTidakTerdaftar = computed(() =>
		[...new Set(settings.value.map((s) => s.paket.kelas))].filter((k) => !localClasses.value.includes(k)).sort(byKelas)
	);

	const canFetch = computed(() => paketDipilih.value.length > 0 && connectionStatus.value === "online");
	const validCount = computed(() => rows.value.filter((row) => row.valid).length);
	const selectedCount = computed(() => [...selectedRows.value].filter((id) => !importedIds.value.has(id)).length);
	const selectedPerPaket = (folder: string) => rows.value.filter((r) => r.folder === folder && selectedRows.value.has(r.id) && !importedIds.value.has(r.id)).length;

	const paketColumns: TableColumn<PaketEntry>[] = [
		{ id: "select", header: "Pilih" },
		{ id: "kelas", header: "Kelas" },
		{ id: "mapel", header: "Mata Pelajaran" },
		{ id: "jenis", header: "Jenis Ujian" },
		{ id: "jumlah", header: "Jumlah Soal" }
	];

	const columns: TableColumn<PreviewRow>[] = [
		{ id: "select", header: "Pilih" },
		{ id: "paket", header: "Paket" },
		{ accessorKey: "rowNumber", header: "No" },
		{ id: "tipe", header: "Tipe" },
		{ id: "soal", header: "Soal" },
		{ id: "status", header: "Status" },
		{ id: "gambar", header: "Gambar" }
	];

	const resetPreview = () => {
		rows.value = [];
		settings.value = [];
		errorMessage.value = "";
		fetchWarnings.value = [];
		importError.value = "";
	};

	const refreshConnection = async () => {
		checkingConnection.value = true;
		connectionStatus.value = "checking";
		connectionMessage.value = "Memeriksa koneksi internet...";
		try {
			const status = await checkBankSoalConnection();
			connectionStatus.value = status.connected ? "online" : "offline";
			connectionMessage.value = status.message;
			connectionCheckedAt.value = status.checkedAt;
			return status.connected;
		} finally {
			checkingConnection.value = false;
		}
	};

	const loadKatalog = async () => {
		loadingKatalog.value = true;
		errorMessage.value = "";
		try {
			katalog.value = await fetchKatalog();
			const saved = await invoke<PilihanSekolah>("bank_soal_pilihan_sekolah");
			const list = katalog.value.kecamatan;
			const kec = list.find((k) => k.id === saved.kecamatan) ?? (list.length === 1 ? list[0] : undefined);
			selectedKecamatan.value = kec?.id ?? "";
			selectedGugus.value = kec?.gugus.some((g) => g.id === saved.gugus) ? saved.gugus! : "";
		} catch (error) {
			errorMessage.value = error instanceof Error ? error.message : String(error);
		} finally {
			loadingKatalog.value = false;
		}
	};

	const reload = async () => {
		if (await refreshConnection()) await loadKatalog();
	};

	const resetPaket = () => {
		filterKelas.value = [];
		filterMapel.value = [];
		chosenFolders.value = new Set();
		resetPreview();
	};

	const selectKecamatan = (value: string) => {
		selectedKecamatan.value = value;
		selectedGugus.value = "";
		resetPaket();
	};

	// Gugus disimpan sebagai gugus sekolah ini, supaya otomatis terpilih lain kali.
	const selectGugus = async (value: string) => {
		selectedGugus.value = value;
		resetPaket();
		try {
			await invoke("bank_soal_simpan_pilihan", { pilihan: { kecamatan: selectedKecamatan.value, gugus: value } });
		} catch {
			// Gagal menyimpan pilihan tidak menghalangi menarik soal.
		}
	};

	// Mapel yang tidak ada lagi di kelas terpilih dibuang dari saringan.
	watch(filterKelas, () => {
		const available = new Set(mapelItems.value.map((m) => m.value));
		filterMapel.value = filterMapel.value.filter((m) => available.has(m));
	});

	const togglePaket = (paket: PaketEntry, value: boolean | "indeterminate") => {
		const next = new Set(chosenFolders.value);
		if (value === true) next.add(paket.folder);
		else next.delete(paket.folder);
		chosenFolders.value = next;
	};

	const togglePaketTampil = () => {
		const next = new Set(chosenFolders.value);
		const select = !semuaTampilDipilih.value;
		for (const p of paketTampil.value) {
			if (select) next.add(p.folder);
			else next.delete(p.folder);
		}
		chosenFolders.value = next;
	};

	// Mapel sekolah dicocokkan dari kode, lalu nama. Bila tidak ada yang cocok, sekolah memilih sendiri.
	const matchLocalSubject = (paket: PaketEntry) => {
		const norm = (s: string | null | undefined) => (s ?? "").trim().toLowerCase();
		return (
			localSubjects.value.find((s) => norm(s.code) && norm(s.code) === norm(paket.mapelKode))
			?? localSubjects.value.find((s) => norm(s.name) === norm(paket.mapelNama))
		)?.id;
	};

	const fetchRows = async () => {
		const pilihan = paketDipilih.value;
		if (!canFetch.value || !pilihan.length) return;
		loadingRows.value = true;
		resetPreview();
		selectedRows.value = new Set();
		importedIds.value = new Set();
		try {
			const isConnected = await refreshConnection();
			if (!isConnected) return;
			const loaded: PreviewRow[] = [];
			const loadedSettings: PaketSetting[] = [];
			// Satu paket yang gagal diunduh tidak menghentikan paket lainnya.
			for (const paket of pilihan) {
				try {
					const paketRows = await fetchPaketRows(paket);
					loaded.push(...paketRows.map((row) => ({ ...row, id: `${paket.folder}#${row.id}`, folder: paket.folder })));
					loadedSettings.push({ paket, subjectId: matchLocalSubject(paket), jenis: paket.jenis });
				} catch (error) {
					fetchWarnings.value.push(`${paketLabel(paket)}: ${error instanceof Error ? error.message : String(error)}`);
				}
			}
			rows.value = loaded;
			settings.value = loadedSettings;
			selectedRows.value = new Set(loaded.filter((row) => row.valid).map((row) => row.id));
		} catch (error) {
			errorMessage.value = error instanceof Error ? error.message : String(error);
		} finally {
			loadingRows.value = false;
		}
	};

	const isSelected = (row: PreviewRow) => selectedRows.value.has(row.id);

	const toggleRow = (row: PreviewRow, value: boolean | "indeterminate") => {
		if (!row.valid || value === "indeterminate") return;
		const next = new Set(selectedRows.value);
		if (value) next.add(row.id);
		else next.delete(row.id);
		selectedRows.value = next;
	};

	const importSelected = async () => {
		importError.value = "";
		const selected = rows.value.filter((row) => selectedRows.value.has(row.id) && !importedIds.value.has(row.id));
		if (!selected.length) return;

		const used = settings.value.filter((s) => selected.some((row) => row.folder === s.paket.folder));
		const tanpaJenis = used.filter((s) => !s.jenis.trim());
		if (tanpaJenis.length) {
			importError.value = `Isi nama jenis ujian dulu untuk: ${tanpaJenis.map((s) => paketLabel(s.paket)).join("; ")}.`;
			return;
		}
		const tanpaMapel = used.filter((s) => !s.subjectId);
		if (tanpaMapel.length) {
			importError.value = `Pilih mata pelajaran sekolah untuk: ${tanpaMapel.map((s) => paketLabel(s.paket)).join("; ")}.`;
			return;
		}

		importing.value = true;
		const imageCache = new Map<string, string>();
		const newlyImported: string[] = [];
		const failed: string[] = [];

		const downloadImage = async (folder: string, fileName: string): Promise<string> => {
			const key = `${folder}/${fileName}`;
			const cached = imageCache.get(key);
			if (cached) return cached;
			const response = await tauriFetch(paketImageUrl(folder, fileName));
			if (!response.ok) throw new Error(`Gagal mengunduh gambar ${fileName}`);
			const saved = await invoke<{ path: string }>("save_question_image_bytes", {
				fileName,
				bytes: Array.from(new Uint8Array(await response.arrayBuffer()))
			});
			imageCache.set(key, saved.path);
			return saved.path;
		};

		try {
			for (const setting of used) {
				try {
					await invoke("create_question_type", {
						name: setting.jenis.trim(),
						description: null,
						class: (scope.value === "narrow" || scope.value === "class") ? setting.paket.kelas : null,
						subjectId: (scope.value === "narrow" || scope.value === "subject") ? setting.subjectId : null
					});
				} catch {
					// Jenis ujian sudah ada.
				}
			}

			for (const row of selected) {
				const setting = settingOf(row.folder)!;
				const optionalImage = (fileName?: string) => (fileName ? downloadImage(row.folder, fileName) : Promise.resolve(undefined));
				try {
					const [image, optionAImage, optionBImage, optionCImage, optionDImage, optionEImage] = await Promise.all([
						optionalImage(row.nama_file_gambar || undefined),
						optionalImage(row.pilihan_a_gambar),
						optionalImage(row.pilihan_b_gambar),
						optionalImage(row.pilihan_c_gambar),
						optionalImage(row.pilihan_d_gambar),
						optionalImage(row.pilihan_e_gambar)
					]);
					await invoke("create_question", {
						input: {
							subjectId: setting.subjectId,
							class: setting.paket.kelas,
							jenis: setting.jenis.trim(),
							questionText: row.soal,
							questionType: row.tipe === "pg" ? "multiple_choice" : "essay",
							image,
							score: Number(row.skor) || 1,
							optionA: row.tipe === "pg" ? row.pilihan_a : "",
							optionB: row.tipe === "pg" ? row.pilihan_b : "",
							optionC: row.tipe === "pg" ? (row.pilihan_c || undefined) : undefined,
							optionD: row.tipe === "pg" ? (row.pilihan_d || undefined) : undefined,
							optionE: row.tipe === "pg" ? (row.pilihan_e || undefined) : undefined,
							optionAImage,
							optionBImage,
							optionCImage,
							optionDImage,
							optionEImage,
							correctOption: row.tipe === "pg" ? row.kunci_jawaban.trim().toUpperCase() : ""
						}
					});
					newlyImported.push(row.id);
				} catch (error) {
					failed.push(`${paketLabel(setting.paket)}, soal ${row.rowNumber}: ${error instanceof Error ? error.message : String(error)}`);
				}
			}
		} finally {
			importing.value = false;
		}

		if (newlyImported.length) {
			importedIds.value = new Set([...importedIds.value, ...newlyImported]);
			emit("selected", rows.value.filter((row) => newlyImported.includes(row.id)));
			const paketCount = new Set(rows.value.filter((row) => newlyImported.includes(row.id)).map((row) => row.folder)).size;
			toast.add({
				title: "Impor selesai",
				description: `${newlyImported.length} soal dari ${paketCount} paket berhasil ditambahkan ke Bank Soal${failed.length ? `, ${failed.length} gagal` : ""}.`,
				icon: "lucide:check",
				color: failed.length ? "warning" : "success"
			});
		}
		if (failed.length) {
			importError.value = failed.slice(0, 5).join("\n") + (failed.length > 5 ? `\n...dan ${failed.length - 5} soal lainnya gagal.` : "");
		}
	};

	onMounted(async () => {
		[localSubjects.value, localClasses.value] = await Promise.all([
			invoke<OnlineSubject[]>("list_subjects"),
			invoke<string[]>("list_classes")
		]);
		await reload();
	});
</script>

<template>
	<div class="space-y-6">
		<div>
			<h2 class="text-lg font-semibold">
				Tarik Soal Online
			</h2>
			<p class="text-sm text-muted mt-1">
				Ambil bank soal yang dipublikasikan pembuat soal untuk gugus sekolah Anda, periksa, lalu simpan ke Bank Soal untuk ujian offline.
			</p>
		</div>

		<div class="flex flex-wrap items-center gap-3 rounded-lg border border-default bg-elevated/40 px-4 py-3">
			<UIcon
				:name="connectionStatus === 'online' ? 'lucide:wifi' : connectionStatus === 'offline' ? 'lucide:wifi-off' : 'lucide:loader-circle'"
				:class="['size-5', connectionStatus === 'online' ? 'text-success' : connectionStatus === 'offline' ? 'text-error' : 'animate-spin text-muted']" />
			<div class="flex-1 text-sm">
				<p :class="connectionStatus === 'online' ? 'text-success' : connectionStatus === 'offline' ? 'text-error' : 'text-muted'">
					{{ connectionMessage }}
				</p>
				<p v-if="connectionCheckedAt" class="mt-0.5 text-xs text-muted">
					Diperiksa pukul {{ connectionCheckedAt.toLocaleTimeString('id-ID') }}
				</p>
			</div>
			<UButton
				variant="soft"
				icon="lucide:refresh-cw"
				:loading="checkingConnection || loadingKatalog"
				@click="reload">
				Muat ulang
			</UButton>
		</div>

		<div v-if="katalog" class="space-y-4">
			<div class="grid gap-4 items-start md:grid-cols-2">
				<UFormField
					v-if="kecamatanItems.length > 1"
					label="Kecamatan"
					class="min-w-0">
					<USelectMenu
						:model-value="selectedKecamatan"
						:items="kecamatanItems"
						value-key="value"
						placeholder="Pilih kecamatan"
						class="w-full"
						@update:model-value="selectKecamatan" />
				</UFormField>
				<UFormField
					label="Gugus sekolah"
					:help="kecamatan ? `${kecamatan.nama}. Pilihan ini diingat untuk sekolah Anda.` : undefined"
					class="min-w-0">
					<USelectMenu
						:model-value="selectedGugus"
						:items="gugusItems"
						value-key="value"
						:disabled="!kecamatan"
						placeholder="Pilih gugus"
						class="w-full"
						@update:model-value="selectGugus" />
				</UFormField>
			</div>

			<template v-if="selectedGugus && paketGugus.length">
				<div class="grid gap-4 items-start md:grid-cols-2">
					<UFormField label="Saring kelas" help="Boleh lebih dari satu. Kosongkan untuk semua kelas." class="min-w-0">
						<USelectMenu
							v-model="filterKelas"
							:items="kelasItems"
							value-key="value"
							multiple
							placeholder="Semua kelas"
							class="w-full" />
					</UFormField>
					<UFormField label="Saring mata pelajaran" help="Boleh lebih dari satu. Kosongkan untuk semua mata pelajaran." class="min-w-0">
						<USelectMenu
							v-model="filterMapel"
							:items="mapelItems"
							value-key="value"
							multiple
							placeholder="Semua mata pelajaran"
							class="w-full" />
					</UFormField>
				</div>

				<div class="flex flex-wrap items-center justify-between gap-3">
					<p class="text-sm text-muted">
						{{ paketTampil.length }} paket tampil, {{ paketDipilih.length }} dipilih.
					</p>
					<div class="flex flex-wrap items-center gap-2">
						<UButton
							size="sm"
							variant="ghost"
							color="neutral"
							:disabled="!paketTampil.length"
							@click="togglePaketTampil">
							{{ semuaTampilDipilih ? "Batal pilih yang tampil" : "Pilih semua yang tampil" }}
						</UButton>
						<UButton
							icon="lucide:cloud-download"
							:loading="loadingRows"
							:disabled="!canFetch"
							@click="fetchRows">
							Ambil &amp; Preview ({{ paketDipilih.length }} paket)
						</UButton>
					</div>
				</div>

				<div class="overflow-x-auto rounded-lg border border-default max-h-[22rem] overflow-y-auto">
					<UTable :data="paketTampil" :columns="paketColumns">
						<template #select-cell="{ row }">
							<UCheckbox
								:model-value="chosenFolders.has(row.original.folder)"
								:aria-label="`Pilih ${paketLabel(row.original)}`"
								@update:model-value="(value) => togglePaket(row.original, value)" />
						</template>
						<template #kelas-cell="{ row }">
							Kelas {{ row.original.kelas }}
						</template>
						<template #mapel-cell="{ row }">
							<span class="font-mono text-xs text-muted mr-1">{{ row.original.mapelKode }}</span>{{ row.original.mapelNama }}
						</template>
						<template #jenis-cell="{ row }">
							{{ row.original.jenis }}
							<UBadge
								v-if="row.original.gugus === SEMUA_GUGUS"
								color="neutral"
								variant="subtle"
								class="ml-1">
								Semua gugus
							</UBadge>
						</template>
						<template #jumlah-cell="{ row }">
							{{ row.original.pg }} PG, {{ row.original.esai }} esai
						</template>
					</UTable>
				</div>
			</template>

			<p v-if="selectedGugus && !paketGugus.length" class="text-sm text-muted">
				Belum ada soal yang dipublikasikan untuk gugus ini.
			</p>
		</div>

		<UAlert
			v-if="errorMessage"
			color="error"
			variant="subtle"
			title="Gagal mengambil bank soal"
			:description="errorMessage" />

		<UAlert
			v-if="fetchWarnings.length"
			color="warning"
			variant="subtle"
			icon="lucide:triangle-alert"
			title="Sebagian paket gagal diambil"
			:description="fetchWarnings.join('\n')"
			:ui="{ description: 'whitespace-pre-line' }" />

		<div v-if="rows.length && settings.length" class="space-y-4">
			<div class="space-y-3">
				<p class="text-sm font-medium">
					Tujuan simpan per paket
				</p>
				<div
					v-for="setting in settings"
					:key="setting.paket.folder"
					class="grid gap-3 items-start rounded-lg border border-default p-3 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,1fr)]">
					<div class="min-w-0 text-sm">
						<p class="font-medium">
							{{ paketLabel(setting.paket) }}
						</p>
						<p class="text-xs text-muted mt-0.5">
							{{ selectedPerPaket(setting.paket.folder) }} soal dipilih · di bank soal: {{ setting.paket.mapelKode }} - {{ setting.paket.mapelNama }}
						</p>
					</div>
					<UFormField label="Simpan ke mata pelajaran" required class="min-w-0">
						<USelectMenu
							v-model="setting.subjectId"
							:items="subjectItems"
							value-key="value"
							placeholder="Pilih mata pelajaran sekolah"
							class="w-full" />
					</UFormField>
					<UFormField label="Simpan sebagai jenis ujian" required class="min-w-0">
						<UInput v-model="setting.jenis" class="w-full" />
					</UFormField>
				</div>
			</div>

			<UAlert
				v-if="kelasTidakTerdaftar.length"
				color="warning"
				variant="subtle"
				icon="lucide:triangle-alert"
				:title="`Kelas ${kelasTidakTerdaftar.join(', ')} belum ada di Data Kelas sekolah ini`"
				description="Soal tetap bisa diimpor, tetapi tambahkan kelasnya di Pengaturan › Data Kelas supaya muncul di Bank Soal." />

			<div class="flex flex-wrap items-end justify-between gap-3">
				<div class="text-sm text-muted">
					{{ rows.length }} soal dari {{ settings.length }} paket, {{ validCount }} valid, {{ rows.length - validCount }} perlu dicek
				</div>
				<UButton
					icon="lucide:database"
					:loading="importing"
					:disabled="!selectedCount"
					@click="importSelected">
					Impor ke Bank Soal ({{ selectedCount }})
				</UButton>
			</div>

			<UFormField label="Jenis ujian berlaku untuk">
				<URadioGroup v-model="scope" orientation="horizontal" :items="scopeOptions" />
			</UFormField>

			<UAlert
				v-if="importError"
				color="error"
				variant="subtle"
				title="Sebagian/semua impor gagal"
				:description="importError"
				:ui="{ description: 'whitespace-pre-line' }" />

			<div class="overflow-x-auto rounded-lg border border-default">
				<UTable :data="rows" :columns="columns">
					<template #select-cell="{ row }">
						<UCheckbox
							:model-value="isSelected(row.original)"
							:disabled="!row.original.valid || importedIds.has(row.original.id)"
							@update:model-value="(value) => toggleRow(row.original, value)" />
					</template>
					<template #paket-cell="{ row }">
						<span class="text-xs whitespace-normal">{{ settingOf(row.original.folder) ? paketLabel(settingOf(row.original.folder)!.paket) : "" }}</span>
					</template>
					<template #tipe-cell="{ row }">
						<UBadge :color="row.original.tipe === 'pg' ? 'info' : 'neutral'" variant="subtle">
							{{ row.original.tipe === 'pg' ? 'PG' : 'Esai' }}
						</UBadge>
					</template>
					<template #soal-cell="{ row }">
						<div class="line-clamp-3 max-w-xl whitespace-normal">{{ stripSoalMarkdown(row.original.soal) || "(kosong)" }}</div>
					</template>
					<template #status-cell="{ row }">
						<UBadge :color="row.original.valid ? 'success' : 'error'" variant="subtle">
							{{ row.original.valid ? "Valid" : "Cek" }}
						</UBadge>
						<UBadge
							v-if="importedIds.has(row.original.id)"
							color="info"
							variant="subtle"
							class="ml-1">
							Diimpor
						</UBadge>
						<p v-if="row.original.alasan_invalid" class="mt-1 text-xs text-error">{{ row.original.alasan_invalid }}</p>
					</template>
					<template #gambar-cell="{ row }">
						<UIcon v-if="row.original.nama_file_gambar" name="lucide:image" class="size-4" />
						<span v-else class="text-muted">-</span>
					</template>
				</UTable>
			</div>
		</div>

		<div v-else-if="!loadingRows && katalog" class="rounded-lg border border-dashed border-default p-10 text-center text-muted">
			<UIcon name="lucide:cloud-download" class="size-8 mb-2" />
			<p>Pilih gugus, centang satu atau beberapa paket soal (saring per kelas dan mata pelajaran bila perlu), lalu klik Ambil &amp; Preview.</p>
		</div>
	</div>
</template>

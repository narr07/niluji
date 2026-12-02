<script lang="ts" setup>
	import type { TableColumn } from "@nuxt/ui";
	import { invoke } from "@tauri-apps/api/core";
	import { open as openDialog } from "@tauri-apps/plugin-dialog";

	const props = defineProps<{
		open: boolean
	}>();

	const emit = defineEmits<{
		"update:open": [value: boolean]
		imported: []
	}>();

	const openModel = computed({
		get: () => props.open,
		set: (value) => emit("update:open", value)
	});

	interface ImportRow {
		id: number
		nisn: string
		name: string
		class: string
		rombel: string
		// Diisi bila kelas di file tidak cocok dengan Data Kelas; baris harus dibetulkan dulu.
		classNote: string
	}

	interface ParsedRow {
		nisn: string
		name: string
		class?: string | null
		rombel?: string | null
		classNote?: string | null
	}

	const TANPA_KELAS = "__tanpa";

	const toast = useToast();

	const filePath = ref("");
	const fileName = ref("");
	const rows = ref<ImportRow[]>([]);
	const selectedIds = ref(new Set<number>());
	const parsing = ref(false);
	const importing = ref(false);
	const errorMessage = ref("");
	const registeredClasses = ref<string[]>([]);
	const classItems = computed(() => [
		...registeredClasses.value.map((c) => ({ label: `Kelas ${c}`, value: c })),
		{ label: "Tanpa kelas", value: TANPA_KELAS }
	]);

	// Kelas/rombel yang diimpor, misalnya hanya "5 · Teja 2". Kosong berarti semua kelas di file.
	const kelasFilter = ref<string[]>([]);
	const kelasOf = (row: ImportRow) => labelKelas(row.class, row.rombel);
	const kelasItems = computed(() => {
		const count = new Map<string, number>();
		for (const row of rows.value) count.set(kelasOf(row), (count.get(kelasOf(row)) ?? 0) + 1);
		return [...count.entries()]
			.sort((a, b) => a[0].localeCompare(b[0], "id", { numeric: true }))
			.map(([value, n]) => ({ value, label: `${value} (${n} siswa)` }));
	});
	// Baris di luar kelas yang dipilih tidak tampil dan tidak ikut diimpor, walau tercentang.
	const visibleRows = computed(() => (kelasFilter.value.length ? rows.value.filter((row) => kelasFilter.value.includes(kelasOf(row))) : rows.value));

	const isValid = (row: ImportRow) => Boolean(row.nisn.trim() && row.name.trim() && !row.classNote);
	const validCount = computed(() => visibleRows.value.filter(isValid).length);
	const rowsToImport = computed(() => visibleRows.value.filter((r) => selectedIds.value.has(r.id) && isValid(r)));
	const selectedCount = computed(() => rowsToImport.value.length);

	const columns: TableColumn<ImportRow>[] = [
		{ id: "select", header: "Pilih" },
		{ id: "nisn", header: "NISN" },
		{ id: "name", header: "Nama" },
		{ id: "class", header: "Kelas" },
		{ id: "status", header: "Status" },
		{ id: "aksi", header: "Aksi" }
	];

	watch(
		() => props.open,
		(isOpen) => {
			if (!isOpen) return;
			filePath.value = "";
			fileName.value = "";
			rows.value = [];
			selectedIds.value = new Set();
			kelasFilter.value = [];
			errorMessage.value = "";
			void invoke<string[]>("list_classes").then((list) => (registeredClasses.value = list));
		}
	);

	const loadFile = async (path: string) => {
		filePath.value = path;
		fileName.value = path.split(/[/\\]/).pop() ?? path;

		errorMessage.value = "";
		parsing.value = true;
		rows.value = [];
		selectedIds.value = new Set();
		kelasFilter.value = [];
		try {
			const parsed = await invoke<ParsedRow[]>("parse_students_file", { path });
			rows.value = parsed.map((r, i) => ({
				id: i + 1,
				nisn: r.nisn,
				name: r.name,
				class: r.class ?? "",
				rombel: r.rombel ?? "",
				classNote: r.classNote ?? ""
			}));
			selectedIds.value = new Set(rows.value.filter(isValid).map((r) => r.id));
		} catch (error) {
			errorMessage.value = error instanceof Error ? error.message : String(error);
		} finally {
			parsing.value = false;
		}
	};

	const pickFile = async () => {
		const path = await openDialog({ multiple: false, filters: [{ name: "Siswa", extensions: ["csv", "xlsx", "xls"] }] });
		if (!path) return;
		await loadFile(path);
	};

	const { isDragging } = useFileDrop({
		isActive: () => props.open,
		accept: (path) => /\.(csv|xlsx|xls)$/i.test(path),
		onDrop: (paths) => loadFile(paths[0]!)
	});

	const isSelected = (row: ImportRow) => selectedIds.value.has(row.id);
	const toggleRow = (row: ImportRow, value: boolean | "indeterminate") => {
		if (!isValid(row) || value === "indeterminate") return;
		const next = new Set(selectedIds.value);
		if (value) next.add(row.id);
		else next.delete(row.id);
		selectedIds.value = next;
	};

	const editRowOpen = ref(false);
	const editRowId = ref<number | null>(null);
	const editForm = reactive({ nisn: "", name: "", class: TANPA_KELAS, rombel: "" });

	const openEditRow = (row: ImportRow) => {
		editRowId.value = row.id;
		editForm.nisn = row.nisn;
		editForm.name = row.name;
		editForm.class = registeredClasses.value.includes(row.class) ? row.class : TANPA_KELAS;
		editForm.rombel = row.rombel;
		editRowOpen.value = true;
	};

	const saveEditRow = () => {
		const row = rows.value.find((r) => r.id === editRowId.value);
		if (!row) return;

		if (!editForm.nisn.trim() || !editForm.name.trim()) {
			toast.add({ title: "NISN dan Nama wajib diisi", color: "error", icon: "lucide:x" });
			return;
		}

		row.nisn = editForm.nisn.trim();
		row.name = editForm.name.trim();
		row.class = editForm.class === TANPA_KELAS ? "" : editForm.class;
		row.rombel = editForm.rombel.trim();
		row.classNote = "";

		selectedIds.value = new Set([...selectedIds.value, row.id]);
		editRowOpen.value = false;
	};

	const addManualRow = () => {
		// Baris baru belum punya kelas, jadi saringan kelas dilepas supaya barisnya terlihat.
		kelasFilter.value = [];
		const row: ImportRow = { id: rows.value.length ? Math.max(...rows.value.map((r) => r.id)) + 1 : 1, nisn: "", name: "", class: "", rombel: "", classNote: "" };
		rows.value = [...rows.value, row];
		openEditRow(row);
	};

	const doImport = async () => {
		errorMessage.value = "";
		const selected = rowsToImport.value;
		if (!selected.length) return;

		importing.value = true;
		try {
			const summary = await invoke<{ studentsImported: number }>("import_students_rows", {
				rows: selected.map((r) => ({ nisn: r.nisn.trim(), name: r.name.trim(), class: r.class.trim() || undefined, rombel: r.rombel.trim() || undefined }))
			});
			toast.add({
				title: "Import selesai",
				description: `${summary.studentsImported} siswa berhasil diimpor/diperbarui.`,
				icon: "lucide:check",
				color: "success"
			});
			emit("imported");
			openModel.value = false;
		} catch (error) {
			errorMessage.value = error instanceof Error ? error.message : String(error);
		} finally {
			importing.value = false;
		}
	};
</script>

<template>
	<UModal v-model:open="openModel" title="Import Siswa" :ui="{ content: 'max-w-3xl' }">
		<template #body>
			<div class="space-y-4">
				<p class="text-sm text-muted">
					Pilih file CSV atau Excel berisi data siswa (kolom NISN, Nama, Kelas). Kelas seperti IVA atau 4B
					otomatis dibaca sebagai Kelas 4 dengan rombelnya. Data ditampilkan dulu sebagai preview yang bisa
					diperiksa dan diedit sebelum benar-benar disimpan.
				</p>

				<div
					class="rounded-lg border-2 border-dashed p-4 text-center transition-colors"
					:class="isDragging ? 'border-primary bg-primary/5' : 'border-default'">
					<p class="text-xs text-muted mb-2">
						{{ isDragging ? "Lepas file di sini" : "Seret file .csv/.xlsx ke sini, atau" }}
					</p>
					<UButton
						variant="soft"
						icon="lucide:file-spreadsheet"
						:loading="parsing"
						@click="pickFile">
						{{ fileName || "Pilih File" }}
					</UButton>
				</div>

				<UAlert
					v-if="errorMessage"
					color="error"
					variant="subtle"
					title="Gagal memproses"
					:description="errorMessage" />

				<div v-if="rows.length" class="space-y-3">
					<UFormField
						label="Kelas yang diimpor"
						help="Pilih satu atau beberapa kelas/rombel, misalnya hanya 5 · Teja 2. Kosongkan untuk semua kelas di file.">
						<USelectMenu
							v-model="kelasFilter"
							:items="kelasItems"
							value-key="value"
							multiple
							placeholder="Semua kelas"
							class="w-full sm:w-80" />
					</UFormField>

					<div class="flex flex-wrap items-center justify-between gap-3">
						<div class="text-sm text-muted">
							{{ visibleRows.length }} baris, {{ validCount }} valid, {{ visibleRows.length - validCount }} perlu dicek manual
						</div>
						<div class="flex gap-2">
							<UButton icon="lucide:plus" variant="soft" @click="addManualRow">
								Tambah Baris Manual
							</UButton>
							<UButton
								icon="lucide:database"
								:loading="importing"
								:disabled="!selectedCount"
								@click="doImport">
								Import Siswa ({{ selectedCount }})
							</UButton>
						</div>
					</div>

					<div class="overflow-x-auto rounded-lg border border-default max-h-[24rem] overflow-y-auto">
						<UTable :data="visibleRows" :columns="columns">
							<template #select-cell="{ row }">
								<UCheckbox
									:model-value="isSelected(row.original)"
									:disabled="!isValid(row.original)"
									@update:model-value="(v) => toggleRow(row.original, v)" />
							</template>
							<template #nisn-cell="{ row }">
								{{ row.original.nisn || "(kosong)" }}
							</template>
							<template #name-cell="{ row }">
								{{ row.original.name || "(kosong)" }}
							</template>
							<template #class-cell="{ row }">
								<p>{{ labelKelas(row.original.class, row.original.rombel) }}</p>
								<p v-if="row.original.classNote" class="text-xs text-error mt-1">
									{{ row.original.classNote }}
								</p>
							</template>
							<template #status-cell="{ row }">
								<UBadge :color="isValid(row.original) ? 'success' : 'error'" variant="subtle">
									{{ isValid(row.original) ? "Valid" : "Cek manual" }}
								</UBadge>
							</template>
							<template #aksi-cell="{ row }">
								<UButton
									size="xs"
									variant="soft"
									icon="lucide:pencil"
									@click="openEditRow(row.original)">
									Edit
								</UButton>
							</template>
						</UTable>
					</div>
				</div>
			</div>
		</template>
	</UModal>

	<UModal v-model:open="editRowOpen" title="Edit Siswa" :ui="{ content: 'max-w-md' }">
		<template #body>
			<form class="space-y-4" @submit.prevent="saveEditRow">
				<UFormField label="NISN">
					<UInput v-model="editForm.nisn" class="w-full" />
				</UFormField>
				<UFormField label="Nama">
					<UInput v-model="editForm.name" class="w-full" />
				</UFormField>
				<div class="grid gap-4 sm:grid-cols-2">
					<UFormField label="Kelas">
						<USelect v-model="editForm.class" :items="classItems" class="w-full" />
					</UFormField>
					<UFormField label="Rombel" hint="Opsional">
						<UInput v-model="editForm.rombel" placeholder="IVA" class="w-full" />
					</UFormField>
				</div>

				<UButton type="submit" block>
					Simpan Baris Ini
				</UButton>
			</form>
		</template>
	</UModal>
</template>

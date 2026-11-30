<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";
	import { open as openDialog } from "@tauri-apps/plugin-dialog";

	const props = defineProps<{
		open: boolean
		kelas: string
		jenis: string
		subjectId: number | undefined
	}>();

	const emit = defineEmits<{
		"update:open": [value: boolean]
		saved: []
	}>();

	const openModel = computed({
		get: () => props.open,
		set: (value) => emit("update:open", value)
	});

	const { unduh } = useTemplateUnduh();

	const questionTypeItems = [
		{ label: "Pilihan Ganda", value: "multiple_choice" },
		{ label: "Esai", value: "essay" }
	];

	const importing = ref(false);
	const importError = ref("");
	const importResult = ref("");
	const missingImages = ref<string[]>([]);
	const form = reactive({
		questionType: questionTypeItems[0]!,
		filePath: "",
		fileName: "",
		imagePaths: [] as string[]
	});

	const templateLinks = computed(() => {
		const suffix = form.questionType.value === "essay" ? "-esai" : "";
		return [
			{ label: "Excel", file: `soal-template${suffix}.xlsx` },
			{ label: "Excel 97-2003", file: `soal-template${suffix}.xls` },
			{ label: "CSV", file: `soal-template${suffix}.csv` },
			{ label: "Excel + gambar (.zip)", file: "soal-template-excel-gambar.zip" }
		];
	});

	watch(
		() => props.open,
		(isOpen) => {
			if (!isOpen) return;
			importError.value = "";
			importResult.value = "";
			missingImages.value = [];
			Object.assign(form, { questionType: questionTypeItems[0]!, filePath: "", fileName: "", imagePaths: [] });
		}
	);

	const setImportFile = (path: string) => {
		form.filePath = path;
		form.fileName = path.split(/[/\\]/).pop() ?? path;
	};

	const pickImportFile = async () => {
		const path = await openDialog({ multiple: false, filters: [{ name: "Soal", extensions: ["csv", "xlsx", "xls"] }] });
		if (!path) return;
		setImportFile(path);
	};

	const { isDragging } = useFileDrop({
		isActive: () => props.open,
		accept: (path) => /\.(csv|xlsx|xls)$/i.test(path),
		onDrop: (paths) => setImportFile(paths[0]!)
	});

	const pickImportImages = async () => {
		const paths = await openDialog({ multiple: true, filters: [{ name: "Gambar", extensions: ["jpg", "jpeg", "png", "gif", "webp"] }] });
		if (!paths) return;
		form.imagePaths = Array.isArray(paths) ? paths : [paths];
	};

	const doImport = async () => {
		importError.value = "";
		importResult.value = "";
		missingImages.value = [];

		if (!props.subjectId || !form.filePath) {
			importError.value = "File soal wajib dipilih.";
			return;
		}

		importing.value = true;
		try {
			const imageMap: Record<string, string> = {};
			for (const imgPath of form.imagePaths) {
				const filename = imgPath.split(/[/\\]/).pop() ?? imgPath;
				const saved = await invoke<{ path: string, dataUrl: string }>("save_question_image", { path: imgPath });
				imageMap[filename] = saved.path;
			}

			const summary = await invoke<{ questionsImported: number, subjectsCreated: number, questionsSkipped: number, imagesMissing: string[] }>("import_questions", {
				path: form.filePath,
				opts: {
					defaultSubjectId: props.subjectId,
					defaultClass: props.kelas,
					defaultJenis: props.jenis,
					questionType: form.questionType.value,
					imageMap
				}
			});
			importResult.value = `Berhasil import ${summary.questionsImported} soal.`
				+ (summary.questionsSkipped
					? ` ${summary.questionsSkipped} baris dilewati (opsi kurang dari 2, atau kunci jawaban tidak cocok opsi manapun).`
					: "");
			missingImages.value = summary.imagesMissing;
			emit("saved");
		} catch (error) {
			importError.value = error instanceof Error ? error.message : String(error);
		} finally {
			importing.value = false;
		}
	};
</script>

<template>
	<UModal v-model:open="openModel" title="Import Soal dari File" :ui="{ content: 'max-w-lg' }">
		<template #body>
			<form class="space-y-4" @submit.prevent="doImport">
				<UFormField label="Tipe Soal" description="Satu file hanya untuk satu tipe. Buat file terpisah untuk PG dan Esai.">
					<USelectMenu v-model="form.questionType" :items="questionTypeItems" />
				</UFormField>

				<div class="flex flex-wrap items-center gap-1 -mt-2 text-sm text-muted">
					Contoh format:
					<UButton
						v-for="t in templateLinks"
						:key="t.file"
						:label="t.label"
						variant="link"
						size="sm"
						class="px-1"
						@click="unduh(t.file)" />
				</div>

				<div
					class="rounded-lg border-2 border-dashed p-4 text-center transition-colors"
					:class="isDragging ? 'border-primary bg-primary/5' : 'border-default'">
					<p class="text-xs text-muted mb-2">
						{{ isDragging ? "Lepas file di sini" : "Seret file .csv/.xlsx ke sini, atau" }}
					</p>
					<UButton variant="soft" icon="lucide:file-spreadsheet" @click="pickImportFile">
						{{ form.fileName || "Pilih File" }}
					</UButton>
				</div>

				<UAlert
					icon="i-lucide-images"
					color="neutral"
					variant="subtle"
					title="Soal bergambar"
					description="Tulis nama file gambar di kolom 'image' (mis. soal-1.png), lalu simpan gambarnya di folder 'gambar' di sebelah file soal. Gambar diambil otomatis saat impor." />

				<UFormField label="Gambar di folder lain (opsional)" description="Pakai hanya jika gambar tidak disimpan di folder 'gambar' di sebelah file soal.">
					<UButton variant="soft" icon="lucide:images" @click="pickImportImages">
						{{ form.imagePaths.length ? `${form.imagePaths.length} gambar dipilih` : "Pilih Gambar" }}
					</UButton>
				</UFormField>

				<UAlert
					v-if="importError"
					color="error"
					variant="subtle"
					:title="importError" />
				<UAlert
					v-if="importResult"
					color="success"
					variant="subtle"
					:title="importResult" />
				<UAlert
					v-if="missingImages.length"
					color="warning"
					variant="subtle"
					icon="i-lucide-image-off"
					:title="`${missingImages.length} gambar tidak ditemukan, soalnya masuk tanpa gambar`"
					:description="`${missingImages.join(', ')}. Periksa nama file dan pastikan gambarnya ada di folder 'gambar' di sebelah file soal, lalu tambahkan lewat Edit soal.`" />

				<UButton type="submit" block :loading="importing">
					Import
				</UButton>
			</form>
		</template>
	</UModal>
</template>

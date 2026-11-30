<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	export interface JenisOption {
		label: string
		value: string
		// null = nama jenis hanya muncul di soal lama, belum terdaftar sebagai jenis ujian.
		id: number | null
		count: number
	}

	const props = defineProps<{
		kelas: string
		subjectId: number | undefined
		subjectName: string
		options: JenisOption[]
		disabled?: boolean
	}>();

	const model = defineModel<string | undefined>();

	const emit = defineEmits<{
		changed: []
	}>();

	const toast = useToast();
	const current = computed(() => props.options.find((o) => o.value === model.value));

	// ---------- Buat jenis ujian ----------

	const createOpen = ref(false);
	const newJenisName = ref("");
	// "Semua kelas & mapel" jadi pilihan awal: ujian seperti STS/SAS biasanya serentak, jadi guru
	// cukup membuatnya sekali, tidak berulang di setiap mapel.
	type Scope = "global" | "class" | "subject" | "narrow";
	const scope = ref<Scope>("global");
	const scopeOptions = computed(() => [
		{ label: "Semua kelas & semua mapel", description: "Cocok untuk STS, SAS, atau ujian serentak lain. Cukup dibuat sekali.", value: "global" as const },
		{ label: `Semua mapel di Kelas ${props.kelas}`, description: "Muncul di setiap mapel kelas ini saja.", value: "class" as const },
		{ label: `${props.subjectName} di semua kelas`, description: "Muncul di mapel ini untuk setiap kelas.", value: "subject" as const },
		{ label: `Hanya ${props.subjectName} Kelas ${props.kelas}`, description: "Misalnya ulangan harian satu bab.", value: "narrow" as const }
	]);
	const creating = ref(false);
	const createError = ref("");

	const openCreate = (name = "") => {
		newJenisName.value = name;
		scope.value = "global";
		createError.value = "";
		createOpen.value = true;
	};

	const createJenis = async () => {
		createError.value = "";
		const name = newJenisName.value.trim();
		if (!name) {
			createError.value = "Nama jenis ujian wajib diisi.";
			return;
		}
		if (props.options.some((o) => o.value.toLowerCase() === name.toLowerCase())) {
			// Sudah ada untuk kelas & mapel ini, langsung pilih saja.
			model.value = props.options.find((o) => o.value.toLowerCase() === name.toLowerCase())!.value;
			createOpen.value = false;
			return;
		}
		creating.value = true;
		try {
			await invoke("create_question_type", {
				name,
				description: null,
				class: (scope.value === "narrow" || scope.value === "class") ? props.kelas : null,
				subjectId: (scope.value === "narrow" || scope.value === "subject") ? props.subjectId : null
			});
			toast.add({ title: "Jenis ujian dibuat", description: `"${name}" siap diisi soal.`, color: "success", icon: "i-lucide-check-circle" });
			createOpen.value = false;
			model.value = name;
			emit("changed");
		} catch (e) {
			createError.value = e instanceof Error ? e.message : String(e);
		} finally {
			creating.value = false;
		}
	};

	// ---------- Ganti nama ----------

	const editOpen = ref(false);
	const editName = ref("");
	const editError = ref("");
	const savingEdit = ref(false);

	const openEdit = () => {
		if (!current.value) return;
		editName.value = current.value.value;
		editError.value = "";
		editOpen.value = true;
	};

	const saveEdit = async () => {
		editError.value = "";
		const name = editName.value.trim();
		if (!name) {
			editError.value = "Nama jenis ujian wajib diisi.";
			return;
		}
		savingEdit.value = true;
		try {
			await invoke("update_question_type", { id: current.value?.id, name, description: null });
			toast.add({ title: "Perubahan disimpan", color: "success", icon: "i-lucide-check-circle" });
			editOpen.value = false;
			model.value = name;
			emit("changed");
		} catch (e) {
			editError.value = e instanceof Error ? e.message : String(e);
		} finally {
			savingEdit.value = false;
		}
	};

	// ---------- Hapus ----------

	const deleteOpen = ref(false);
	const deleteScope = ref<"subject" | "class" | "all">("subject");
	const deleting = ref(false);
	const deleteError = ref("");
	const deleteScopeOptions = computed(() => [
		{ label: `Hanya di mata pelajaran "${props.subjectName}"`, description: "Semua kelas untuk mapel ini", value: "subject" as const },
		{ label: `Hanya di Kelas ${props.kelas}`, description: "Semua mapel untuk kelas ini", value: "class" as const },
		{ label: "Di semua kelas & semua mata pelajaran", description: "Hapus total dari aplikasi", value: "all" as const }
	]);

	const openDelete = () => {
		deleteScope.value = "subject";
		deleteError.value = "";
		deleteOpen.value = true;
	};

	const confirmDeleteJenis = async () => {
		if (!current.value?.id || !props.subjectId) return;
		deleting.value = true;
		deleteError.value = "";
		try {
			await invoke("delete_question_type_scoped", {
				id: current.value.id,
				scope: deleteScope.value,
				currentClass: props.kelas,
				currentSubjectId: props.subjectId
			});
			toast.add({ title: "Jenis ujian dihapus", description: `"${current.value.value}" sudah dihapus.`, color: "success", icon: "i-lucide-check-circle" });
			deleteOpen.value = false;
			model.value = undefined;
			emit("changed");
		} catch (e) {
			deleteError.value = e instanceof Error ? e.message : String(e);
		} finally {
			deleting.value = false;
		}
	};

	const manageItems = computed(() => [
		[{ label: "Buat jenis ujian baru", icon: "i-lucide-plus", onSelect: () => openCreate() }],
		[
			{ label: "Ganti nama", icon: "i-lucide-pencil", disabled: !current.value?.id, onSelect: openEdit },
			{ label: "Hapus jenis ini", icon: "i-lucide-trash-2", color: "error" as const, disabled: !current.value?.id, onSelect: openDelete }
		]
	]);

	defineExpose({ openCreate });
</script>

<template>
	<div class="flex items-center gap-1">
		<USelectMenu
			v-model="model"
			:items="options"
			value-key="value"
			:disabled="disabled"
			placeholder="Pilih jenis ujian"
			icon="i-lucide-clipboard-list"
			:search-input="{ placeholder: 'Cari atau ketik nama baru...' }"
			create-item
			class="w-full sm:w-60"
			@create="openCreate">
			<template #item-trailing="{ item }">
				<UBadge color="neutral" variant="subtle" size="sm">
					{{ item.count }}
				</UBadge>
			</template>
			<template #create-item-label="{ item }">
				Buat jenis ujian "{{ item }}"
			</template>
			<template #empty>
				<span class="text-sm text-muted">Belum ada jenis ujian. Ketik nama lalu tekan Enter untuk membuatnya.</span>
			</template>
		</USelectMenu>

		<UDropdownMenu :items="manageItems" :content="{ align: 'end' }" :disabled="disabled">
			<UButton
				icon="i-lucide-ellipsis-vertical"
				color="neutral"
				variant="ghost"
				:disabled="disabled"
				aria-label="Kelola jenis ujian" />
		</UDropdownMenu>

		<UModal v-model:open="createOpen" title="Buat Jenis Ujian">
			<template #body>
				<form class="space-y-5" @submit.prevent="createJenis">
					<UFormField label="Nama jenis ujian">
						<UInput
							v-model="newJenisName"
							placeholder="Contoh: STS Ganjil 2026"
							class="w-full"
							autofocus />
					</UFormField>

					<UFormField label="Muncul di">
						<URadioGroup v-model="scope" :items="scopeOptions" />
					</UFormField>

					<UAlert
						v-if="createError"
						color="error"
						variant="subtle"
						:title="createError" />
				</form>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton variant="soft" color="neutral" @click="createOpen = false">
						Batal
					</UButton>
					<UButton :loading="creating" icon="i-lucide-plus" @click="createJenis">
						Buat & Pilih
					</UButton>
				</div>
			</template>
		</UModal>

		<UModal v-model:open="editOpen" title="Ganti Nama Jenis Ujian">
			<template #body>
				<form class="space-y-4" @submit.prevent="saveEdit">
					<UFormField label="Nama">
						<UInput
							v-model="editName"
							placeholder="Contoh: STS Ganjil 2026"
							class="w-full"
							autofocus />
					</UFormField>

					<UAlert
						v-if="current?.count"
						color="warning"
						variant="subtle"
						icon="i-lucide-info"
						:description="`${current.count} soal yang sudah ada tetap tersimpan dengan nama lama dan akan tampil sebagai jenis &quot;${current.value}&quot; tersendiri.`" />

					<UAlert
						v-if="editError"
						color="error"
						variant="subtle"
						:title="editError" />
				</form>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton variant="soft" color="neutral" @click="editOpen = false">
						Batal
					</UButton>
					<UButton :loading="savingEdit" @click="saveEdit">
						Simpan
					</UButton>
				</div>
			</template>
		</UModal>

		<UModal v-model:open="deleteOpen" :title="`Hapus &quot;${current?.value}&quot;?`">
			<template #body>
				<div class="space-y-4">
					<p class="text-sm text-muted">
						Jenis ujian ini mungkin dipakai di kelas atau mapel lain. Pilih dari mana jenis ini dihapus.
					</p>

					<URadioGroup v-model="deleteScope" :items="deleteScopeOptions" />

					<UAlert
						color="warning"
						variant="subtle"
						icon="i-lucide-info"
						description="Soal yang sudah memakai jenis ini tidak ikut terhapus, tapi tidak akan muncul di jenis mana pun lagi pada cakupan yang dipilih." />

					<UAlert
						v-if="deleteError"
						color="error"
						variant="subtle"
						:title="deleteError" />
				</div>
			</template>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton variant="soft" color="neutral" @click="deleteOpen = false">
						Batal
					</UButton>
					<UButton color="error" :loading="deleting" @click="confirmDeleteJenis">
						Hapus
					</UButton>
				</div>
			</template>
		</UModal>
	</div>
</template>

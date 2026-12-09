<script lang="ts" setup>
	import { h, resolveComponent } from "vue";
	import type { TableColumn } from "@nuxt/ui";

	interface StudentRecord {
		id: number
		nisn: string
		name: string
		class: string | null
		rombel?: string | null
		pin?: string
	}

	const props = defineProps<{
		students: StudentRecord[]
		// Tampilkan kolom kelas, untuk daftar siswa yang kelasnya tidak terdaftar.
		showClass?: boolean
	}>();

	const emit = defineEmits<{
		edit: [student: StudentRecord]
		delete: [student: StudentRecord]
		deleteMany: [ids: number[]]
	}>();

	const UButton = resolveComponent("UButton");
	const UBadge = resolveComponent("UBadge");

	const selected = ref<number[]>([]);

	const allSelected = computed(() => props.students.length > 0 && selected.value.length === props.students.length);
	const someSelected = computed(() => selected.value.length > 0 && !allSelected.value);

	const toggleAll = (value: boolean) => {
		selected.value = value ? props.students.map((s) => s.id) : [];
	};

	const toggleOne = (id: number, value: boolean) => {
		selected.value = value ? [...selected.value, id] : selected.value.filter((v) => v !== id);
	};

	watch(() => props.students, () => {
		selected.value = selected.value.filter((id) => props.students.some((s) => s.id === id));
	});

	const confirmDeleteMany = async () => {
		const ok = await confirmDelete({ title: `Hapus ${selected.value.length} siswa terpilih?` });
		if (!ok) return;
		emit("deleteMany", selected.value);
		selected.value = [];
	};

	const sorting = ref([{ id: "name", desc: false }]);

	// HP tegak: daftar kartu, diurutkan menurut nama seperti tabel.
	const sempit = useLayarSempit();
	const urutNama = computed(() => [...props.students].sort((a, b) => a.name.localeCompare(b.name, "id")));

	const classColumns = computed<TableColumn<StudentRecord>[]>(() => {
		const cols: TableColumn<StudentRecord>[] = [];
		if (props.showClass) {
			cols.push({ accessorKey: "class", header: "Kelas tercatat", cell: ({ row }) => row.original.class || "(kosong)" });
		}
		if (props.showClass || props.students.some((s) => s.rombel?.trim())) {
			cols.push({ accessorKey: "rombel", header: "Rombel", cell: ({ row }) => row.original.rombel || "-" });
		}
		return cols;
	});

	const baseColumns: TableColumn<StudentRecord>[] = [
		{ id: "select", header: "", enableSorting: false },
		{
			accessorKey: "name",
			header: ({ column }) => {
				const isSorted = column.getIsSorted();

				return h(UButton, {
					color: "neutral",
					variant: "ghost",
					label: "Nama",
					icon: isSorted
						? (isSorted === "asc" ? "i-lucide-arrow-up-narrow-wide" : "i-lucide-arrow-down-wide-narrow")
						: "i-lucide-arrow-up-down",
					class: "-mx-2.5",
					onClick: () => column.toggleSorting(column.getIsSorted() === "asc")
				});
			}
		},
		{ accessorKey: "nisn", header: "NISN" },
		{
			accessorKey: "pin",
			header: "PIN Kartu",
			cell: ({ row }: { row: { original: StudentRecord } }) =>
				h(
					UBadge,
					{ color: "neutral", variant: "subtle", class: "font-mono tracking-wider" },
					() => row.original.pin || "-"
				)
		},
		{
			id: "actions",
			header: "Aksi",
			cell: ({ row }: { row: { original: StudentRecord } }) => {
				return h("div", { class: "flex gap-2" }, [
					h(UButton, { size: "xs", variant: "soft", icon: "lucide:pencil", onClick: () => emit("edit", row.original) }, () => "Edit"),
					h(
						UButton,
						{ size: "xs", variant: "soft", color: "error", icon: "lucide:trash-2", onClick: () => emit("delete", row.original) },
						() => "Hapus"
					)
				]);
			}
		}
	];

	// Nama dan NISN dulu, lalu kelas/rombel, lalu PIN dan aksi.
	const columns = computed<TableColumn<StudentRecord>[]>(() => [...baseColumns.slice(0, 3), ...classColumns.value, ...baseColumns.slice(3)]);
</script>

<template>
	<div class="flex min-h-64 flex-1 flex-col">
		<Transition
			enter-active-class="transition duration-200 ease-out"
			enter-from-class="opacity-0 translate-y-3"
			enter-to-class="opacity-100 translate-y-0"
			leave-active-class="transition duration-150 ease-in"
			leave-to-class="opacity-0 translate-y-3">
			<UCard
				v-if="selected.length"
				class="fixed bottom-6 left-1/2 -translate-x-1/2 z-50 shadow-lg"
				:ui="{ body: 'flex items-center gap-3 py-2 px-4 sm:p-2' }">
				<UBadge>{{ selected.length }}</UBadge>
				<span>Siswa dipilih</span>
				<USeparator orientation="vertical" class="h-4" />
				<div class="flex items-center gap-2">
					<UButton variant="subtle" color="neutral" @click="selected = []">
						Batal
					</UButton>
					<UButton
						variant="subtle"
						color="error"
						icon="lucide:trash-2"
						@click="confirmDeleteMany">
						Hapus
					</UButton>
				</div>
			</UCard>
		</Transition>

		<div v-if="sempit" class="flex flex-col gap-2">
			<div v-if="students.length" class="flex items-center gap-2 px-1">
				<UCheckbox
					:model-value="allSelected"
					:indeterminate="someSelected"
					label="Pilih semua"
					@update:model-value="(v) => toggleAll(v === true)" />
			</div>
			<div v-else class="text-center py-10 text-muted">
				{{ showClass ? "Semua siswa sudah berada di kelas terdaftar." : "Belum ada siswa di kelas ini." }}
			</div>
			<UCard v-for="s in urutNama" :key="s.id" :ui="{ body: 'flex items-start gap-3 p-3 sm:p-3' }">
				<UCheckbox
					class="pt-0.5"
					:model-value="selected.includes(s.id)"
					:aria-label="`Pilih ${s.name}`"
					@update:model-value="(v) => toggleOne(s.id, v === true)" />
				<div class="min-w-0 flex-1">
					<p class="font-medium text-highlighted">
						{{ s.name }}
					</p>
					<p class="text-xs text-dimmed">
						NISN {{ s.nisn }}
						<template v-if="showClass">
							· Kelas {{ s.class || "(kosong)" }}
						</template>
						<template v-if="s.rombel?.trim()">
							· Rombel {{ s.rombel }}
						</template>
					</p>
					<div class="mt-2 flex items-center gap-2">
						<UBadge color="neutral" variant="subtle" class="font-mono tracking-wider">
							PIN {{ s.pin || "-" }}
						</UBadge>
						<span class="flex-1" />
						<UButton
							size="sm"
							variant="soft"
							icon="lucide:pencil"
							@click="emit('edit', s)">
							Edit
						</UButton>
						<UButton
							size="sm"
							variant="soft"
							color="error"
							icon="lucide:trash-2"
							aria-label="Hapus"
							@click="emit('delete', s)" />
					</div>
				</div>
			</UCard>
		</div>

		<UTable
			v-else
			v-model:sorting="sorting"
			:data="students"
			:columns="columns"
			sticky="header"
			class="min-h-0 flex-1">
			<template #select-header>
				<UCheckbox :model-value="allSelected" :indeterminate="someSelected" @update:model-value="(v) => toggleAll(v === true)" />
			</template>
			<template #select-cell="{ row }">
				<UCheckbox
					:model-value="selected.includes(row.original.id)"
					@update:model-value="(v) => toggleOne(row.original.id, v === true)" />
			</template>
			<template #empty>
				<div class="text-center py-10 text-muted">
					{{ showClass ? "Semua siswa sudah berada di kelas terdaftar." : "Belum ada siswa di kelas ini." }}
				</div>
			</template>
		</UTable>
	</div>
</template>

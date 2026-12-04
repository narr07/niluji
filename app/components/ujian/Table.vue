<script lang="ts" setup>
	import { h, resolveComponent } from "vue";

	interface Subject {
		id: number
		name: string
		code: string | null
	}

	interface Exam {
		id: number
		subject: string
		class: string | null
		jenis: string | null
		title: string
		duration: number
		scheduledAt: number | null
		windowEnd: number | null
		token: string
		randomizePg: boolean
		randomizeEssay: boolean
		randomizeOptions?: boolean
		requirePin?: boolean
		pgWeight?: number
		nilaiEsai?: { min: number, max: number, awal: number } | null
	}

	const props = defineProps<{
		exams: Exam[]
		subjects: Subject[]
	}>();

	const emit = defineEmits<{
		edit: [exam: Exam]
		delete: [exam: Exam]
	}>();

	// Urut menurut jadwal: yang belum dijadwalkan di atas, lalu tanggal terawal, lalu kelas.
	const urut = computed(() => [...props.exams].sort((a, b) =>
		(a.scheduledAt ?? -1) - (b.scheduledAt ?? -1)
		|| (a.class ?? "").localeCompare(b.class ?? "", "id", { numeric: true })
		|| b.id - a.id));

	const subjectLabel = (name: string) => props.subjects.find((s) => s.name === name)?.code || name;

	const formatWindow = (start: number | null, end: number | null) => {
		if (!start) return "-";
		const startText = new Date(start * 1000).toLocaleString("id-ID", { dateStyle: "medium", timeStyle: "short" });
		if (!end) return startText;
		const endText = new Date(end * 1000).toLocaleTimeString("id-ID", { timeStyle: "short" });
		return `${startText} - ${endText}`;
	};

	const { copy, copied } = useClipboard();

	const expanded = ref({});

	const columns = [
		{
			id: "expand",
			cell: ({ row }: { row: { getIsExpanded: () => boolean, toggleExpanded: () => void } }) => {
				const UButton = resolveComponent("UButton");
				return h(UButton, {
					size: "xs",
					variant: "ghost",
					color: "neutral",
					icon: row.getIsExpanded() ? "lucide:chevron-down" : "lucide:chevron-right",
					onClick: () => row.toggleExpanded()
				});
			}
		},
		{ accessorKey: "title", header: "Judul" },
		{ accessorKey: "class", header: "Kelas", cell: ({ row }: { row: { original: Exam } }) => row.original.class ?? "-" },
		{
			accessorKey: "subject",
			header: "Mata Pelajaran",
			cell: ({ row }: { row: { original: Exam } }) => subjectLabel(row.original.subject)
		},
		{
			id: "tanggal",
			header: "Tanggal",
			cell: ({ row }: { row: { original: Exam } }) => {
				const { scheduledAt, windowEnd } = row.original;
				if (!scheduledAt) return h("span", { class: "text-muted" }, "Belum dijadwalkan");
				const mulai = new Date(scheduledAt * 1000);
				const jam = (d: Date) => d.toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" });
				return h("div", { class: "leading-tight" }, [
					h("p", { class: "font-medium text-highlighted" }, mulai.toLocaleDateString("id-ID", { weekday: "short", day: "numeric", month: "short", year: "numeric" })),
					h("p", { class: "text-xs text-muted" }, windowEnd ? `${jam(mulai)}–${jam(new Date(windowEnd * 1000))}` : jam(mulai))
				]);
			}
		},
		{
			id: "actions",
			header: "Aksi",
			cell: ({ row }: { row: { original: Exam } }) => {
				const UButton = resolveComponent("UButton");
				const buttons = [];
				if (row.original.class) {
					const hasilPath = { path: "/hasil", query: pilihanQuery({ kelas: row.original.class, pelajaran: row.original.subject, jenis: row.original.jenis ?? undefined }) };
					buttons.push(
						h(
							UButton,
							{
								size: "xs",
								variant: "soft",
								color: "neutral",
								icon: "lucide:bar-chart-3",
								onClick: () => navigateTo(hasilPath)
							},
							() => "Lihat Hasil"
						)
					);
				}
				buttons.push(
					h(UButton, { size: "xs", variant: "soft", icon: "lucide:pencil", onClick: () => emit("edit", row.original) }, () => "Edit"),
					h(
						UButton,
						{ size: "xs", variant: "soft", color: "error", icon: "lucide:trash-2", onClick: () => emit("delete", row.original) },
						() => "Hapus"
					)
				);
				return h("div", { class: "flex gap-2" }, buttons);
			}
		}
	];
</script>

<template>
	<UTable v-model:expanded="expanded" :data="urut" :columns="columns">
		<template #empty>
			<div class="text-center py-10 text-muted">
				Belum ada ujian dibuat.
			</div>
		</template>

		<template #expanded="{ row }">
			<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4 p-3 bg-elevated/50 rounded-md text-sm">
				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-layers" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Jenis Soal
						</p>
						<p class="font-medium text-highlighted">
							{{ row.original.jenis ?? "-" }}
						</p>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-calendar-clock" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Waktu Pelaksanaan
						</p>
						<p class="font-medium text-highlighted">
							{{ formatWindow(row.original.scheduledAt, row.original.windowEnd) }}
						</p>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-timer" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Durasi &amp; Bobot PG
						</p>
						<p class="font-medium text-highlighted">
							{{ row.original.duration }} menit · PG {{ row.original.pgWeight ?? 100 }}%<template v-if="row.original.nilaiEsai"> · Esai {{ row.original.nilaiEsai.min }}–{{ row.original.nilaiEsai.max }}</template>
						</p>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-key-round" class="size-4 mt-0.5 text-muted shrink-0" />
					<div class="min-w-0">
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Token &amp; Keamanan
						</p>
						<div class="flex items-center gap-2">
							<button
								type="button"
								class="flex items-center gap-1.5 font-mono font-medium text-highlighted hover:text-primary transition-colors"
								@click="copy(row.original.token)">
								{{ row.original.token }}
								<UIcon :name="copied ? 'i-lucide-check' : 'i-lucide-copy'" class="size-3.5 shrink-0" />
							</button>
							<UBadge
								v-if="row.original.requirePin"
								color="warning"
								variant="subtle"
								size="xs">
								Wajib PIN
							</UBadge>
						</div>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-shuffle" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Acak Soal PG
						</p>
						<UBadge :color="row.original.randomizePg ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ row.original.randomizePg ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-list-Filter" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Acak Opsi PG
						</p>
						<UBadge :color="row.original.randomizeOptions !== false ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ row.original.randomizeOptions !== false ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-shuffle" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Acak Soal Esai
						</p>
						<UBadge :color="row.original.randomizeEssay ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ row.original.randomizeEssay ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>
			</div>
		</template>
	</UTable>
</template>

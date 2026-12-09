<script lang="ts" setup>
	import { h, resolveComponent } from "vue";
	import { createReusableTemplate } from "@vueuse/core";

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

	// Rincian ujian dipakai di baris tabel yang dibuka dan di kartu HP.
	const [DefineRincian, Rincian] = createReusableTemplate<{ exam: Exam }>();

	const sempit = useLayarSempit();
	const kartuTerbuka = ref<number[]>([]);
	const toggleKartu = (id: number) => {
		kartuTerbuka.value = kartuTerbuka.value.includes(id) ? kartuTerbuka.value.filter((v) => v !== id) : [...kartuTerbuka.value, id];
	};
	const hasilPath = (e: Exam) => ({ path: "/hasil", query: pilihanQuery({ kelas: e.class ?? undefined, pelajaran: e.subject, jenis: e.jenis ?? undefined }) });
	const tayangPath = (e: Exam) => ({ path: "/tayang", query: { ujian: String(e.id) } });
	const tanggalKartu = (e: Exam) => {
		if (!e.scheduledAt) return "Belum dijadwalkan";
		const mulai = new Date(e.scheduledAt * 1000);
		const jam = (d: Date) => d.toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" });
		const tgl = mulai.toLocaleDateString("id-ID", { weekday: "short", day: "numeric", month: "short" });
		return e.windowEnd ? `${tgl}, ${jam(mulai)}–${jam(new Date(e.windowEnd * 1000))}` : `${tgl}, ${jam(mulai)}`;
	};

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
					buttons.push(
						h(
							UButton,
							{
								size: "xs",
								variant: "soft",
								color: "neutral",
								icon: "lucide:bar-chart-3",
								onClick: () => navigateTo(hasilPath(row.original))
							},
							() => "Lihat Hasil"
						)
					);
				}
				buttons.push(
					h(UButton, { size: "xs", variant: "soft", color: "neutral", icon: "i-lucide-presentation", title: "Mode Tayang untuk layar kelas", onClick: () => navigateTo(tayangPath(row.original)) }, () => "Tayang"),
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
	<div>
		<DefineRincian v-slot="{ exam }">
			<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4 p-3 bg-elevated/50 rounded-md text-sm">
				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-layers" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Jenis Soal
						</p>
						<p class="font-medium text-highlighted">
							{{ exam.jenis ?? "-" }}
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
							{{ formatWindow(exam.scheduledAt, exam.windowEnd) }}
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
							{{ exam.duration }} menit · PG {{ exam.pgWeight ?? 100 }}%<template v-if="exam.nilaiEsai"> · Esai {{ exam.nilaiEsai.min }}–{{ exam.nilaiEsai.max }}</template>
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
								@click="copy(exam.token)">
								{{ exam.token }}
								<UIcon :name="copied ? 'i-lucide-check' : 'i-lucide-copy'" class="size-3.5 shrink-0" />
							</button>
							<UBadge
								v-if="exam.requirePin"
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
						<UBadge :color="exam.randomizePg ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ exam.randomizePg ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-list-Filter" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Acak Opsi PG
						</p>
						<UBadge :color="exam.randomizeOptions !== false ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ exam.randomizeOptions !== false ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>

				<div class="flex items-start gap-2">
					<UIcon name="i-lucide-shuffle" class="size-4 mt-0.5 text-muted shrink-0" />
					<div>
						<p class="text-dimmed text-[11px] font-medium uppercase tracking-wide">
							Acak Soal Esai
						</p>
						<UBadge :color="exam.randomizeEssay ? 'success' : 'neutral'" variant="subtle" size="sm">
							{{ exam.randomizeEssay ? "Ya" : "Tidak" }}
						</UBadge>
					</div>
				</div>
			</div>
		</DefineRincian>

		<div v-if="sempit" class="flex flex-col gap-2">
			<div v-if="!urut.length" class="text-center py-10 text-muted">
				Belum ada ujian dibuat.
			</div>
			<UCard v-for="e in urut" :key="e.id" :ui="{ body: 'flex flex-col gap-2 p-3 sm:p-3' }">
				<div class="min-w-0">
					<p class="font-medium text-highlighted">
						{{ e.title }}
					</p>
					<p class="text-xs text-muted">
						Kelas {{ e.class ?? "-" }} · {{ subjectLabel(e.subject) }}
					</p>
					<p class="mt-1 flex items-center gap-1 text-xs" :class="e.scheduledAt ? 'text-default' : 'text-muted'">
						<UIcon name="i-lucide-calendar-clock" class="size-3.5 shrink-0" />
						{{ tanggalKartu(e) }}
					</p>
				</div>
				<div v-if="kartuTerbuka.includes(e.id)">
					<Rincian :exam="e" />
				</div>
				<div class="flex flex-wrap items-center gap-1">
					<UButton
						size="sm"
						variant="ghost"
						color="neutral"
						:icon="kartuTerbuka.includes(e.id) ? 'lucide:chevron-up' : 'lucide:chevron-down'"
						@click="toggleKartu(e.id)">
						Rincian
					</UButton>
					<span class="flex-1" />
					<UButton
						v-if="e.class"
						size="sm"
						variant="soft"
						color="neutral"
						icon="lucide:bar-chart-3"
						aria-label="Lihat Hasil"
						@click="navigateTo(hasilPath(e))" />
					<UButton
						size="sm"
						variant="soft"
						color="neutral"
						icon="i-lucide-presentation"
						aria-label="Mode Tayang"
						@click="navigateTo(tayangPath(e))" />
					<UButton
						size="sm"
						variant="soft"
						icon="lucide:pencil"
						@click="emit('edit', e)">
						Edit
					</UButton>
					<UButton
						size="sm"
						variant="soft"
						color="error"
						icon="lucide:trash-2"
						aria-label="Hapus"
						@click="emit('delete', e)" />
				</div>
			</UCard>
		</div>

		<UTable
			v-else
			v-model:expanded="expanded"
			:data="urut"
			:columns="columns">
			<template #empty>
				<div class="text-center py-10 text-muted">
					Belum ada ujian dibuat.
				</div>
			</template>

			<template #expanded="{ row }">
				<Rincian :exam="row.original" />
			</template>
		</UTable>
	</div>
</template>

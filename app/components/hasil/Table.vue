<script lang="ts" setup>
	import { h, resolveComponent } from "vue";

	interface SessionProgress {
		sessionId: number
		studentName: string
		studentNisn: string
		examTitle: string
		class: string | null
		subject: string
		totalQuestions: number
		answeredCount: number
		pgTotal: number
		pgAnswered: number
		submittedAt: number | null
		score: number | null
		essayScore?: number | null
		finalScore?: number | null
		essayPending?: number
		extraMinutes?: number
		deviceLocked?: boolean
		autoSubmitted?: boolean
		leaveCount?: number
		awaySince?: number | null
		lastSeenAt?: number | null
		now?: number
	}

	defineProps<{
		sessions: SessionProgress[]
	}>();

	const emit = defineEmits<{
		detail: [sessionId: number]
		reset: [sessionId: number, studentName: string]
		unlockDevice: [sessionId: number, studentName: string]
		addTime: [sessionId: number, studentName: string, minutes: number]
		forceSubmit: [sessionId: number, studentName: string]
	}>();

	const statusInfo = (s: SessionProgress): { text: string, color: "success" | "warning" | "neutral" } => {
		if (s.submittedAt && s.autoSubmitted) return { text: "Selesai otomatis", color: "warning" };
		if (s.submittedAt) return { text: "Selesai", color: "success" };
		if (s.pgTotal > 0 && s.pgAnswered >= s.pgTotal && s.totalQuestions > s.pgTotal) {
			return { text: "PG selesai, lanjut esai", color: "warning" };
		}
		if (s.pgTotal > 0 && s.pgAnswered < s.pgTotal) {
			return { text: `Mengerjakan PG (${s.pgAnswered}/${s.pgTotal})`, color: "neutral" };
		}
		return { text: "Sedang mengerjakan", color: "neutral" };
	};

	type WarnaAksi = "neutral" | "error" | "warning" | "info" | "success";
	interface Aksi { label: string, icon: string, color: WarnaAksi, onSelect: () => void }

	// Satu daftar aksi untuk tabel (layar lebar) dan kartu (HP).
	const aksi = (s: SessionProgress): Aksi[] => {
		const daftar: Aksi[] = [
			{ label: "Detail & Koreksi", icon: "i-lucide-eye", color: "neutral", onSelect: () => emit("detail", s.sessionId) }
		];
		if (!s.submittedAt || s.autoSubmitted) {
			daftar.push({
				label: s.autoSubmitted ? "Buka lagi dengan tambahan 10 menit" : "Tambah waktu +10 menit",
				icon: "i-lucide-clock-plus",
				color: "info",
				onSelect: () => emit("addTime", s.sessionId, s.studentName, 10)
			});
		}
		if (!s.submittedAt && s.deviceLocked) {
			daftar.push({ label: "Buka kunci perangkat (pindah HP/PC)", icon: "i-lucide-smartphone", color: "warning", onSelect: () => emit("unlockDevice", s.sessionId, s.studentName) });
		}
		if (!s.submittedAt) {
			daftar.push({ label: "Paksa selesai & kumpulkan", icon: "i-lucide-check-square", color: "success", onSelect: () => emit("forceSubmit", s.sessionId, s.studentName) });
		}
		daftar.push({ label: "Reset progres", icon: "i-lucide-rotate-ccw", color: "error", onSelect: () => emit("reset", s.sessionId, s.studentName) });
		return daftar;
	};

	// Aksi selain Detail masuk menu "lainnya" di kartu HP.
	const menuKartu = (s: SessionProgress) => [aksi(s).slice(1).map((a) => ({ label: a.label, icon: a.icon, color: a.color, onSelect: a.onSelect }))];

	const persen = (s: SessionProgress) => s.totalQuestions > 0 ? (s.answeredCount / s.totalQuestions) * 100 : 0;
	const angka = (v: number | null | undefined) => v === null || v === undefined ? "-" : v.toFixed(0);

	const sempit = useLayarSempit();

	const columns = [
		{
			accessorKey: "studentName",
			header: "Nama",
			cell: ({ row }: { row: { original: SessionProgress } }) => {
				const UAvatar = resolveComponent("UAvatar");
				const UBadge = resolveComponent("UBadge");
				return h("div", { class: "flex items-center gap-2" }, [
					h(UAvatar, { text: row.original.studentName.slice(0, 2).toUpperCase(), size: "xs" }),
					h("div", {}, [
						h("div", { class: "flex items-center gap-1.5" }, [
							h("p", { class: "font-medium text-highlighted" }, row.original.studentName),
							row.original.extraMinutes
								? h(UBadge, { color: "info", variant: "subtle", size: "xs" }, () => `+${row.original.extraMinutes}m`)
								: null
						]),
						h("p", { class: "text-xs text-dimmed" }, row.original.studentNisn)
					])
				]);
			}
		},
		{ accessorKey: "examTitle", header: "Ujian" },
		{
			accessorKey: "answeredCount",
			header: "Progress",
			cell: ({ row }: { row: { original: SessionProgress } }) => {
				const UProgress = resolveComponent("UProgress");
				const pct = persen(row.original);
				return h("div", { class: "flex items-center gap-2 w-32" }, [
					h(UProgress, { modelValue: pct, size: "sm", class: "flex-1" }),
					h("span", { class: "text-xs text-muted shrink-0 w-10 text-right" }, `${row.original.answeredCount}/${row.original.totalQuestions}`)
				]);
			}
		},
		{
			id: "status",
			header: "Status",
			cell: ({ row }: { row: { original: SessionProgress } }) => {
				const UBadge = resolveComponent("UBadge");
				const info = statusInfo(row.original);
				const hadir = statusKehadiran(row.original);
				const keluar = row.original.leaveCount ?? 0;
				// Keluar halaman hanya dicatat untuk pengawas; siswa tetap bisa melanjutkan ujian.
				return h("div", { class: "flex flex-wrap items-center gap-1" }, [
					h(UBadge, { color: info.color, variant: "subtle", size: "sm" }, () => info.text),
					hadir ? h(UBadge, { color: "warning", variant: "solid", size: "sm", icon: hadir.icon }, () => hadir.text) : null,
					keluar ? h(UBadge, { color: "warning", variant: "outline", size: "sm", icon: "i-lucide-log-out", title: "Berapa kali siswa meninggalkan halaman ujian. Rinciannya ada di Detail." }, () => `Keluar ${keluar}×`) : null
				]);
			}
		},
		{
			accessorKey: "score",
			header: "Nilai PG",
			cell: ({ row }: { row: { original: SessionProgress } }) =>
				row.original.score === null || row.original.score === undefined || row.original.pgTotal === 0
					? h("span", { class: "text-dimmed" }, "-")
					: h("span", { class: "font-medium text-default" }, row.original.score.toFixed(0))
		},
		{
			accessorKey: "essayScore",
			header: "Nilai Esai",
			cell: ({ row }: { row: { original: SessionProgress } }) =>
				row.original.essayScore === null || row.original.essayScore === undefined
					? h("span", { class: "text-dimmed" }, "-")
					: h("span", { class: "font-medium text-default" }, row.original.essayScore.toFixed(0))
		},
		{
			accessorKey: "finalScore",
			header: "Nilai Akhir",
			cell: ({ row }: { row: { original: SessionProgress } }) => {
				const val = row.original.finalScore;
				if (val !== null && val !== undefined) return h("span", { class: "font-bold text-highlighted" }, val.toFixed(0));
				if (row.original.submittedAt && row.original.essayPending) {
					const UBadge = resolveComponent("UBadge");
					return h(UBadge, { color: "warning", variant: "subtle", size: "sm" }, () => "Menunggu nilai esai");
				}
				return h("span", { class: "text-dimmed" }, "-");
			}
		},
		{
			id: "actions",
			header: "",
			cell: ({ row }: { row: { original: SessionProgress } }) => {
				const UButton = resolveComponent("UButton");
				const UTooltip = resolveComponent("UTooltip");
				return h("div", { class: "flex justify-end gap-0.5" }, aksi(row.original).map((a) =>
					h(UTooltip, { text: a.label }, () => h(UButton, { size: "xs", variant: "ghost", color: a.color, icon: a.icon, onClick: a.onSelect }))
				));
			}
		}
	];
</script>

<template>
	<div v-if="sempit" class="flex flex-col gap-2">
		<div v-if="!sessions.length" class="flex flex-col items-center gap-2 py-10 text-muted">
			<UIcon name="i-lucide-users" class="size-6" />
			<span>Belum ada siswa yang mengerjakan ujian ini.</span>
		</div>
		<UCard v-for="s in sessions" :key="s.sessionId" :ui="{ body: 'flex flex-col gap-2 p-3 sm:p-3' }">
			<div class="flex items-start gap-2">
				<UAvatar :text="s.studentName.slice(0, 2).toUpperCase()" size="sm" />
				<div class="min-w-0 flex-1">
					<p class="truncate font-medium text-highlighted">
						{{ s.studentName }}
					</p>
					<p class="truncate text-xs text-dimmed">
						{{ s.studentNisn }} · {{ s.examTitle }}
					</p>
				</div>
				<div class="shrink-0 text-right">
					<p class="text-lg font-bold leading-tight text-highlighted">
						{{ angka(s.finalScore) }}
					</p>
					<p class="text-[10px] uppercase text-dimmed">
						Akhir
					</p>
				</div>
			</div>

			<div class="flex items-center gap-2">
				<UProgress :model-value="persen(s)" size="sm" class="flex-1" />
				<span class="shrink-0 text-xs text-muted">{{ s.answeredCount }}/{{ s.totalQuestions }}</span>
			</div>

			<div class="flex flex-wrap items-center gap-1">
				<UBadge :color="statusInfo(s).color" variant="subtle" size="sm">
					{{ statusInfo(s).text }}
				</UBadge>
				<UBadge
					v-if="statusKehadiran(s)"
					color="warning"
					variant="solid"
					size="sm"
					:icon="statusKehadiran(s)?.icon">
					{{ statusKehadiran(s)?.text }}
				</UBadge>
				<UBadge
					v-if="s.leaveCount"
					color="warning"
					variant="outline"
					size="sm"
					icon="i-lucide-log-out">
					Keluar {{ s.leaveCount }}×
				</UBadge>
				<UBadge
					v-if="s.extraMinutes"
					color="info"
					variant="subtle"
					size="sm">
					+{{ s.extraMinutes }}m
				</UBadge>
				<UBadge
					v-if="s.submittedAt && s.essayPending && (s.finalScore === null || s.finalScore === undefined)"
					color="warning"
					variant="subtle"
					size="sm">
					Menunggu nilai esai
				</UBadge>
			</div>

			<div class="flex items-center gap-2">
				<p class="flex-1 text-xs text-muted">
					PG {{ s.pgTotal === 0 ? "-" : angka(s.score) }} · Esai {{ angka(s.essayScore) }}
				</p>
				<UButton
					size="sm"
					variant="soft"
					color="neutral"
					icon="i-lucide-eye"
					@click="emit('detail', s.sessionId)">
					Detail
				</UButton>
				<UDropdownMenu :items="menuKartu(s)" :content="{ align: 'end' }">
					<UButton
						size="sm"
						variant="ghost"
						color="neutral"
						icon="i-lucide-ellipsis-vertical"
						aria-label="Aksi lainnya" />
				</UDropdownMenu>
			</div>
		</UCard>
	</div>
	<UTable
		v-else
		:data="sessions"
		:columns="columns"
		:column-pinning="{ right: ['actions'] }">
		<template #empty>
			<div class="flex flex-col items-center gap-2 py-10 text-muted">
				<UIcon name="i-lucide-users" class="size-6" />
				<span>Belum ada siswa yang mengerjakan ujian ini.</span>
			</div>
		</template>
	</UTable>
</template>

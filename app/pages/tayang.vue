<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	// Mode Tayang: layar penuh untuk IFP di depan kelas. Hanya QR, alamat, token, hitungan siswa,
	// dan sisa waktu. Tidak ada nama atau nilai siswa, karena layar ini dilihat seluruh kelas.

	definePageMeta({
		layout: "blank",
		hideFromNav: true
	});

	interface Exam {
		id: number
		title: string
		subject: string
		class: string | null
		token: string
		scheduledAt: number | null
		windowEnd: number | null
	}
	interface ServerInfo {
		port: number | null
		lanIp: string | null
	}
	interface PantauRingkas {
		now: number
		peserta: { submittedAt: number | null }[]
		belumMasuk: unknown[]
	}

	const route = useRoute();
	const examId = computed(() => Number(route.query.ujian) || 0);

	const exam = ref<Exam | null>(null);
	const server = ref<ServerInfo | null>(null);
	const ringkas = ref<PantauRingkas | null>(null);
	const errorText = ref("");

	const alamat = computed(() => {
		if (!server.value?.lanIp || !server.value.port) return "";
		return server.value.port === 80 ? server.value.lanIp : `${server.value.lanIp}:${server.value.port}`;
	});
	const joinUrl = computed(() => (alamat.value ? `http://${alamat.value}/cbt` : ""));

	const hitungan = computed(() => {
		const r = ringkas.value;
		if (!r) return null;
		const selesai = r.peserta.filter((p) => p.submittedAt).length;
		return [
			{ label: "Belum masuk", nilai: r.belumMasuk.length, warna: "text-muted" },
			{ label: "Mengerjakan", nilai: r.peserta.length - selesai, warna: "text-primary" },
			{ label: "Selesai", nilai: selesai, warna: "text-success" }
		];
	});

	// Jam layar disamakan dengan jam server supaya sisa waktu sama dengan yang dilihat siswa.
	const selisihJam = ref(0);
	const sekarang = ref(Math.floor(Date.now() / 1000));
	const sisaWaktu = computed(() => {
		const e = exam.value;
		if (!e) return "";
		const now = sekarang.value + selisihJam.value;
		if (e.scheduledAt && now < e.scheduledAt) {
			return `Mulai ${new Date(e.scheduledAt * 1000).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" })}`;
		}
		if (!e.windowEnd) return "";
		const s = Math.max(0, e.windowEnd - now);
		if (s === 0) return "Waktu habis";
		const j = Math.floor(s / 3600);
		const m = Math.floor((s % 3600) / 60);
		const d = s % 60;
		return `${j ? `${j}:` : ""}${String(m).padStart(j ? 2 : 1, "0")}:${String(d).padStart(2, "0")}`;
	});

	const qrCanvas = ref<HTMLCanvasElement | null>(null);
	const qrBox = ref<HTMLDivElement | null>(null);
	const { width: qrLebar, height: qrTinggi } = useElementSize(qrBox);
	const gambarQr = async () => {
		await nextTick();
		const size = Math.floor(Math.min(qrLebar.value, qrTinggi.value));
		if (!joinUrl.value || !qrCanvas.value || size < 120) return;
		const QRCode = await import("qrcode");
		await QRCode.toCanvas(qrCanvas.value, joinUrl.value, { width: size, margin: 1 });
	};
	watch([joinUrl, qrLebar, qrTinggi], gambarQr);

	const muatAwal = async () => {
		try {
			const [daftar, info] = await Promise.all([invoke<Exam[]>("list_exams"), invoke<ServerInfo>("get_server_info")]);
			server.value = info;
			exam.value = daftar.find((e) => e.id === examId.value) ?? null;
			if (!exam.value) errorText.value = "Ujian tidak ditemukan. Pilih ujian lagi dari Pantau Langsung.";
		} catch (e) {
			errorText.value = e instanceof Error ? e.message : String(e);
		}
	};
	const muatHitungan = async () => {
		if (!exam.value) return;
		try {
			ringkas.value = await invoke<PantauRingkas>("pantau_ujian", { examId: exam.value.id });
			selisihJam.value = ringkas.value.now - Math.floor(Date.now() / 1000);
		} catch {
			// Hitungan tetap memakai angka terakhir; layar tayang tidak menampilkan galat sesaat.
		}
	};

	const pembaruan = usePolling(muatHitungan, 3000, { ringanMs: 5000, segera: false, otomatis: false });
	const { isFullscreen, toggle: toggleLayarPenuh, isSupported: layarPenuhDidukung } = useFullscreen();
	// Layar IFP tidak boleh redup selama ditayangkan, kalau WebView mendukungnya.
	const wakeLock = useWakeLock();
	let tick: ReturnType<typeof setInterval> | undefined;

	onMounted(async () => {
		await muatAwal();
		pembaruan.mulai();
		tick = setInterval(() => (sekarang.value = Math.floor(Date.now() / 1000)), 1000);
		if (wakeLock.isSupported.value) void wakeLock.request("screen").catch(() => {});
	});
	onUnmounted(() => {
		clearInterval(tick);
		if (wakeLock.isActive.value) void wakeLock.release();
	});

	const tutup = () => navigateTo({ path: "/pantau", query: examId.value ? { ujian: String(examId.value) } : {} });
</script>

<template>
	<div class="flex min-h-dvh flex-col gap-4 bg-default p-4 sm:p-6 xl:p-10">
		<div class="flex items-start gap-3">
			<div class="min-w-0 flex-1">
				<p class="text-sm text-muted xl:text-lg">
					Ujian sedang berlangsung
				</p>
				<h1 class="truncate text-2xl font-bold text-highlighted sm:text-3xl xl:text-5xl">
					{{ exam ? `${exam.subject}${exam.class ? ` · Kelas ${exam.class}` : ""}` : "Mode Tayang" }}
				</h1>
			</div>
			<UButton
				v-if="layarPenuhDidukung"
				color="neutral"
				variant="ghost"
				:icon="isFullscreen ? 'i-lucide-minimize' : 'i-lucide-maximize'"
				:aria-label="isFullscreen ? 'Keluar layar penuh' : 'Layar penuh'"
				@click="toggleLayarPenuh" />
			<UButton
				color="neutral"
				variant="soft"
				icon="i-lucide-x"
				@click="tutup">
				Tutup
			</UButton>
		</div>

		<UAlert
			v-if="errorText"
			color="error"
			variant="subtle"
			icon="i-lucide-alert-circle"
			:title="errorText" />

		<div v-else class="grid flex-1 gap-6 lg:grid-cols-2 lg:items-center">
			<div class="flex flex-col items-center gap-3">
				<div ref="qrBox" class="aspect-square w-full max-w-[min(80vw,60vh)] rounded-xl bg-white p-3">
					<canvas ref="qrCanvas" class="size-full" />
				</div>
				<p class="text-center text-sm text-muted xl:text-xl">
					Scan dengan kamera HP, atau ketik alamat ini di browser:
				</p>
				<p class="text-center font-mono text-2xl font-bold text-highlighted sm:text-4xl xl:text-6xl">
					{{ alamat || "Server belum aktif" }}
				</p>
			</div>

			<div class="flex flex-col gap-6">
				<div>
					<p class="text-sm text-muted xl:text-xl">
						Token ujian
					</p>
					<p class="font-mono text-5xl font-bold tracking-[0.2em] text-primary sm:text-6xl xl:text-8xl">
						{{ exam?.token ?? "-" }}
					</p>
				</div>

				<div v-if="sisaWaktu">
					<p class="text-sm text-muted xl:text-xl">
						Sisa waktu
					</p>
					<p class="font-mono text-4xl font-bold tabular-nums text-highlighted sm:text-5xl xl:text-7xl">
						{{ sisaWaktu }}
					</p>
				</div>

				<div class="grid grid-cols-3 gap-3">
					<UCard
						v-for="h in hitungan ?? []"
						:key="h.label"
						variant="subtle"
						:ui="{ body: 'p-3 sm:p-4 xl:p-6' }">
						<p class="text-xs text-muted sm:text-sm xl:text-xl">
							{{ h.label }}
						</p>
						<p class="text-3xl font-bold tabular-nums sm:text-4xl xl:text-7xl" :class="h.warna">
							{{ h.nilai }}
						</p>
					</UCard>
					<template v-if="!hitungan">
						<USkeleton v-for="i in 3" :key="i" class="h-24" />
					</template>
				</div>
			</div>
		</div>
	</div>
</template>

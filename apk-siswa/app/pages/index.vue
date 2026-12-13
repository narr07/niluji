<script setup lang="ts">
const backend = useSiswaBackend();
const toast = useToast();

const STORAGE_KEY = "niluji-siswa-server";
const readSaved = () => {
	try {
		return window.localStorage.getItem(STORAGE_KEY) || "";
	} catch {
		return "";
	}
};
const saveAddress = (value: string) => {
	try {
		window.localStorage.setItem(STORAGE_KEY, value);
	} catch {
		// Penyimpanan lokal hanya kemudahan, aplikasi tetap jalan tanpanya.
	}
};

const address = ref("");
const savedAddress = ref("");
const connecting = ref(false);
const scanning = ref(false);
const cameraOpen = ref(false);
const errorMessage = ref("");
const cameraDenied = ref(false);
const info = ref<AppInfo | null>(null);

// Halaman dibuat transparan selama kamera aktif, karena gambar kamera ada di belakang WebView.
watch(cameraOpen, (open) => {
	document.documentElement.classList.toggle("kamera-aktif", open);
});

const cancelScan = () => {
	backend.cancelScan().catch(() => {
		cameraOpen.value = false;
	});
};

type WindowKembali = Window & { __nilujiKembali?: () => boolean };
onMounted(async () => {
	// Dipanggil aplikasi Android saat tombol kembali ditekan di luar ujian.
	(window as WindowKembali).__nilujiKembali = () => {
		if (!cameraOpen.value) return false;
		cancelScan();
		return true;
	};
	savedAddress.value = readSaved();
	address.value = savedAddress.value;
	info.value = await backend.appInfo().catch(() => null);
});

const toMessage = (error: unknown) => (typeof error === "string" ? error : error instanceof Error ? error.message : "Terjadi kesalahan. Coba lagi.");

const connect = async (value = address.value) => {
	errorMessage.value = "";
	cameraDenied.value = false;
	connecting.value = true;
	try {
		const server = await backend.checkServer(value);
		// Yang disimpan hanya alamat server, bukan token ujian dari QR.
		savedAddress.value = server.baseUrl.replace(/^http:\/\//, "");
		saveAddress(savedAddress.value);
		await backend.openExam(value);
	} catch (error) {
		errorMessage.value = toMessage(error);
	} finally {
		connecting.value = false;
	}
};

const scan = async () => {
	errorMessage.value = "";
	cameraDenied.value = false;
	scanning.value = true;
	try {
		const result = await backend.scanQr(() => {
			cameraOpen.value = true;
		});
		cameraOpen.value = false;
		if (result.status === "denied") {
			cameraDenied.value = true;
			return;
		}
		if (result.status === "cancelled") return;
		address.value = result.content;
		toast.add({ title: "QR terbaca", description: "Menghubungkan ke server ujian...", icon: "i-lucide-scan-qr-code", color: "success" });
		await connect(result.content);
	} catch (error) {
		errorMessage.value = toMessage(error);
	} finally {
		cameraOpen.value = false;
		scanning.value = false;
	}
};

onBeforeUnmount(() => {
	delete (window as WindowKembali).__nilujiKembali;
	document.documentElement.classList.remove("kamera-aktif");
});

const busy = computed(() => connecting.value || scanning.value);
</script>

<template>
	<div>
		<div
			v-if="cameraOpen"
			class="safe-area fixed inset-0 z-50 flex flex-col items-center justify-between px-6 text-white"
		>
			<p class="mt-4 rounded-lg bg-black/60 px-4 py-2 text-center text-sm font-medium">
				Arahkan kamera ke QR Akses Ujian di layar pengawas
			</p>
			<div class="aspect-square w-full max-w-72 rounded-3xl border-4 border-white/90 shadow-[0_0_0_100vmax_rgba(0,0,0,0.45)]" />
			<UButton
				block
				size="xl"
				color="neutral"
				icon="i-lucide-x"
				label="Batal"
				class="mb-4 max-w-sm"
				@click="cancelScan"
			/>
		</div>

		<main
			v-show="!cameraOpen"
			class="safe-area min-h-dvh bg-default flex flex-col"
		>
			<div class="flex-1 w-full max-w-md mx-auto px-4 flex flex-col gap-5">
				<header class="flex items-center gap-3 pt-2">
					<div class="size-11 rounded-xl bg-primary text-inverted flex items-center justify-center shrink-0">
						<UIcon
							name="i-lucide-graduation-cap"
							class="size-6"
						/>
					</div>
					<div class="min-w-0">
						<h1 class="text-lg font-bold text-highlighted leading-tight">
							NILUJI Siswa
						</h1>
						<p class="text-sm text-muted">
							Masuk ke ujian di ruang kelas
						</p>
					</div>
				</header>

				<UCard>
					<div class="space-y-4">
						<div>
							<h2 class="font-semibold text-highlighted">
								Sambungkan ke server ujian
							</h2>
							<p class="text-sm text-muted mt-1">
								Pindai QR Akses Ujian di layar pengawas, atau ketik alamat yang ditampilkan pengawas.
							</p>
						</div>

						<UButton
							v-if="info?.mobile"
							block
							size="xl"
							icon="i-lucide-scan-qr-code"
							label="Pindai QR Akses Ujian"
							:loading="scanning"
							:disabled="busy && !scanning"
							@click="scan"
						/>

						<USeparator
							v-if="info?.mobile"
							label="atau"
						/>

						<form
							class="space-y-3"
							@submit.prevent="connect()"
						>
							<UFormField
								label="Alamat server"
								hint="Contoh: 192.168.1.10"
							>
								<UInput
									v-model="address"
									size="xl"
									class="w-full"
									icon="i-lucide-server"
									placeholder="192.168.1.10"
									inputmode="url"
									autocapitalize="off"
									autocomplete="off"
									:spellcheck="false"
									:disabled="busy"
								/>
							</UFormField>
							<UButton
								type="submit"
								block
								size="xl"
								:color="info?.mobile ? 'neutral' : 'primary'"
								:variant="info?.mobile ? 'outline' : 'solid'"
								icon="i-lucide-log-in"
								label="Masuk ke Ujian"
								:loading="connecting"
								:disabled="busy && !connecting"
							/>
						</form>

						<UAlert
							v-if="errorMessage"
							color="error"
							variant="subtle"
							icon="i-lucide-wifi-off"
							title="Belum tersambung"
							:description="errorMessage"
						/>

						<UAlert
							v-if="cameraDenied"
							color="warning"
							variant="subtle"
							icon="i-lucide-camera-off"
							title="Izin kamera ditolak"
							description="Izinkan kamera untuk memindai QR, atau ketik alamat server secara manual."
							:actions="[{ label: 'Buka Pengaturan', color: 'warning', variant: 'outline', onClick: () => backend.openCameraSettings() }]"
						/>
					</div>
				</UCard>

				<UCard variant="subtle">
					<div class="flex items-start gap-3">
						<UIcon
							name="i-lucide-notebook-pen"
							class="size-5 mt-0.5 shrink-0 text-primary"
						/>
						<div class="min-w-0 flex-1 space-y-3">
							<div>
								<p class="font-semibold text-highlighted">
									Belum ada server ujian?
								</p>
								<p class="text-sm text-muted mt-1">
									Coba ujian contoh berisi 5 soal di HP ini. Jawabannya tidak dikirim ke mana pun.
								</p>
							</div>
							<UButton
								to="/contoh"
								color="primary"
								variant="soft"
								icon="i-lucide-play"
								label="Coba Ujian Contoh"
								:disabled="busy"
							/>
						</div>
					</div>
				</UCard>

				<UButton
					v-if="savedAddress && savedAddress !== address"
					color="neutral"
					variant="soft"
					icon="i-lucide-history"
					:label="`Pakai alamat terakhir: ${savedAddress}`"
					class="justify-center"
					:disabled="busy"
					@click="address = savedAddress"
				/>

				<UCard variant="subtle">
					<div class="space-y-3 text-sm">
						<p class="font-semibold text-highlighted">
							Selama ujian
						</p>
						<ul class="space-y-2 text-muted">
							<li class="flex gap-2">
								<UIcon
									name="i-lucide-pin"
									class="size-4 mt-0.5 shrink-0 text-primary"
								/>
								<span>Android akan meminta izin menyematkan aplikasi. Setujui supaya aplikasi lain tidak bisa dibuka.</span>
							</li>
							<li class="flex gap-2">
								<UIcon
									name="i-lucide-shield"
									class="size-4 mt-0.5 shrink-0 text-primary"
								/>
								<span>Tangkapan layar dan rekam layar diblokir, dan layar tetap menyala.</span>
							</li>
							<li class="flex gap-2">
								<UIcon
									name="i-lucide-settings"
									class="size-4 mt-0.5 shrink-0 text-primary"
								/>
								<span>Opsi pengembang dan USB debugging harus mati. Selama menyala, ujian dari server tidak bisa dikerjakan.</span>
							</li>
							<li class="flex gap-2">
								<UIcon
									name="i-lucide-arrow-left"
									class="size-4 mt-0.5 shrink-0 text-primary"
								/>
								<span>Tombol kembali meminta konfirmasi sebelum keluar. Jawaban yang sudah tersimpan tetap aman di server.</span>
							</li>
						</ul>
					</div>
				</UCard>

				<p class="text-xs text-dimmed text-center mt-auto pb-2">
					NILUJI Siswa{{ info ? ` v${info.version}` : "" }} • Hanya membuka server ujian yang dipilih
				</p>
			</div>
		</main>
	</div>
</template>

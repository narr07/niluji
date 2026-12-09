<script lang="ts" setup>
	import type { PilihanModeRingan } from "~/composables/usePerangkat";
	import { invoke } from "@tauri-apps/api/core";

	// NILUJI Server untuk Android (IFP dan HP guru): cek kesiapan perangkat, Mode Ringan, dan
	// mematikan server ujian.

	interface ServerInfo {
		port: number | null
		lanIp: string | null
		lanIps?: string[]
	}

	const toast = useToast();
	const { info, modeRingan, pilihanModeRingan, muat, aturModeRingan } = usePerangkat();

	const server = ref<ServerInfo | null>(null);
	const mematikan = ref(false);

	const gb = (mb: number | null | undefined) => (mb == null ? "Tidak terbaca" : `${(mb / 1024).toLocaleString("id-ID", { maximumFractionDigits: 1 })} GB`);

	const alamat = computed(() => {
		const s = server.value;
		if (!s?.port) return [];
		const ips = s.lanIps?.length ? s.lanIps : (s.lanIp ? [s.lanIp] : []);
		return ips.map((ip) => (s.port === 80 ? ip : `${ip}:${s.port}`));
	});

	const cek = computed(() => {
		const i = info.value;
		return [
			{
				label: "RAM",
				nilai: gb(i?.ramMb),
				ok: i?.ramCukup ?? true,
				saran: "Minimal 4 GB. Di bawah itu, pakai hanya untuk kelompok kecil dan tutup aplikasi lain."
			},
			{
				label: "Ruang kosong",
				nilai: gb(i?.ruangKosongMb),
				ok: i?.ruangCukup ?? true,
				saran: "Minimal 3 GB untuk database, gambar soal, dan backup. Hapus file yang tidak terpakai."
			},
			{
				label: "Jaringan",
				nilai: alamat.value.length ? alamat.value.join(", ") : "Belum tersambung",
				ok: alamat.value.length > 0,
				saran: "Sambungkan ke WiFi sekolah (IFP sebaiknya lewat kabel LAN), atau nyalakan hotspot untuk kelompok kecil."
			}
		];
	});

	const pilihanMode: { label: string, value: PilihanModeRingan, description: string }[] = [
		{ label: "Otomatis", value: "otomatis", description: "Nyala sendiri di perangkat ber-RAM 5 GB atau kurang." },
		{ label: "Selalu nyala", value: "nyala", description: "Animasi dimatikan dan pembaruan Pantau Langsung tiap 5 detik." },
		{ label: "Mati", value: "mati", description: "Tampilan penuh. Pilih bila perangkat terasa lancar." }
	];

	const modeDipilih = computed({
		get: () => pilihanModeRingan.value,
		set: (v: PilihanModeRingan) => aturModeRingan(v)
	});

	const muatServer = async () => {
		try {
			server.value = await invoke<ServerInfo>("get_server_info");
		} catch {
			server.value = null;
		}
	};

	const matikan = async () => {
		const ok = await confirmDelete({
			title: "Matikan server ujian?",
			description: "Siswa tidak bisa masuk atau mengirim jawaban sampai NILUJI Server dibuka lagi. Server tidak bisa dimatikan selama masih ada siswa yang mengerjakan.",
			confirmLabel: "Matikan server"
		});
		if (!ok) return;
		mematikan.value = true;
		try {
			await invoke("matikan_server");
		} catch (error) {
			toast.add({
				title: "Server tetap berjalan",
				description: error instanceof Error ? error.message : String(error),
				icon: "lucide:shield-alert",
				color: "warning"
			});
			mematikan.value = false;
		}
	};

	onMounted(() => {
		void muat();
		void muatServer();
	});
</script>

<template>
	<div class="grid gap-4 lg:grid-cols-2">
		<UPageCard
			title="Cek Kesiapan"
			description="Periksa sebelum ujian dimulai. Server ujian berjalan di perangkat ini selama aplikasi terbuka atau berjalan di latar."
			icon="i-lucide-clipboard-check"
			class="lg:col-span-2">
			<div class="divide-y divide-default">
				<div
					v-for="c in cek"
					:key="c.label"
					class="py-3 first:pt-0 last:pb-0 flex flex-col gap-1 sm:flex-row sm:items-start sm:justify-between sm:gap-4">
					<div class="flex items-center gap-2">
						<UIcon
							:name="c.ok ? 'i-lucide-check-circle-2' : 'i-lucide-alert-triangle'"
							:class="c.ok ? 'text-success' : 'text-warning'"
							class="size-5 shrink-0" />
						<span class="font-medium text-highlighted">{{ c.label }}</span>
					</div>
					<div class="sm:text-right min-w-0">
						<p class="font-mono text-sm break-all">
							{{ c.nilai }}
						</p>
						<p v-if="!c.ok" class="text-xs text-warning mt-0.5">
							{{ c.saran }}
						</p>
					</div>
				</div>
			</div>

			<UAlert
				color="neutral"
				variant="subtle"
				icon="i-lucide-battery-charging"
				title="Selama ujian"
				class="mt-4">
				<template #description>
					<ul class="list-disc ps-4 space-y-1">
						<li>Sambungkan perangkat ke charger.</li>
						<li>Di HP: buka Setelan › Aplikasi › NILUJI Server › Baterai, pilih <b>Tidak dibatasi</b>.</li>
						<li>Di IFP: matikan standby otomatis dan penghemat daya selama ujian.</li>
						<li>Notifikasi "Server ujian NILUJI aktif" menandakan server berjalan walau layar mati.</li>
					</ul>
				</template>
			</UAlert>

			<UButton
				icon="lucide:refresh-cw"
				variant="soft"
				color="neutral"
				size="sm"
				class="mt-4"
				@click="muatServer">
				Periksa ulang jaringan
			</UButton>
		</UPageCard>

		<UPageCard
			title="Mode Ringan"
			description="Meringankan tampilan admin di HP ber-RAM kecil. Ujian siswa tidak berubah sama sekali."
			icon="i-lucide-feather">
			<template #header>
				<UBadge
					:color="modeRingan ? 'success' : 'neutral'"
					variant="subtle"
					size="sm"
					class="mb-1">
					{{ modeRingan ? "Sedang aktif" : "Tidak aktif" }}
				</UBadge>
			</template>
			<URadioGroup
				v-model="modeDipilih"
				:items="pilihanMode"
				variant="card"
				class="mt-2" />
		</UPageCard>

		<UPageCard
			title="Matikan Server"
			description="Menutup NILUJI Server dan menghentikan server ujian. Menekan tombol Kembali atau membuka aplikasi lain tidak mematikan server."
			icon="i-lucide-power">
			<UButton
				icon="lucide:power"
				color="error"
				variant="soft"
				class="mt-2"
				:loading="mematikan"
				@click="matikan">
				Matikan server
			</UButton>
		</UPageCard>
	</div>
</template>

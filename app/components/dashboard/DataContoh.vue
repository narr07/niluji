<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	// Kartu "data contoh" di Dashboard: menawarkan data contoh selama aplikasi masih kosong, dan
	// selama data contoh ada, menunjukkan cara mencoba sisi siswa di perangkat yang sama.
	const props = defineProps<{
		/** Belum ada siswa maupun ujian. */
		kosong: boolean
		/** Ada ujian bertoken CONTOH. */
		adaContoh: boolean
		port: number | null | undefined
	}>();
	const emit = defineEmits<{ berubah: [] }>();

	const toast = useToast();
	const { copy, copied } = useClipboard();
	const proses = ref(false);

	// 127.0.0.1 selalu bisa dibuka dari Chrome di perangkat ini, walau tidak tersambung WiFi.
	const alamatLokal = computed(() => (props.port ? `http://127.0.0.1${props.port === 80 ? "" : `:${props.port}`}/cbt` : ""));

	const jalankan = async (kerja: () => Promise<void>, berhasil: string) => {
		proses.value = true;
		try {
			await kerja();
			toast.add({ title: berhasil, icon: "lucide:check", color: "success" });
		} catch (error) {
			toast.add({ title: "Gagal", description: String(error), icon: "lucide:x", color: "error" });
		} finally {
			proses.value = false;
			emit("berubah");
		}
	};

	// Gagal di tengah jalan: bersihkan sisanya, karena tanpa ujian contoh tombol hapus tidak muncul.
	const isi = () => jalankan(() => buatDataContoh(invoke).catch(async (error) => {
		await hapusDataContoh(invoke).catch(() => {});
		throw error;
	}), "Data contoh dibuat");
	const hapus = () => jalankan(() => hapusDataContoh(invoke), "Data contoh dihapus");
</script>

<template>
	<UCard v-if="adaContoh">
		<div class="space-y-3">
			<div class="flex items-start gap-3">
				<UIcon name="lucide:flask-conical" class="mt-0.5 size-5 shrink-0 text-primary" />
				<div class="space-y-1">
					<p class="font-semibold text-highlighted">
						Data contoh aktif
					</p>
					<p class="text-sm text-muted">
						Coba sebagai siswa di perangkat ini: buka alamat di bawah di Chrome, masukkan NISN
						<span class="font-mono font-semibold text-highlighted">{{ SISWA_CONTOH[0]!.nisn }}</span>, lalu token
						<span class="font-mono font-semibold text-highlighted">{{ TOKEN_CONTOH }}</span>.
					</p>
				</div>
			</div>
			<div v-if="alamatLokal" class="flex flex-wrap items-center gap-2">
				<code class="rounded bg-elevated px-2 py-1 text-sm">{{ alamatLokal }}</code>
				<UButton
					size="sm"
					color="neutral"
					variant="outline"
					:icon="copied ? 'lucide:check' : 'lucide:copy'"
					:label="copied ? 'Tersalin' : 'Salin alamat'"
					@click="copy(alamatLokal)" />
			</div>
			<UButton
				size="sm"
				color="error"
				variant="soft"
				icon="lucide:trash-2"
				label="Hapus data contoh"
				:loading="proses"
				@click="hapus" />
		</div>
	</UCard>

	<UCard v-else-if="kosong">
		<div class="flex flex-wrap items-center justify-between gap-3">
			<div class="flex items-start gap-3">
				<UIcon name="lucide:flask-conical" class="mt-0.5 size-5 shrink-0 text-primary" />
				<div>
					<p class="font-semibold text-highlighted">
						Ingin mencoba dulu?
					</p>
					<p class="text-sm text-muted">
						Isi 3 siswa fiktif, 5 soal, dan 1 ujian aktif bertoken {{ TOKEN_CONTOH }}. Bisa dihapus kapan saja.
					</p>
				</div>
			</div>
			<UButton
				icon="lucide:flask-conical"
				label="Isi data contoh"
				:loading="proses"
				@click="isi" />
		</div>
	</UCard>
</template>

<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	// Backup manual dan pemulihan database. Dipakai di Pengaturan › Backup & Reset dan di Tentang › Fitur.

	interface BackupInfo {
		fileName: string
		path: string
		sizeBytes: number
		createdAt: number
		kind: "harian" | "manual" | "sebelum-perubahan" | "sebelum-reset"
	}

	const toast = useToast();

	const backingUp = ref(false);
	const backups = ref<BackupInfo[]>([]);
	const latestBackup = computed(() => backups.value[0]);

	const formatSize = (bytes: number) => `${(bytes / 1024).toFixed(0)} KB`;
	const formatDate = (unixSeconds: number) => new Date(unixSeconds * 1000).toLocaleString("id-ID");

	const kindLabel: Record<BackupInfo["kind"], string> = {
		"harian": "Harian",
		"manual": "Manual",
		"sebelum-perubahan": "Sebelum perubahan",
		"sebelum-reset": "Sebelum reset"
	};
	const selectedBackup = ref<string>();
	const restoring = ref(false);
	const backupItems = computed(() => backups.value.map((b) => ({
		label: `${kindLabel[b.kind]} · ${formatDate(b.createdAt)} · ${formatSize(b.sizeBytes)}`,
		value: b.fileName
	})));

	const restoreSelected = async () => {
		const fileName = selectedBackup.value;
		if (!fileName) return;
		const ok = await confirmDelete({
			title: "Pulihkan database dari backup ini?",
			description: "Semua data saat ini diganti dengan isi backup. Salinan kondisi sekarang dibuat otomatis lebih dulu, jadi langkah ini masih bisa dibatalkan.",
			confirmLabel: "Pulihkan"
		});
		if (!ok) return;
		restoring.value = true;
		try {
			await invoke("restore_backup", { fileName });
			toast.add({ title: "Database dipulihkan", icon: "lucide:check", color: "success" });
			reloadNuxtApp({ force: true });
		} catch (error) {
			toast.add({
				title: "Pemulihan gagal",
				description: error instanceof Error ? error.message : String(error),
				icon: "lucide:x",
				color: "error"
			});
		} finally {
			restoring.value = false;
		}
	};

	const loadBackups = async () => {
		backups.value = await invoke<BackupInfo[]>("list_backups");
	};

	const backupNow = async () => {
		backingUp.value = true;
		try {
			const info = await invoke<BackupInfo>("backup_now");
			toast.add({
				title: "Backup selesai",
				description: `Disimpan sebagai ${info.fileName}`,
				icon: "lucide:check",
				color: "success"
			});
			await loadBackups();
		} catch (error) {
			toast.add({
				title: "Backup gagal",
				description: error instanceof Error ? error.message : String(error),
				icon: "lucide:x",
				color: "error"
			});
		} finally {
			backingUp.value = false;
		}
	};

	onMounted(loadBackups);

	defineExpose({ loadBackups });
</script>

<template>
	<UPageCard
		title="Backup Database"
		description="Backup harian dibuat saat aplikasi dibuka dan diperbarui tiap jam, disimpan untuk 14 hari pemakaian. Gambar soal ikut dicadangkan."
		icon="i-lucide-database-backup">
		<p v-if="latestBackup" class="text-xs text-muted mt-2">
			Backup terakhir: {{ formatDate(latestBackup.createdAt) }} ({{ formatSize(latestBackup.sizeBytes) }}), {{ backups.length }} backup tersimpan
		</p>
		<UButton
			icon="lucide:database-backup"
			variant="soft"
			size="sm"
			class="mt-3"
			:loading="backingUp"
			@click="backupNow">
			Backup Sekarang
		</UButton>

		<div v-if="backupItems.length" class="mt-4 space-y-2 border-t border-default pt-3">
			<UFormField label="Pulihkan dari backup">
				<USelectMenu
					v-model="selectedBackup"
					:items="backupItems"
					value-key="value"
					placeholder="Pilih backup"
					class="w-full" />
			</UFormField>
			<UButton
				icon="lucide:history"
				variant="soft"
				color="warning"
				size="sm"
				:loading="restoring"
				:disabled="!selectedBackup"
				@click="restoreSelected">
				Pulihkan
			</UButton>
		</div>

		<PengaturanPindahLaptop @selesai="loadBackups" />
	</UPageCard>
</template>

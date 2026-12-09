<script lang="ts" setup>
	import { getName, getVersion } from "@tauri-apps/api/app";

	const appName = ref("Niluji");
	const appVersion = ref("");

	// Cek pembaruan manual. Bila ada versi baru, jendela pembaruan (UpdateNotifier) terbuka.
	const { checking, error: updateError, cek } = useUpdater();
	const pesanUpdate = ref("");
	const android = isAndroidApp();
	const PLAY_STORE = "https://play.google.com/store/apps/details?id=com.narr07.niluji.server";
	const bukaPlayStore = async () => {
		const { open } = await import("@tauri-apps/plugin-shell");
		await open(PLAY_STORE);
	};
	const periksaPembaruan = async () => {
		pesanUpdate.value = "";
		const ada = await cek();
		if (!ada && !updateError.value) pesanUpdate.value = "NILUJI sudah versi terbaru.";
	};

	onMounted(async () => {
		try {
			[appName.value, appVersion.value] = await Promise.all([getName(), getVersion()]);
		} catch {
			// Tidak fatal
		}
	});

	const stacks = [
		{ label: "Nuxt 4", icon: "i-simple-icons-nuxtdotjs" },
		{ label: "Nuxt UI 4", icon: "i-simple-icons-nuxtdotjs" },
		{ label: "Tailwind CSS 4", icon: "i-simple-icons-tailwindcss" },
		{ label: "Tauri 2 (Rust)", icon: "i-simple-icons-tauri" },
		{ label: "SQLite", icon: "i-simple-icons-sqlite" },
		{ label: "axum (Rust)", icon: "i-lucide-server" }
	];
</script>

<template>
	<div class="space-y-6 w-full">
		<UCard variant="subtle">
			<div class="flex items-center gap-4">
				<img src="/logo.png" alt="Logo Niluji" class="size-16 shrink-0">
				<div class="min-w-0">
					<div class="flex items-center gap-2 flex-wrap">
						<h2 class="text-xl font-bold">
							{{ appName }}
						</h2>
						<UBadge color="primary" variant="subtle" size="sm">
							v{{ appVersion || "..." }}
						</UBadge>
					</div>
					<p class="text-sm text-muted mt-0.5">
						Platform CBT offline untuk sekolah
					</p>
				</div>
			</div>
			<p class="text-sm text-toned leading-relaxed mt-4">
				Guru mengelola bank soal, ujian, dan hasil dari satu aplikasi {{ android ? "di HP atau IFP" : "desktop" }}; siswa
				mengerjakan ujian lewat browser di jaringan lokal yang sama tanpa internet.
			</p>
			<div v-if="android" class="mt-4">
				<UButton icon="lucide:store" variant="soft" @click="bukaPlayStore">
					Cek pembaruan di Play Store
				</UButton>
			</div>
			<div v-else class="mt-4 flex flex-wrap items-center gap-3">
				<UButton
					icon="lucide:refresh-cw"
					variant="soft"
					:loading="checking"
					@click="periksaPembaruan">
					Cek pembaruan
				</UButton>
				<span v-if="pesanUpdate" class="text-sm text-success">{{ pesanUpdate }}</span>
				<span v-else-if="updateError" class="text-sm text-error">{{ updateError }}</span>
			</div>
			<p v-if="!android" class="text-xs text-muted mt-2">
				NILUJI juga memeriksa pembaruan otomatis setiap kali dibuka saat ada internet.
			</p>
		</UCard>

		<div class="grid gap-4 sm:grid-cols-2">
			<UCard>
				<template #header>
					<span class="font-semibold">Teknologi</span>
				</template>
				<div class="flex flex-wrap gap-2">
					<UBadge
						v-for="s in stacks"
						:key="s.label"
						:icon="s.icon"
						color="neutral"
						variant="subtle"
						size="md">
						{{ s.label }}
					</UBadge>
				</div>
				<p class="text-xs text-muted mt-3">
					Server HTTP tertanam untuk ujian siswa di jaringan lokal, tanpa internet.
				</p>
			</UCard>

			<UCard>
				<template #header>
					<span class="font-semibold">Tentang Pembuat</span>
				</template>
				<UUser
					name="narr07"
					description="Pembuat & pengelola Niluji"
					:avatar="{ src: 'https://github.com/narr07.png' }"
					to="https://github.com/narr07"
					target="_blank" />
				<UButton
					to="https://github.com/narr07/niluji"
					target="_blank"
					icon="i-simple-icons-github"
					variant="soft"
					color="neutral"
					size="sm"
					class="mt-3">
					Kode Sumber
				</UButton>
			</UCard>
		</div>
	</div>
</template>

<script lang="ts" setup>
	definePageMeta({
		hideFromNav: true
	});

	const links = computed(() => [[
		{ label: "Data Sekolah", icon: "lucide:school", to: "/pengaturan", exact: true },
		{ label: "Data Kelas", icon: "lucide:layers", to: "/pengaturan/kelas" },
		{ label: "Data Pelajaran", icon: "lucide:book-open", to: "/pengaturan/pelajaran" },
		{ label: "Tarik Data Siswa", icon: "lucide:users", to: "/pengaturan/tarik-data-siswa" },
		{ label: "Tarik Soal Online", icon: "lucide:cloud-download", to: "/pengaturan/tarik-soal-online" },
		{ label: "Tarik Paket Sekolah", icon: "lucide:package", to: "/pengaturan/tarik-paket" },
		{ label: "Backup & Reset", icon: "lucide:database-backup", to: "/pengaturan/data" },
		...(isAndroidApp() ? [{ label: "Perangkat & Server", icon: "lucide:server", to: "/pengaturan/perangkat" }] : [])
	]]);
</script>

<template>
	<UDashboardPanel id="pengaturan">
		<template #header>
			<UDashboardNavbar title="Pengaturan">
				<template #leading>
					<UDashboardSidebarCollapse />
				</template>
			</UDashboardNavbar>

			<UDashboardToolbar>
				<UNavigationMenu :items="links" highlight class="-mx-1 flex-1" />
			</UDashboardToolbar>
		</template>

		<template #body>
			<NuxtPage />
		</template>
	</UDashboardPanel>
</template>

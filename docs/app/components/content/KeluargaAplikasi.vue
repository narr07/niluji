<script setup lang="ts">
	// Tautan ke empat aplikasi sekolah. `ini` = aplikasi pemilik situs, ditandai dan tidak ditautkan.
	defineProps<{ ini: string }>();

	const APLIKASI = [
		{ nama: "NILUJI", teks: "Ujian CBT lewat WiFi sekolah, tanpa internet.", untuk: "guru dan pengawas", to: "https://niluji.permadi.dev" },
		{ nama: "NILAPOR", teks: "Nilai dan rapor SD dari data Dapodik.", untuk: "guru, wali kelas, admin", to: "https://nilapor.permadi.dev" },
		{ nama: "SiLajur", teks: "SPJ dan laporan BOSP dari data ARKAS.", untuk: "bendahara", to: "https://lajur.web.id" },
		{ nama: "NIDATA", teks: "Checklist dan dokumen administrasi SD.", untuk: "operator dan kepala sekolah", to: "https://nidata.permadi.dev" }
	];
</script>

<template>
	<ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
		<li v-for="a in APLIKASI" :key="a.nama">
			<component
				:is="a.nama === ini ? 'div' : 'a'"
				:href="a.nama === ini ? undefined : a.to"
				class="block h-full rounded-xl border p-5 transition"
				:class="a.nama === ini ? 'border-primary/50 bg-primary/5' : 'border-default hover:-translate-y-0.5 hover:border-primary/50 motion-reduce:hover:translate-y-0'"
			>
				<img
					:src="`/keluarga/${a.nama.toLowerCase()}.svg`"
					alt=""
					width="40"
					height="40"
					class="size-10 rounded-lg"
				>
				<p class="mt-3 font-semibold text-highlighted">
					{{ a.nama }}
					<span v-if="a.nama === ini" class="ms-1 text-xs font-medium text-primary">Situs ini</span>
				</p>
				<p class="mt-1 text-sm text-muted">
					{{ a.teks }}
				</p>
				<p class="mt-3 text-xs font-medium text-toned">
					Untuk {{ a.untuk }}
				</p>
			</component>
		</li>
	</ul>
</template>

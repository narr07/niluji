<script setup lang="ts">
	// Isi rilis terbaru di beranda. Data dari useRilisKini: catatan rilis saat situs dibangun, lalu
	// diganti rilis terbaru dari GitHub begitu terbaca di browser.
	defineProps<{ nama: string; catatan?: string }>();

	const { versi, sorotan } = await useRilisKini();
</script>

<template>
	<div class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] lg:gap-12">
		<div>
			<p class="text-sm font-semibold text-primary">
				Versi terbaru
			</p>
			<p class="mt-2 text-5xl font-bold tracking-tight text-highlighted tabular-nums sm:text-6xl">
				{{ versi }}
			</p>
			<h2 class="mt-4 text-lg font-semibold text-pretty text-highlighted">
				Yang baru di {{ nama }}
			</h2>
			<p class="mt-1 text-sm text-muted">
				Diambil dari catatan rilis, jadi selalu sesuai dengan versi yang Anda unduh.
			</p>
			<UButton
				v-if="catatan"
				class="mt-4"
				:to="catatan"
				color="neutral"
				variant="outline"
				trailing-icon="i-lucide-arrow-right"
				label="Semua catatan rilis"
			/>
		</div>
		<ul class="divide-y divide-default border-y border-default">
			<li v-for="s in sorotan" :key="s.versi + s.judul" class="flex gap-4 py-5">
				<UBadge color="primary" variant="subtle" class="shrink-0 self-start font-mono">
					{{ s.versi }}
				</UBadge>
				<div class="min-w-0">
					<h3 class="font-semibold text-highlighted">
						{{ s.judul }}
					</h3>
					<p class="mt-1 line-clamp-3 text-sm leading-relaxed text-muted">
						{{ s.teks }}
					</p>
				</div>
			</li>
		</ul>
	</div>
</template>

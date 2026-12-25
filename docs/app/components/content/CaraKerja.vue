<script setup lang="ts">
	import type { Layar } from "./LayarContoh.vue";

	// Langkah kerja di beranda: daftar langkah di kiri, gambar layarnya di kanan. Berganti sendiri
	// sampai pengunjung memilih langkah; tombol jeda tersedia.
	const props = defineProps<{
		langkah: { ikon: string; judul: string; teks: string; to?: string; layar: Layar }[];
	}>();

	const { wadah, aktif, jalan, tampak, ditahan } = useGiliran(() => props.langkah.length, 5000);

	function pilih(i: number) {
		aktif.value = i;
		jalan.value = false;
	}
</script>

<template>
	<div
		ref="wadah"
		class="grid items-center gap-8 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)] lg:gap-14"
		@mouseenter="ditahan = true"
		@mouseleave="ditahan = false"
		@focusin="ditahan = true"
		@focusout="ditahan = false"
	>
		<div>
			<ol class="flex gap-2 lg:flex-col">
				<li v-for="(l, i) in langkah" :key="i" class="flex-1">
					<button
						type="button"
						class="relative flex w-full cursor-pointer items-start justify-center gap-4 overflow-hidden rounded-xl p-3 text-left transition-colors outline-primary/50 focus-visible:outline-3 lg:justify-start lg:p-4"
						:class="i === aktif ? 'bg-elevated' : 'hover:bg-elevated/50'"
						:aria-pressed="i === aktif"
						@click="pilih(i)"
					>
						<span
							class="grid size-10 shrink-0 place-items-center rounded-lg transition-colors"
							:class="i === aktif ? 'bg-primary text-inverted' : 'bg-primary/10 text-primary'"
						>
							<UIcon :name="l.ikon" class="size-5" />
						</span>
						<span class="sr-only lg:not-sr-only">
							<span class="block font-semibold text-highlighted">{{ i + 1 }}. {{ l.judul }}</span>
							<span class="mt-1 block text-sm leading-relaxed text-muted">{{ l.teks }}</span>
						</span>
						<span v-if="i === aktif && jalan && tampak && !ditahan" class="hitung absolute inset-x-0 bottom-0 h-0.5 bg-primary" />
					</button>
				</li>
			</ol>
			<UButton
				class="mt-3"
				size="xs"
				color="neutral"
				variant="ghost"
				:icon="jalan ? 'i-lucide-pause' : 'i-lucide-play'"
				:label="jalan ? 'Jeda' : 'Putar otomatis'"
				@click="jalan = !jalan"
			/>
		</div>

		<!-- Semua layar ditumpuk di sel yang sama supaya tinggi halaman tidak berubah saat berganti. -->
		<div class="grid min-w-0">
			<div
				v-for="(l, i) in langkah"
				:key="i"
				class="col-start-1 row-start-1 min-w-0 self-center transition-opacity duration-300"
				:class="i === aktif ? '' : 'invisible opacity-0'"
			>
				<div class="mb-5 lg:hidden">
					<p class="font-semibold text-highlighted">
						{{ i + 1 }}. {{ l.judul }}
					</p>
					<p class="mt-1 text-sm leading-relaxed text-muted">
						{{ l.teks }}
					</p>
				</div>
				<LayarContoh v-bind="l.layar" :main="tampak && i === aktif" />
				<UButton
					v-if="l.to"
					class="mt-4"
					:to="l.to"
					size="sm"
					variant="link"
					trailing-icon="i-lucide-arrow-right"
					:label="`Panduan: ${l.judul}`"
				/>
			</div>
		</div>
	</div>
</template>

<style scoped>
	.hitung {
		transform-origin: left;
		animation: cara-hitung 5s linear both;
	}
	@keyframes cara-hitung {
		from { transform: scaleX(0); }
	}
</style>

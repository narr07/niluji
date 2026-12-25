<script setup lang="ts">
	// Gambar alur bernomor untuk halaman panduan: langkah yang menyala berpindah satu per satu.
	const props = defineProps<{
		langkah: { ikon: string; judul: string; teks?: string }[];
		keterangan?: string;
	}>();

	const { wadah, aktif, jalan, ditahan } = useGiliran(() => props.langkah.length, 2200);
</script>

<template>
	<figure
		ref="wadah"
		class="alur not-prose my-6 rounded-xl border border-default bg-elevated/40 p-4 sm:p-5"
		@mouseenter="ditahan = true"
		@mouseleave="ditahan = false"
	>
		<ol class="alur-daftar">
			<li
				v-for="(l, i) in langkah"
				:key="i"
				class="alur-butir"
				:data-aktif="!jalan || i === aktif"
			>
				<span class="alur-ikon relative grid size-12 shrink-0 place-items-center rounded-xl">
					<UIcon :name="l.ikon" class="size-6" />
					<span class="absolute -top-2 -left-2 grid size-5 place-items-center rounded-full bg-inverted text-[11px] font-bold text-inverted">{{ i + 1 }}</span>
				</span>
				<span class="min-w-0">
					<span class="block text-sm font-semibold text-highlighted">{{ l.judul }}</span>
					<span v-if="l.teks" class="mt-0.5 block text-xs leading-relaxed text-muted">{{ l.teks }}</span>
				</span>
			</li>
		</ol>
		<figcaption v-if="keterangan" class="mt-4 text-center text-xs text-muted">
			{{ keterangan }}
		</figcaption>
	</figure>
</template>

<style scoped>
	.alur {
		container-type: inline-size;
	}
	.alur-daftar {
		display: flex;
		flex-direction: column;
		gap: 1.75rem;
	}
	.alur-butir {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.875rem;
		flex: 1 1 0;
	}
	.alur-ikon {
		z-index: 1;
		color: var(--ui-primary);
		background: color-mix(in oklab, var(--ui-primary) 12%, var(--ui-bg));
		transition: background-color 0.4s, color 0.4s, transform 0.4s;
	}
	.alur-butir[data-aktif="true"] .alur-ikon {
		color: var(--ui-bg);
		background: var(--ui-primary);
	}
	/* Garis penghubung putus-putus yang mengalir ke langkah berikutnya. */
	.alur-butir:not(:last-child)::after {
		content: "";
		position: absolute;
		left: 1.4375rem;
		top: calc(50% + 1.5rem);
		width: 2px;
		height: calc(100% - 1.25rem);
		min-height: 1.25rem;
		background: repeating-linear-gradient(180deg, var(--ui-primary) 0 5px, transparent 5px 10px);
		background-size: 2px 10px;
		opacity: 0.6;
		animation: alur-turun 0.8s linear infinite;
	}
	@container (min-width: 36rem) {
		.alur-daftar {
			flex-direction: row;
			gap: 1rem;
		}
		.alur-butir {
			flex-direction: column;
			align-items: center;
			text-align: center;
		}
		.alur-butir:not(:last-child)::after {
			left: calc(50% + 2rem);
			top: 1.4375rem;
			width: calc(100% - 3rem);
			height: 2px;
			min-height: 0;
			background: repeating-linear-gradient(90deg, var(--ui-primary) 0 5px, transparent 5px 10px);
			background-size: 10px 2px;
			animation-name: alur-kanan;
		}
		.alur-butir[data-aktif="true"] .alur-ikon {
			transform: translateY(-3px);
		}
	}
	@keyframes alur-turun {
		to { background-position: 0 10px; }
	}
	@keyframes alur-kanan {
		to { background-position: 10px 0; }
	}
	@media (prefers-reduced-motion: reduce) {
		.alur-butir::after { animation: none !important; }
		.alur-ikon { transition: none; transform: none !important; }
	}
</style>

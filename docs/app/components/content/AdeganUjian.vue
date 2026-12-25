<script setup lang="ts">
	// Gambar utama beranda: laptop guru mengirim soal lewat WiFi sekolah, jawaban siswa kembali ke laptop.
	const { wadah, aktif } = useGiliran(() => 4, 1800);

	const SISWA = [
		{ nama: "Siswa A", x: 34, isi: [30, 52, 74, 96] },
		{ nama: "Siswa B", x: 250, isi: [20, 45, 60, 88] },
		{ nama: "Siswa C", x: 466, isi: [38, 58, 82, 100] }
	];
	// Jawaban yang dipilih tiap HP berganti mengikuti putaran, supaya terlihat sedang dikerjakan.
	const pilihan = (hp: number) => (aktif.value + hp) % 3;
</script>

<template>
	<div ref="wadah" class="adegan w-full">
		<svg
			viewBox="0 0 640 520"
			role="img"
			aria-labelledby="adegan-judul"
			class="h-auto w-full"
		>
			<title id="adegan-judul">Laptop guru terhubung ke tiga HP siswa lewat WiFi sekolah tanpa internet. Kemajuan tiap siswa tampil di laptop guru.</title>

			<!-- Jalur data -->
			<g
				fill="none"
				stroke="var(--ui-primary)"
				stroke-width="2.5"
				stroke-dasharray="5 7"
				opacity="0.55"
			>
				<path class="jalur" d="M320 214V262" />
				<path class="jalur" d="M296 292C200 300 104 296 104 348" />
				<path class="jalur" d="M320 312V348" />
				<path class="jalur" d="M344 292C440 300 536 296 536 348" />
			</g>
			<circle
				v-for="(j, i) in ['M320 214V262C300 300 104 280 104 348', 'M320 214V348', 'M320 214V262C340 300 536 280 536 348']"
				:key="i"
				r="6"
				class="paket"
				:style="{ 'offsetPath': `path('${j}')`, '--i': i }"
			/>

			<!-- Laptop guru -->
			<rect
				x="180"
				y="16"
				width="280"
				height="180"
				rx="14"
				class="badan"
			/>
			<rect
				x="192"
				y="28"
				width="256"
				height="156"
				rx="6"
				class="layar"
			/>
			<path d="M150 196H490L474 214H166Z" class="badan" />
			<text x="206" y="52" class="judul">Pantau Langsung</text>
			<g v-for="(s, i) in SISWA" :key="s.nama" :transform="`translate(206 ${74 + i * 34})`">
				<text y="10" class="kecil">{{ s.nama }}</text>
				<rect
					x="62"
					y="2"
					width="124"
					height="9"
					rx="4.5"
					class="alas"
				/>
				<rect
					x="62"
					y="2"
					width="124"
					height="9"
					rx="4.5"
					class="isi"
					:style="{ transform: `scaleX(${s.isi[aktif]! / 100})` }"
				/>
				<text
					x="228"
					y="11"
					class="kecil"
					text-anchor="end"
				>{{ s.isi[aktif] }}%</text>
			</g>

			<!-- WiFi sekolah -->
			<circle
				cx="320"
				cy="286"
				r="27"
				class="wifi"
			/>
			<g
				fill="none"
				stroke="var(--ui-bg)"
				stroke-width="3.5"
				stroke-linecap="round"
			>
				<path class="gelombang" style="--i: 2" d="M306 281A20 20 0 0 1 334 281" />
				<path class="gelombang" style="--i: 1" d="M311 288A13 13 0 0 1 329 288" />
			</g>
			<circle
				cx="320"
				cy="296"
				r="3"
				fill="var(--ui-bg)"
			/>
			<text x="360" y="272" class="label">WiFi sekolah</text>

			<!-- HP siswa -->
			<g v-for="(s, i) in SISWA" :key="i" :transform="`translate(${s.x} 348)`">
				<rect
					width="140"
					height="160"
					rx="18"
					class="badan"
				/>
				<rect
					x="8"
					y="8"
					width="124"
					height="144"
					rx="11"
					class="layar"
				/>
				<rect
					x="20"
					y="24"
					width="96"
					height="7"
					rx="3.5"
					class="tulisan"
				/>
				<rect
					x="20"
					y="37"
					width="66"
					height="7"
					rx="3.5"
					class="tulisan"
				/>
				<g
					v-for="o in 3"
					:key="o"
					:transform="`translate(20 ${56 + (o - 1) * 29})`"
					class="opsi"
					:class="{ terpilih: pilihan(i) === o - 1 }"
				>
					<rect width="100" height="23" rx="6" />
					<circle cx="13" cy="11.5" r="5.5" />
					<text x="13" y="14.5" text-anchor="middle">{{ "ABC"[o - 1] }}</text>
				</g>
			</g>
		</svg>
		<p class="mt-3 flex flex-wrap justify-center gap-x-6 gap-y-1 text-sm text-muted">
			<span class="inline-flex items-center gap-1.5"><UIcon name="i-lucide-wifi-off" class="size-4 text-primary" /> Tidak perlu kuota</span>
			<span class="inline-flex items-center gap-1.5"><UIcon name="i-lucide-smartphone" class="size-4 text-primary" /> Siswa cukup membuka browser</span>
		</p>
	</div>
</template>

<style scoped>
	.badan { fill: var(--ui-text-highlighted); }
	.layar { fill: var(--ui-bg); }
	.alas, .tulisan { fill: var(--ui-bg-accented); }
	.isi {
		fill: var(--ui-primary);
		transform-box: fill-box;
		transform-origin: left;
		transition: transform 0.9s ease;
	}
	.wifi, .paket { fill: var(--ui-primary); }
	.judul { font: 700 15px var(--font-sans); fill: var(--ui-text-highlighted); }
	.kecil { font: 500 12px var(--font-sans); fill: var(--ui-text-toned); }
	.label { font: 600 14px var(--font-sans); fill: var(--ui-text-highlighted); }
	.opsi rect { fill: var(--ui-bg-elevated); transition: fill 0.4s; }
	.opsi circle { fill: var(--ui-bg); stroke: var(--ui-border-accented); transition: fill 0.4s; }
	.opsi text { font: 700 8px var(--font-sans); fill: var(--ui-text-muted); }
	.terpilih rect { fill: color-mix(in oklab, var(--ui-primary) 28%, var(--ui-bg)); }
	.terpilih circle { fill: var(--ui-primary); }
	.terpilih text { fill: var(--ui-bg); }
	.paket { display: none; }
	@media (prefers-reduced-motion: no-preference) {
		.jalur { animation: jalur 1s linear infinite; }
		.gelombang { animation: gelombang 1.8s ease-in-out calc(var(--i) * 0.25s) infinite; }
		.paket {
			display: inline;
			animation: paket 2.7s ease-in-out calc(var(--i) * 0.9s) infinite;
		}
	}
	@keyframes jalur { to { stroke-dashoffset: -12; } }
	@keyframes gelombang { 50% { opacity: 0.25; } }
	@keyframes paket {
		from { offset-distance: 0%; opacity: 0; }
		15%, 85% { opacity: 1; }
		to { offset-distance: 100%; opacity: 0; }
	}
</style>

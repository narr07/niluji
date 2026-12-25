<script setup lang="ts">
	// Gambar layar aplikasi yang disederhanakan (data contoh, bukan tangkapan layar). Isinya muncul
	// baris demi baris saat terlihat. Sel tabel berawalan "ok:", "tunggu:", atau "salah:" jadi lencana.
	export interface Layar {
		jenis: "tabel" | "formulir" | "dokumen" | "hp" | "daftar" | "folder" | "gambar";
		judul?: string;
		kolom?: string[];
		baris?: string[][];
		isian?: { label: string; nilai: string }[];
		tombol?: string;
		hasil?: string;
		kop?: string;
		ttd?: string;
		soal?: string;
		opsi?: string[];
		pilih?: number;
		butir?: { teks: string; selesai?: boolean; tingkat?: number; ikon?: string }[];
		src?: string;
		alt?: string;
	}

	const props = defineProps<Layar & { main?: boolean }>();

	// `main` diisi CaraKerja saat langkahnya aktif. Kalau dipakai sendiri, animasi mulai saat terlihat.
	const { wadah, tampak } = useGiliran(() => 1);
	const pernah = ref(false);
	watch(tampak, t => t && (pernah.value = true));
	const jalan = computed(() => props.main ?? pernah.value);

	const WARNA = { ok: "success", tunggu: "warning", salah: "error" } as const;
	function sel(isi: string) {
		const m = /^(ok|tunggu|salah):(.+)$/.exec(isi);
		return m ? { teks: m[2]!, warna: WARNA[m[1] as keyof typeof WARNA] } : { teks: isi };
	}
</script>

<template>
	<figure ref="wadah" class="layar not-prose" :class="{ jalan }">
		<img
			v-if="jenis === 'gambar'"
			:src="src"
			:alt="alt"
			loading="lazy"
			class="muncul w-full rounded-xl border border-default shadow-xl"
		>

		<!-- HP siswa/guru -->
		<div v-else-if="jenis === 'hp'" class="mx-auto w-56 rounded-[2rem] border-[6px] border-inverted bg-default p-4 shadow-xl">
			<div class="mx-auto mb-3 h-1 w-12 rounded-full bg-accented" />
			<p class="flex items-center justify-between text-xs font-semibold text-highlighted">
				{{ judul }}
				<span v-if="hasil" class="rounded-md bg-primary/10 px-1.5 py-0.5 text-[11px] text-primary tabular-nums">{{ hasil }}</span>
			</p>
			<p class="mt-3 text-sm leading-snug text-default">
				{{ soal }}
			</p>
			<ul class="mt-3 space-y-2">
				<li
					v-for="(o, i) in opsi"
					:key="i"
					class="muncul flex items-center gap-2 rounded-lg border border-default px-2.5 py-2 text-xs text-default"
					:class="{ terpilih: i === pilih }"
					:style="{ '--i': i }"
				>
					<span class="bulat grid size-5 shrink-0 place-items-center rounded-full border border-accented text-[10px] font-bold">{{ "ABCDE"[i] }}</span>
					{{ o }}
				</li>
			</ul>
			<p v-if="tombol" class="muncul mt-4 rounded-lg bg-primary py-2 text-center text-xs font-semibold text-inverted" :style="{ '--i': (opsi?.length ?? 0) + 1 }">
				{{ tombol }}
			</p>
		</div>

		<!-- Lembar cetak -->
		<div v-else-if="jenis === 'dokumen'" class="lembar mx-auto w-full max-w-sm bg-white p-6 text-slate-700 shadow-xl ring-1 ring-slate-200">
			<div class="flex items-center gap-3 border-b-2 border-slate-700 pb-2">
				<span class="grid size-9 shrink-0 place-items-center rounded-full border-2 border-slate-400 text-slate-400"><UIcon name="i-lucide-school" class="size-5" /></span>
				<span class="flex-1 text-center text-xs font-bold text-slate-800 uppercase">{{ kop }}</span>
			</div>
			<p class="my-3 text-center text-sm font-bold text-slate-900">
				{{ judul }}
			</p>
			<dl class="space-y-1.5 text-xs">
				<div
					v-for="(d, i) in isian"
					:key="i"
					class="muncul grid grid-cols-[7rem_1fr] gap-2 border-b border-dashed border-slate-200 pb-1"
					:style="{ '--i': i }"
				>
					<dt>{{ d.label }}</dt>
					<dd class="font-semibold text-slate-900">
						{{ d.nilai }}
					</dd>
				</div>
			</dl>
			<div v-if="ttd" class="muncul mt-5 ml-auto w-32 text-center text-xs" :style="{ '--i': (isian?.length ?? 0) + 1 }">
				{{ ttd }}
				<svg viewBox="0 0 120 40" class="mx-auto h-9 text-primary" aria-hidden="true">
					<path
						class="paraf"
						d="M8 28c14-26 22-24 18-4s14-18 22-14-8 18 6 14 16-20 24-14 6 14 32 2"
						fill="none"
						stroke="currentColor"
						stroke-width="2.5"
						stroke-linecap="round"
						pathLength="1"
					/>
				</svg>
			</div>
		</div>

		<!-- Jendela aplikasi -->
		<div v-else class="overflow-hidden rounded-xl border border-default bg-default shadow-xl">
			<div class="flex items-center gap-1.5 border-b border-default bg-elevated/60 px-4 py-2.5">
				<span class="size-2.5 rounded-full bg-accented" />
				<span class="size-2.5 rounded-full bg-accented" />
				<span class="size-2.5 rounded-full bg-accented" />
				<span class="ms-2 truncate text-xs font-semibold text-toned">{{ judul }}</span>
			</div>
			<div class="p-4 sm:p-5">
				<table v-if="jenis === 'tabel'" class="w-full text-left text-xs sm:text-sm">
					<thead>
						<tr class="border-b border-default text-muted">
							<th v-for="k in kolom" :key="k" class="py-2 pe-2 font-medium">
								{{ k }}
							</th>
						</tr>
					</thead>
					<tbody>
						<tr
							v-for="(b, i) in baris"
							:key="i"
							class="muncul border-b border-default last:border-0"
							:style="{ '--i': i }"
						>
							<td
								v-for="(s, j) in b"
								:key="j"
								class="py-2.5 pe-2 text-default tabular-nums"
								:class="{ 'font-medium text-highlighted': j === 0 }"
							>
								<UBadge
									v-if="sel(s).warna"
									:color="sel(s).warna"
									variant="subtle"
									size="sm"
								>
									{{ sel(s).teks }}
								</UBadge>
								<template v-else>
									{{ s }}
								</template>
							</td>
						</tr>
					</tbody>
				</table>

				<div v-else-if="jenis === 'formulir'" class="space-y-3">
					<div v-for="(f, i) in isian" :key="i">
						<p class="mb-1 text-xs font-medium text-muted">
							{{ f.label }}
						</p>
						<p class="rounded-md border border-accented px-3 py-2 text-sm text-highlighted">
							<span class="ketik" :style="{ '--i': i }">{{ f.nilai }}</span>
						</p>
					</div>
				</div>

				<ul v-else class="space-y-2.5">
					<li
						v-for="(b, i) in butir"
						:key="i"
						class="muncul flex items-center gap-2.5 text-sm text-default"
						:style="{ '--i': i, 'paddingInlineStart': `${(b.tingkat ?? 0) * 1.25}rem` }"
					>
						<UIcon
							:name="b.ikon ?? (jenis === 'folder' ? 'i-lucide-folder' : b.selesai ? 'i-lucide-circle-check' : 'i-lucide-circle')"
							class="size-5 shrink-0"
							:class="jenis === 'folder' || b.selesai ? 'text-primary' : 'text-dimmed'"
						/>
						<span class="min-w-0 break-words">{{ b.teks }}</span>
					</li>
				</ul>

				<div v-if="tombol || hasil" class="muncul mt-4 flex flex-wrap items-center gap-3" :style="{ '--i': (isian ?? baris ?? butir ?? []).length + 1 }">
					<span v-if="tombol" class="tombol rounded-md bg-primary px-3 py-1.5 text-sm font-semibold text-inverted">{{ tombol }}</span>
					<span v-if="hasil" class="flex items-center gap-1.5 text-xs font-medium text-primary">
						<UIcon name="i-lucide-check" class="size-4 shrink-0" />{{ hasil }}
					</span>
				</div>
			</div>
		</div>
	</figure>
</template>

<style scoped>
	.lembar {
		border-radius: 2px;
	}
	.terpilih {
		border-color: var(--ui-primary);
		background: color-mix(in oklab, var(--ui-primary) 12%, transparent);
	}
	.terpilih .bulat {
		border-color: var(--ui-primary);
		background: var(--ui-primary);
		color: var(--ui-bg);
	}
	/* Tanpa kelas .jalan (belum terlihat, atau tanpa JavaScript) semua isi tetap tampil utuh. */
	@media (prefers-reduced-motion: no-preference) {
		.jalan .muncul {
			animation: layar-muncul 0.45s ease-out both;
			animation-delay: calc(var(--i, 0) * 0.22s + 0.1s);
		}
		.jalan .ketik {
			display: inline-block;
			animation: layar-ketik 0.6s steps(18, end) both;
			animation-delay: calc(var(--i, 0) * 0.5s + 0.1s);
		}
		.jalan .tombol {
			animation: layar-tekan 0.5s ease-in-out 1.9s;
		}
		.jalan .paraf {
			stroke-dasharray: 1;
			animation: layar-paraf 1s ease-out 1.6s both;
		}
	}
	@keyframes layar-muncul {
		from { opacity: 0; transform: translateY(8px); }
	}
	@keyframes layar-ketik {
		from { clip-path: inset(0 100% 0 0); }
		to { clip-path: inset(0 0 0 0); }
	}
	@keyframes layar-tekan {
		50% { transform: scale(0.94); }
	}
	@keyframes layar-paraf {
		from { stroke-dashoffset: 1; }
		to { stroke-dashoffset: 0; }
	}
</style>

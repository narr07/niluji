<script setup lang="ts">
// Ujian contoh tanpa server: soal ada di aplikasi, jawaban hanya disimpan di memori halaman ini.
// Dipakai siswa untuk mencoba cara mengerjakan, dan oleh peninjau toko aplikasi.

interface Soal {
	tanya: string;
	pilihan: string[];
	kunci: number;
}

const SOAL: Soal[] = [
	{ tanya: "Hasil dari 25 + 17 adalah ...", pilihan: ["32", "42", "43", "52"], kunci: 1 },
	{ tanya: "Planet yang paling dekat dengan Matahari adalah ...", pilihan: ["Venus", "Bumi", "Merkurius", "Mars"], kunci: 2 },
	{ tanya: "Hewan yang makanannya tumbuhan disebut ...", pilihan: ["Karnivora", "Herbivora", "Omnivora", "Insektivora"], kunci: 1 },
	{ tanya: "Bunyi sila pertama Pancasila adalah ...", pilihan: ["Kemanusiaan yang adil dan beradab", "Persatuan Indonesia", "Ketuhanan Yang Maha Esa", "Keadilan sosial bagi seluruh rakyat Indonesia"], kunci: 2 },
	{ tanya: "Lawan kata \"tinggi\" adalah ...", pilihan: ["Panjang", "Rendah", "Besar", "Lebar"], kunci: 1 }
];
const HURUF = ["A", "B", "C", "D"];
const DURASI = 10 * 60;

const nomor = ref(0);
const jawaban = ref<(number | undefined)[]>(SOAL.map(() => undefined));
const sisa = ref(DURASI);
const selesai = ref(false);
const konfirmasi = ref(false);

const soal = computed(() => SOAL[nomor.value]!);
const pilihan = computed(() => soal.value.pilihan.map((teks, i) => ({ label: `${HURUF[i]}. ${teks}`, value: i })));
const dijawab = computed(() => jawaban.value.filter(j => j !== undefined).length);
const benar = computed(() => SOAL.filter((s, i) => jawaban.value[i] === s.kunci).length);
const nilai = computed(() => Math.round((benar.value / SOAL.length) * 100));
const waktu = computed(() => `${String(Math.floor(sisa.value / 60)).padStart(2, "0")}:${String(sisa.value % 60).padStart(2, "0")}`);

const pilih = computed({
	get: () => jawaban.value[nomor.value],
	set: (v) => {
		jawaban.value[nomor.value] = v;
	}
});

let timer: ReturnType<typeof setInterval> | undefined;
const kumpulkan = () => {
	konfirmasi.value = false;
	selesai.value = true;
	clearInterval(timer);
	window.scrollTo({ top: 0 });
};
const mulai = () => {
	nomor.value = 0;
	jawaban.value = SOAL.map(() => undefined);
	sisa.value = DURASI;
	selesai.value = false;
	clearInterval(timer);
	timer = setInterval(() => {
		sisa.value -= 1;
		if (sisa.value <= 0) kumpulkan();
	}, 1000);
};
onMounted(mulai);
onBeforeUnmount(() => clearInterval(timer));
</script>

<template>
	<main class="safe-area min-h-dvh bg-default flex flex-col">
		<div class="flex-1 w-full max-w-md mx-auto px-4 flex flex-col gap-4">
			<header class="flex items-center justify-between gap-3 pt-2">
				<div class="min-w-0">
					<h1 class="text-lg font-bold text-highlighted leading-tight">
						Ujian Contoh
					</h1>
					<p class="text-sm text-muted">
						Latihan di HP ini, tanpa server
					</p>
				</div>
				<UBadge
					v-if="!selesai"
					:color="sisa <= 60 ? 'error' : 'neutral'"
					variant="subtle"
					size="lg"
					icon="i-lucide-timer"
					:label="waktu"
				/>
			</header>

			<template v-if="!selesai">
				<div class="flex flex-wrap gap-2">
					<UButton
						v-for="(_, i) in SOAL"
						:key="i"
						:label="String(i + 1)"
						:color="i === nomor ? 'primary' : 'neutral'"
						:variant="i === nomor ? 'solid' : jawaban[i] !== undefined ? 'soft' : 'outline'"
						:aria-label="`Soal ${i + 1}`"
						class="size-11 justify-center"
						@click="nomor = i"
					/>
				</div>

				<UCard>
					<div class="space-y-4">
						<p class="text-sm text-muted">
							Soal {{ nomor + 1 }} dari {{ SOAL.length }}
						</p>
						<p class="font-medium text-highlighted">
							{{ soal.tanya }}
						</p>
						<URadioGroup
							v-model="pilih"
							:items="pilihan"
							variant="card"
							size="lg"
						/>
					</div>
				</UCard>

				<div class="grid grid-cols-2 gap-3">
					<UButton
						size="xl"
						color="neutral"
						variant="outline"
						icon="i-lucide-chevron-left"
						label="Sebelumnya"
						class="justify-center"
						:disabled="nomor === 0"
						@click="nomor -= 1"
					/>
					<UButton
						v-if="nomor < SOAL.length - 1"
						size="xl"
						trailing-icon="i-lucide-chevron-right"
						label="Berikutnya"
						class="justify-center"
						@click="nomor += 1"
					/>
					<UButton
						v-else
						size="xl"
						color="success"
						icon="i-lucide-check"
						label="Selesai"
						class="justify-center"
						@click="konfirmasi = true"
					/>
				</div>

				<UAlert
					color="info"
					variant="subtle"
					icon="i-lucide-info"
					description="Ini hanya contoh. Pada ujian sungguhan, soal datang dari server sekolah dan jawaban tersimpan di sana."
				/>
			</template>

			<template v-else>
				<UCard>
					<div class="text-center space-y-2 py-2">
						<p class="text-sm text-muted">
							Nilai
						</p>
						<p class="text-5xl font-bold text-highlighted">
							{{ nilai }}
						</p>
						<p class="text-sm text-muted">
							{{ benar }} dari {{ SOAL.length }} soal benar
						</p>
					</div>
				</UCard>

				<UCard>
					<ul class="space-y-3 text-sm">
						<li
							v-for="(s, i) in SOAL"
							:key="i"
							class="flex gap-2"
						>
							<UIcon
								:name="jawaban[i] === s.kunci ? 'i-lucide-circle-check' : 'i-lucide-circle-x'"
								:class="jawaban[i] === s.kunci ? 'text-success' : 'text-error'"
								class="size-5 shrink-0"
							/>
							<span class="text-default">
								{{ i + 1 }}. {{ s.tanya }}
								<span class="block text-muted">Jawaban benar: {{ HURUF[s.kunci] }}. {{ s.pilihan[s.kunci] }}</span>
							</span>
						</li>
					</ul>
				</UCard>

				<div class="grid grid-cols-2 gap-3">
					<UButton
						size="xl"
						color="neutral"
						variant="outline"
						icon="i-lucide-rotate-ccw"
						label="Ulangi"
						class="justify-center"
						@click="mulai"
					/>
					<UButton
						to="/"
						size="xl"
						icon="i-lucide-house"
						label="Layar Awal"
						class="justify-center"
					/>
				</div>
			</template>
		</div>

		<UModal
			v-model:open="konfirmasi"
			title="Selesaikan ujian contoh?"
			:description="`${dijawab} dari ${SOAL.length} soal sudah dijawab.`"
		>
			<template #footer>
				<div class="flex w-full justify-end gap-2">
					<UButton
						color="neutral"
						variant="outline"
						label="Periksa Lagi"
						@click="konfirmasi = false"
					/>
					<UButton
						color="success"
						label="Ya, selesai"
						@click="kumpulkan"
					/>
				</div>
			</template>
		</UModal>
	</main>
</template>

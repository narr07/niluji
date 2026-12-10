<script lang="ts" setup>
	interface FiturItem {
		judul: string
		menu: string
		icon: string
		ringkasan: string
		isi: string[]
	}

	// Rencana, belum dibuat. Pindahkan ke daftar `fitur` di atas setelah benar-benar ada di aplikasi.
	const segeraHadir: { judul: string, icon: string, ringkasan: string }[] = [
		{ judul: "Soal Dibacakan", icon: "i-lucide-volume-2", ringkasan: "Tombol suara di tiap soal dan pilihan jawaban untuk kelas 1–2 dan siswa yang belum lancar membaca, tanpa internet." },
		{ judul: "Tipe Soal Baru", icon: "i-lucide-list-checks", ringkasan: "PG kompleks, benar-salah, menjodohkan, dan isian singkat yang dinilai otomatis." },
		{ judul: "Nilai ke e-Rapor & Ketuntasan", icon: "i-lucide-file-spreadsheet", ringkasan: "Export nilai ke format impor e-Rapor, plus daftar remedial dan pengayaan otomatis berdasarkan KKTP." },
		{ judul: "Import Siswa dari Dapodik", icon: "i-lucide-users", ringkasan: "Data siswa langsung dari file ekspor Dapodik, tersimpan hanya di perangkat sekolah." },
		{ judul: "Berita Acara & Daftar Hadir", icon: "i-lucide-printer", ringkasan: "Dicetak otomatis dari data sesi ujian: siapa hadir dan siapa tidak." },
		{ judul: "Pengawas Ruang dengan PIN", icon: "i-lucide-shield-check", ringkasan: "Pengawas memantau ruangnya sendiri dari HP tanpa bisa mengubah soal; aplikasi admin bisa dikunci dengan PIN." },
		{ judul: "Ujian Susulan", icon: "i-lucide-calendar-plus", ringkasan: "Token khusus untuk siswa tertentu di luar jadwal, tanpa membuka ujian untuk semua." },
		{ judul: "Hasil per Tujuan Pembelajaran", icon: "i-lucide-target", ringkasan: "Soal ditandai TP, sehingga terlihat materi mana yang perlu diulang per kelas dan per siswa." },
		{ judul: "Rekap Butir Soal Gugus", icon: "i-lucide-chart-column", ringkasan: "Gabungan hasil antarsekolah tanpa nama siswa untuk menilai kualitas soal gugus dan menemukan kunci yang keliru." },
		{ judul: "Rumus Matematika", icon: "i-lucide-sigma", ringkasan: "Pecahan, akar, dan pangkat tampil rapi di soal dan pilihan jawaban." },
		{ judul: "Mode Latihan", icon: "i-lucide-graduation-cap", ringkasan: "Siswa langsung melihat pembahasan setelah selesai, untuk ulangan harian atau persiapan SAS." },
		{ judul: "Kenyamanan Membaca", icon: "i-lucide-type", ringkasan: "Siswa bisa memperbesar huruf dan memakai mode kontras tinggi di layar ujian." }
	];

	const fitur: FiturItem[] = [
		{
			judul: "Import dari Naskah Soal Word",
			menu: "Bank Soal > (dalam Jenis Ujian) > Import dari Word",
			icon: "i-lucide-file-text",
			ringkasan: "Naskah soal Word (.docx) + kunci jawaban terpisah, langsung jadi soal tanpa diketik ulang.",
			isi: [
				"Pilih file naskah soal (.docx) dan file kunci jawaban (.docx), sistem otomatis mencocokkan soal dengan jawabannya berdasarkan nomor.",
				"Jumlah soal PG dan esai biasanya terdeteksi otomatis dari file kunci jawaban. Kalau deteksinya salah, angkanya bisa diedit manual sebelum diproses.",
				"Ada tabel preview sesudah diproses: soal yang polanya tidak terbaca jelas ditandai \"Cek manual\". Klik Edit di baris manapun untuk membetulkan, atau Tambah Baris Manual untuk soal di luar yang terdeteksi."
			]
		},
		{
			judul: "Import CSV / Excel",
			menu: "Bank Soal > (dalam Jenis Ujian) > Import CSV / Excel",
			icon: "i-lucide-table",
			ringkasan: "Soal dalam bentuk tabel (kolom soal, pilihan, kunci, skor) diunggah langsung ke jenis ujian yang dibuka.",
			isi: []
		},
		{
			judul: "Tarik Soal Online",
			menu: "Pengaturan > Tarik Soal Online",
			icon: "i-lucide-cloud-download",
			ringkasan: "Tarik bank soal gugus yang dipublikasikan pembuat soal, tanpa impor manual.",
			isi: [
				"Pilih gugus sekolah (diingat untuk pemakaian berikutnya), lalu Kelas, Mata Pelajaran, dan Jenis Ujian. Soal untuk \"semua gugus\" ikut tampil.",
				"Klik Ambil & Preview, cek soalnya, pilih mata pelajaran sekolah tempat soal disimpan, lalu Impor ke Bank Soal. Butuh internet hanya saat menarik."
			]
		},
		{
			judul: "Tarik Paket Sekolah",
			menu: "Pengaturan > Tarik Paket Sekolah",
			icon: "i-lucide-package",
			ringkasan: "Tarik siswa, soal per mata pelajaran, dan jadwal ujian yang disiapkan admin untuk sekolah dan kelas Anda, sekali jalan.",
			isi: [
				"Pilih kecamatan, gugus, sekolah, kelas, dan jenis ujian, lalu ketik NPSN sekolah. NPSN harus sama dengan NPSN di Data Sekolah.",
				"Periksa jumlah siswa (dari Google Sheet), soal, dan jadwalnya, lalu klik Tarik semua. Menarik ulang memperbarui data yang sama, tidak menggandakan.",
				"Ingin mengimpor paket ke sekolah Anda? Hubungi dinar@permadi.dev."
			]
		},
		{
			judul: "Pantau Langsung",
			menu: "Pantau Langsung (atau tombol di Dashboard)",
			icon: "i-lucide-monitor",
			ringkasan: "Awasi ujian yang sedang berjalan dari laptop guru tanpa melihat layar siswa satu per satu.",
			isi: [
				"Daftar siswa menampilkan status, nomor soal yang sedang dibuka, jumlah terjawab, dan sisa waktu. Data diperbarui setiap 3 detik.",
				"Klik siswa untuk melihat soal persis seperti di layarnya (nomor dan pilihan yang sudah diacak). Ketik kata di kotak cari untuk menemukan nomor soal yang ditanyakan siswa.",
				"Aksi per siswa: tambah 10 menit, buka kunci perangkat, paksa kumpulkan, dan Reset agar siswa mengerjakan ulang dari awal."
			]
		},
		{
			judul: "Backup, Pulihkan & Reset",
			menu: "Pengaturan > Backup & Reset",
			icon: "i-lucide-database-backup",
			ringkasan: "Cadangkan database, pulihkan dari backup, atau kosongkan semua data untuk memulai dari awal.",
			isi: [
				"Reset menghapus siswa, soal, jadwal, dan hasil ujian. Data Sekolah, pengaturan, gambar soal, dan semua backup tetap disimpan.",
				"Reset butuh dua konfirmasi: centang pernyataan, lalu ketik RESET. Backup lengkap dibuat otomatis lebih dulu dan bisa dipulihkan."
			]
		},
		{
			judul: "Tarik Data Siswa",
			menu: "Pengaturan > Tarik Data Siswa",
			icon: "i-lucide-users",
			ringkasan: "Tarik data siswa dari spreadsheet online sekolah, tanpa input manual atau CSV.",
			isi: [
				"Ketik nama sekolah (bisa cari sebagian nama, lalu pilih yang persis dari daftar), klik Lihat Pratinjau. Belum ada data yang disimpan.",
				"Periksa status tiap siswa (Baru, Berubah, Sama, Tidak valid), hapus centang yang tidak ingin disimpan, lalu klik Simpan. Backup dibuat otomatis sebelum menyimpan.",
				"Ada kesalahan nama atau NISN di data sumbernya? Klik \"Buka & Edit Data Sumber\" untuk membetulkan langsung di spreadsheet, lalu tarik ulang."
			]
		}
	];

	const exportOpen = ref(false);
	const publikasiOpen = ref(false);
	const paketSekolahOpen = ref(false);
	const paketSekolahMounted = ref(false);
	watch(paketSekolahOpen, (open) => {
		if (open) paketSekolahMounted.value = true;
	});
	// Jendela pembuat soal baru dimuat saat pertama dibuka, lalu tetap terpasang.
	const publikasiMounted = ref(false);
	watch(publikasiOpen, (open) => {
		if (open) publikasiMounted.value = true;
	});

	const { unduh } = useTemplateUnduh();
	const android = isAndroidApp();
</script>

<template>
	<div class="space-y-6 w-full">
		<div class="grid gap-4 sm:grid-cols-2">
			<UPageCard
				v-for="f in fitur"
				:key="f.judul"
				:title="f.judul"
				:description="f.ringkasan"
				:icon="f.icon">
				<template #header>
					<UBadge
						color="neutral"
						variant="subtle"
						size="sm"
						class="mb-1">
						{{ f.menu }}
					</UBadge>
				</template>

				<UCollapsible v-if="f.isi.length" class="mt-1">
					<UButton
						label="Lihat detail"
						color="neutral"
						variant="link"
						trailing-icon="i-lucide-chevron-down"
						size="xs"
						class="px-0" />

					<template #content>
						<div class="space-y-2 text-sm text-toned mt-2">
							<p v-for="(p, i) in f.isi" :key="i">
								{{ p }}
							</p>
						</div>
					</template>
				</UCollapsible>
			</UPageCard>

			<UPageCard
				title="Export Bank Soal"
				description="Keluarkan bank soal menjadi file (Markdown + folder gambar), untuk cadangan atau dibagikan sebagai file."
				icon="i-lucide-upload">
				<p class="text-xs text-muted mt-2">
					Atur PIN Export dulu di Pengaturan &gt; Data Sekolah. File hasil export memuat kunci jawaban,
					jadi jangan unggah soal yang masih akan diujikan ke repo publik.
					<UButton
						label="Unduh contoh format (.zip)"
						variant="link"
						size="xs"
						class="p-0"
						@click="unduh('soal-template-markdown.zip')" />
				</p>
				<UButton
					icon="lucide:download"
					variant="soft"
					size="sm"
					class="mt-3"
					@click="exportOpen = true">
					Export Bank Soal
				</UButton>
			</UPageCard>

			<!-- Publikasi butuh token di penyimpanan kunci desktop; tidak ada di NILUJI Server Android. -->
			<UPageCard
				v-if="!android"
				title="Publikasikan Bank Soal Gugus"
				description="Khusus pembuat soal: terbitkan paket soal per gugus supaya sekolah bisa menariknya lewat Tarik Soal Online."
				icon="i-lucide-upload-cloud">
				<p class="text-xs text-muted mt-2">
					Hanya bisa dipakai dengan token GitHub milik pembuat soal yang punya hak tulis ke repo bank soal.
				</p>
				<UButton
					icon="lucide:upload-cloud"
					variant="soft"
					size="sm"
					class="mt-3"
					@click="publikasiOpen = true">
					Buka
				</UButton>
			</UPageCard>

			<UPageCard
				v-if="!android"
				title="Publikasikan Paket Sekolah"
				description="Khusus admin: satu paket per sekolah dan kelas berisi soal per mapel dan jadwal ujian. Guru tinggal menarik sekali jalan, siswanya ikut dari Google Sheet."
				icon="i-lucide-package">
				<p class="text-xs text-muted mt-2">
					Memakai token dan daftar gugus yang sama dengan Publikasikan Bank Soal Gugus. Data siswa tidak ikut diterbitkan.
				</p>
				<UButton
					icon="lucide:package"
					variant="soft"
					size="sm"
					class="mt-3"
					@click="paketSekolahOpen = true">
					Buka
				</UButton>
			</UPageCard>

			<PengaturanCadanganData />
		</div>

		<div class="space-y-3">
			<div>
				<p class="text-base font-semibold text-highlighted">
					Segera hadir
				</p>
				<p class="text-sm text-muted">
					Fitur yang sedang direncanakan. Urutan dan waktunya bisa berubah.
				</p>
			</div>
			<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
				<UPageCard
					v-for="f in segeraHadir"
					:key="f.judul"
					:title="f.judul"
					:description="f.ringkasan"
					:icon="f.icon"
					variant="subtle">
					<template #header>
						<UBadge
							color="primary"
							variant="soft"
							size="sm"
							class="mb-1">
							Segera hadir
						</UBadge>
					</template>
				</UPageCard>
			</div>
		</div>
	</div>

	<PengaturanExportSoalModal v-model:open="exportOpen" />
	<LazyPengaturanPublikasiSoalModal v-if="publikasiMounted" v-model:open="publikasiOpen" />
	<LazyPengaturanPublikasiPaketSekolahModal v-if="paketSekolahMounted" v-model:open="paketSekolahOpen" />
</template>

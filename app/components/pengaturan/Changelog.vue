<script lang="ts" setup>
	interface ChangelogEntry {
		title: string
		date: string
		badge: string
		badgeColor?: "primary" | "neutral" | "success"
		perubahan: string[]
	}

	const riwayat: ChangelogEntry[] = [
		{
			title: "Periksa Esai Siswa demi Siswa",
			date: "2026-12-15",
			badge: "v1.14.0",
			badgeColor: "success",
			perubahan: [
				"Tombol Sebelumnya dan Berikutnya di Detail & Koreksi: pindah siswa tanpa kembali ke daftar, urutannya sama dengan tabel Hasil.",
				"Tombol Ke yang belum dinilai langsung membuka siswa berikutnya yang esainya belum diberi nilai.",
				"Bila ada nilai esai yang belum disimpan, guru ditanya dulu: Simpan & lanjut, pindah tanpa menyimpan, atau batal."
			]
		},
		{
			title: "Pindah Laptop & Gabung Hasil Ujian",
			date: "2026-12-08",
			badge: "v1.13.0",
			badgeColor: "primary",
			perubahan: [
				"Simpan untuk pindah laptop: semua data dan gambar soal dalam satu file NILUJI pindahan di flashdisk, lengkap dengan panduan langkah.",
				"Ambil dari laptop lain: laptop kosong menerima semua data, laptop yang sudah dipakai kelas lain cukup digabungkan hasil ujiannya tanpa menimpa data.",
				"Pratinjau sebelum menggabungkan, cadangan otomatis, dan menggabungkan file yang sama dua kali tidak menggandakan hasil.",
				"Bobot PG dan esai boleh diubah setelah ujian selesai; Nilai Akhir semua siswa dihitung ulang."
			]
		},
		{
			title: "Analisis Butir Soal & Export Excel",
			date: "2026-12-07",
			badge: "v1.12.0",
			badgeColor: "primary",
			perubahan: [
				"Tab Analisis Soal menampilkan tingkat kesukaran, daya beda, reliabilitas KR-20, dan keputusan per soal, dengan saringan Perlu perhatian.",
				"Peringatan bila kunci soal kemungkinan salah, lengkap dengan saran Nilai Ulang setelah kunci dibetulkan.",
				"Export Analisis Soal ke Excel: ringkasan, analisis PG dan esai, pengecoh, matriks jawaban, dan perbandingan antar-rombel.",
				"Export analisis untuk semua kelas pada satu jenis ujian, atau semua ujian satu kelas, sekaligus dalam satu file .zip.",
				"Siswa yang hanya mengetik alamat IP langsung masuk ke portal ujian, bukan ke tampilan admin."
			]
		},
		{
			title: "Huruf Arab Jelas, Jenis Ujian Tidak Ganda & APK Siswa Lebih Ketat",
			date: "2026-12-05",
			badge: "v1.11.1",
			badgeColor: "primary",
			perubahan: [
				"Huruf Arab terbaca jelas di NILUJI dan di layar siswa karena font Arab dibawa aplikasi sendiri.",
				"Jumlah Jenis Ujian di Dashboard kembali benar; jenis ujian ganda dari tarik paket dibersihkan otomatis.",
				"Tarik Soal Online menampilkan soal per mapel dari paket sekolah yang sudah dipublikasikan.",
				"Aplikasi Android siswa: diblokir selama Opsi pengembang menyala, layar terbagi diblokir, dan ukurannya lebih kecil."
			]
		},
		{
			title: "Pantau Langsung, Reset Ujian Siswa & Hitungan Benar/Salah",
			date: "2026-12-04",
			badge: "v1.11.0",
			badgeColor: "primary",
			perubahan: [
				"Pantau Langsung: daftar siswa yang sedang ujian dengan status, nomor soal yang sedang dibuka, jumlah terjawab, dan sisa waktu, diperbarui setiap 3 detik.",
				"Guru bisa melihat soal persis seperti di layar siswa (nomor dan pilihan yang sudah diacak), lalu mencari kata di soal atau pilihan untuk menemukan nomornya.",
				"Reset ujian satu siswa agar bisa mengerjakan ulang dari awal.",
				"Ekspor rekap dan per siswa kini memuat jumlah PG benar, salah, dan kosong, serta skor per soal.",
				"Halaman ujian siswa lebih ringkas: ukuran huruf dan mode tampilan pindah ke tombol pengaturan.",
				"Kelola Ujian menampilkan kolom Tanggal dan urut menurut jadwal.",
				"Menu Backup & Reset: cadangkan, pulihkan, atau kosongkan semua data dengan backup otomatis lebih dulu."
			]
		},
		{
			title: "Paket Sekolah, Rentang Nilai Esai & File Hasil yang Rapi",
			date: "2026-12-04",
			badge: "v1.10.0",
			badgeColor: "primary",
			perubahan: [
				"Tarik Paket Sekolah: siswa, soal per mata pelajaran, dan jadwal ujian satu kelas ditarik sekali jalan dengan NPSN sekolah.",
				"Rentang nilai esai per ujian (bawaan 0–3, langsung terisi 2), tombol Simpan per soal, dan Simpan semua nilai.",
				"Ekspor Excel berkop sekolah dengan tabel bergaris, warna Benar/Salah, dan satu file per siswa.",
				"Siswa yang me-refresh browser langsung kembali ke ujiannya tanpa mengetik PIN lagi."
			]
		},
		{
			title: "Pembaruan Otomatis",
			date: "2026-12-02",
			badge: "v1.9.0",
			badgeColor: "primary",
			perubahan: [
				"NILUJI memeriksa versi baru setiap kali dibuka saat ada internet, lalu menawarkan tombol Update sekarang beserta catatan rilisnya.",
				"Tombol Cek pembaruan di halaman Tentang untuk memeriksa kapan saja.",
				"File pembaruan ditandatangani dan diperiksa sebelum dipasang. Database, gambar soal, dan backup tetap aman."
			]
		},
		{
			title: "Tabel di Soal, Pilih Kelas Siswa & Banyak Paket Soal Gugus",
			date: "2026-12-02",
			badge: "v1.8.0",
			badgeColor: "primary",
			perubahan: [
				"Impor soal dari Word dan PDF mempertahankan tabel di dalam soal, dan halaman ujian menampilkannya sebagai tabel bergaris.",
				"Editor soal punya menu Tabel untuk menyisipkan tabel serta menambah atau menghapus baris dan kolom.",
				"Tarik Data Siswa dan Impor Siswa dari file bisa memilih kelas/rombel tertentu saja, misalnya hanya 5 · Teja 2.",
				"Tarik Soal Online menampilkan semua paket gugus yang bisa disaring per kelas dan mata pelajaran, lalu beberapa paket ditarik sekaligus."
			]
		},
		{
			title: "Pantau Siswa Keluar Halaman, Pangkat & Simbol Matematika",
			date: "2026-12-01",
			badge: "v1.7.0",
			badgeColor: "primary",
			perubahan: [
				"Pengawas melihat siswa yang keluar dari halaman ujian (pindah tab atau aplikasi, layar dikunci) dan perangkat yang terputus, beserta riwayatnya. Siswa tidak dikunci.",
				"Impor soal dari Word dan PDF membaca pangkat dan indeks bawah, jadi 2² x 3² tidak lagi terbaca 22 x 32.",
				"Editor soal punya tombol pangkat, indeks bawah, dan menu simbol matematika. Di pilihan jawaban, ketik 3^2 untuk 3².",
				"Installer Windows memasang NILUJI di C:\\Program Files\\Niluji untuk semua pengguna dan mencopot versi lama di AppData secara otomatis. Data sekolah tetap aman."
			]
		},
		{
			title: "Bank Soal & Hasil Ujian Satu Halaman, Template Impor Lengkap",
			date: "2026-11-30",
			badge: "v1.6.0",
			badgeColor: "primary",
			perubahan: [
				"Bank Soal dan Hasil Ujian kini satu halaman: kelas, mapel, dan jenis ujian dipilih berjajar di baris atas, dan pilihan terakhir diingat.",
				"Jenis ujian baru dibuat langsung dari kotak pilihannya. STS atau SAS cukup dibuat sekali untuk semua kelas dan mapel.",
				"Hasil Ujian menampilkan kartu setiap ujian beserta jumlah peserta yang selesai dan yang masih mengerjakan, dengan tanda Berlangsung.",
				"Tombol Template berisi contoh untuk setiap format impor: Word, PDF, Excel (.xlsx dan .xls), CSV, Markdown, dan ZIP bergambar.",
				"Impor Excel/CSV mengambil gambar otomatis dari folder gambar di sebelah file soal, dan menyebutkan gambar yang tidak ditemukan.",
				"Peringatan koneksi tidak lagi muncul saat siswa masih mengetik jawaban esai."
			]
		},
		{
			title: "Bank Soal per Gugus, Rombel Siswa & Kartu Peserta A4",
			date: "2026-11-26",
			badge: "v1.5.0",
			badgeColor: "primary",
			perubahan: [
				"Pembuat soal kecamatan bisa menerbitkan paket soal per gugus, dan sekolah menariknya lewat Tarik Soal Online sesuai gugusnya.",
				"Kelas (tingkat) dan rombel siswa kini terpisah. Tulisan seperti IVA atau 4B dibaca sebagai Kelas 4 dengan rombelnya, dan data lama dibetulkan otomatis.",
				"Kartu peserta dicetak 10 per lembar A4 dengan garis potong bersama, tanpa QR alamat ujian yang bisa berubah.",
				"Acak Ulang PIN kembali berfungsi dan meminta konfirmasi lebih dulu.",
				"Halaman Bank Soal lebih cepat terbuka, dan judul kolom tabel siswa tetap terlihat saat digulir.",
				"Import soal dari PDF tidak lagi ditolak."
			]
		},
		{
			title: "Login Siswa Lebih Cepat & Import Soal dari PDF",
			date: "2026-11-26",
			badge: "v1.4.0",
			badgeColor: "primary",
			perubahan: [
				"Siswa cukup memakai NISN dan Token Ujian. Nama siswa ditampilkan untuk dipastikan, dan PIN Kartu hanya diminta pada ujian yang diatur Wajib PIN.",
				"Import Soal dari PDF: nomor soal, opsi, bagian PG/uraian, bacaan bersama, tata letak dua kolom, dan gambar soal dikenali otomatis tanpa internet.",
				"Import Word kini membaca penomoran otomatis Word, opsi di dalam tabel, dan judul berbahasa Inggris. File kunci tidak wajib lagi.",
				"Salah ketik umum di naskah dibetulkan lalu dilaporkan, dan kunci jawaban bisa dipilih langsung di tabel pratinjau.",
				"Contoh Naskah Soal dan Kunci Jawaban Word bisa diunduh lagi dari jendela Import Word.",
				"Aplikasi Android NILUJI Siswa dan pratinjau Tarik Data Siswa sebelum disimpan."
			]
		},
		{
			title: "Keamanan Ujian, Ketepatan Nilai & Perlindungan Hasil",
			date: "2026-11-19",
			badge: "v1.3.0",
			badgeColor: "primary",
			perubahan: [
				"Setiap sesi siswa kini punya token rahasia, sehingga siswa tidak bisa mengubah atau mengumpulkan ujian siswa lain.",
				"Ujian baru mewajibkan PIN, siswa hanya bisa masuk ke ujian kelasnya, dan percobaan login yang salah dibatasi.",
				"Bobot nilai dipakai persis seperti yang diisi guru, dan Nilai Akhir menunggu sampai semua jawaban esai dinilai.",
				"Jawaban terakhir dikirim dulu sebelum ujian dikumpulkan, dan pengumpulan dicoba ulang saat koneksi terganggu.",
				"Hasil ujian tidak berubah saat Bank Soal diedit. Tombol Nilai Ulang tersedia bila kunci jawaban perlu dibetulkan.",
				"Backup harian disimpan untuk 14 hari pemakaian, gambar ikut dicadangkan, dan database bisa dipulihkan dari menu Fitur.",
				"Sesi yang ditinggalkan siswa dikumpulkan otomatis, dan pengawas tetap bisa membukanya lagi dengan tambahan waktu.",
				"PIN Export kini harus ditentukan sendiri oleh sekolah, dan impor Word mendukung opsi E."
			]
		},
		{
			title: "Keamanan Sesi, Kartu Peserta & Peningkatan UI CBT",
			date: "2026-10-31",
			badge: "v1.1.0",
			badgeColor: "primary",
			perubahan: [
				"Kartu Peserta Ujian & PIN 6 Digit: setiap siswa otomatis memiliki PIN unik dan dapat dicetak bersama QR Code akses lokal.",
				"Kunci Perangkat (Single-Device Lock): mencegah satu akun siswa dikerjakan dari 2 perangkat sekaligus, dilengkapi tombol Buka Kunci Perangkat bagi pengawas.",
				"Aksi Pengawas Real-Time: tambah waktu ujian (+10 menit) dan paksa kumpulkan (Force Submit) langsung dari tabel Hasil Ujian.",
				"Acak Opsi Jawaban PG (A-D) secara deterministik per sesi siswa dan penggabungan otomatis Nilai PG + Nilai Esai sesuai bobot persentase.",
				"Portal CBT Siswa diperbarui: tombol Ragu-ragu (bookmark), pengatur ukuran teks (A-/A/A+), indikator status simpan real-time, pintasan keyboard (A-D, R, Panah), dan bilah navigasi bawah khusus HP.",
				"Analisis Pengecoh (Distractor Analysis) per butir soal dan fitur Akses Cepat Paket Soal di halaman Bank Soal."
			]
		},
		{
			title: "Perbaikan & Fitur Tambahan",
			date: "2026-09-22",
			badge: "v1.0.1",
			badgeColor: "neutral",
			perubahan: [
				"Perbaikan bug kritis: soal yang sudah dihapus dari Bank Soal tapi masih dirujuk sesi ujian lama sebelumnya bisa bikin daftar Hasil Ujian, export, bahkan halaman ujian siswa gagal total. Sekarang soal yang hilang dilewati saja, tidak lagi menggagalkan semuanya.",
				"Jawaban siswa sekarang otomatis dicoba simpan ulang kalau koneksi ke server sempat putus (mis. listrik padam sebentar), dengan peringatan di layar dan tombol Selesai dikunci sampai semua jawaban benar-benar tersimpan.",
				"Gambar soal sekarang bisa ditaruh di posisi mana pun di tengah teks pertanyaan (tombol \"Sisipkan Gambar\" di editor), tidak cuma selalu di bawah semua teks.",
				"Tiap pilihan jawaban (A-E) sekarang bisa punya gambar sendiri, cocok untuk soal yang jawabannya berupa gambar.",
				"Opsi acak soal saat membuat ujian dipisah jadi dua: acak untuk soal Pilihan Ganda dan acak untuk soal Esai, bisa diatur sendiri-sendiri.",
				"Urutan soal di laporan Hasil Ujian (detail per siswa) sekarang selalu mengikuti urutan input guru di Bank Soal, bukan urutan acak yang dilihat siswa saat ujian.",
				"Export Hasil Ujian dirombak: \"Export per Siswa\" sekarang berisi rincian jawaban per soal (bukan cuma skor akhir), ada mode borongan semua siswa sekaligus jadi satu file .zip, dan tambahan level export untuk satu kelas penuh (semua mata pelajaran & jenis ujian).",
				"Import Soal sekarang satu tombol dengan tiga pilihan format: Naskah Word, CSV/Excel, dan file Markdown lokal (baru), plus contoh template Word & Markdown yang sudah diuji bisa langsung diimpor.",
				"Semua modal import (Word, CSV/Excel, Markdown, Import Siswa) sekarang mendukung seret-lepas (drag-and-drop) file, tidak cuma klik pilih file.",
				"Import Siswa sekarang menampilkan preview dulu (bisa diedit per baris) sebelum benar-benar disimpan, sama seperti alur Import dari Word.",
				"Backup database otomatis tiap aplikasi dibuka, plus tombol backup manual. 14 backup terakhir disimpan di folder data aplikasi.",
				"Semua tombol hapus di aplikasi sekarang pakai dialog konfirmasi yang seragam (bukan popup browser bawaan), dan Bank Soal dapat fitur pilih beberapa soal lalu hapus sekaligus.",
				"Validasi tambahan: soal pilihan ganda yang diimpor wajib minimal 2 opsi dan kunci jawaban yang cocok (baris bermasalah dilewati, bukan bikin import gagal total), jadwal ujian wajib durasi lebih dari 0 dan jam selesai setelah jam mulai, dan ukuran gambar dibatasi maksimal 10 MB."
			]
		},
		{
			title: "Rilis Awal Niluji",
			date: "2026-09-22",
			badge: "v1.0.0",
			badgeColor: "primary",
			perubahan: [
				"Rebrand dari Nuxtor ke Niluji, termasuk ikon aplikasi.",
				"Pemilih tema warna (primary & neutral) dan mode terang/gelap dipindah ke satu menu Pengaturan di bawah sidebar.",
				"Halaman Panduan langkah-demi-langkah untuk guru, plus halaman Tentang dengan tab About/Fitur/Changelog.",
				"Import soal dari naskah Word (.docx) + kunci jawaban terpisah, dengan preview yang bisa diedit per baris dan baris manual tambahan.",
				"Editor teks soal mendukung format tebal/miring/garis bawah/coret, tampil konsisten di form soal, tabel Bank Soal, halaman ujian siswa, dan halaman penilaian.",
				"Tarik Data Siswa dari Google Sheets, dengan pencarian nama sekolah dan tautan langsung untuk membetulkan data sumber.",
				"Jenis Ujian bisa dibatasi cakupannya (kelas ini saja / semua kelas / mapel ini saja / semua) saat dibuat, dan dihapus dengan pilihan cakupan yang sama supaya tidak ikut terhapus di kelas/mapel lain.",
				"Export Bank Soal ke file Markdown + folder gambar, dibatasi PIN, untuk diunggah ke repo GitHub.",
				"Tarik Soal Online diperbarui membaca format Markdown hasil Export (bukan lagi Excel), dengan pemilihan Jenis Ujian sebelum menarik.",
				"Kelola Ujian dirombak: form pembuatan ujian jadi modal (bukan selalu terbuka), tabel bisa di-expand per baris, tanggal ujian otomatis terisi hari ini, judul ujian otomatis dari jenis soal.",
				"Hasil Ujian sekarang berjenjang sampai ke Jenis Ujian (Kelas > Mata Pelajaran > Jenis Ujian), jadi hasil Ulangan Harian dan STS (misalnya) tidak tercampur.",
				"Export Hasil Ujian ke file Excel (.xlsx), dengan pilihan Semua / per Siswa / Bulanan.",
				"Tombol \"Lihat Hasil\" langsung dari Kelola Ujian ke halaman Hasil Ujian yang sesuai.",
				"Kartu-kartu kelas/pelajaran/jenis dirapikan jadi lebih lebar dan konsisten di seluruh aplikasi.",
				"Halaman login CBT siswa dibuat lebih kontras (warna, ukuran teks, placeholder) supaya lebih gampang dibaca.",
				"Menu E-Rapor ditambahkan (belum aktif, masih \"Coming Soon\")."
			]
		}
	];
</script>

<template>
	<UChangelogVersions>
		<UChangelogVersion
			v-for="entry in riwayat"
			:key="entry.title"
			:title="entry.title"
			:date="entry.date"
			:badge="{ label: entry.badge, color: entry.badgeColor ?? 'primary', variant: 'subtle' }">
			<template #body>
				<ul class="text-sm space-y-2.5">
					<li
						v-for="(p, i) in entry.perubahan"
						:key="i"
						class="flex items-start gap-2.5">
						<UIcon name="i-lucide-circle-check" class="size-4 mt-0.5 shrink-0 text-primary" />
						<span class="text-toned leading-relaxed">{{ p }}</span>
					</li>
				</ul>
			</template>
		</UChangelogVersion>
	</UChangelogVersions>
</template>

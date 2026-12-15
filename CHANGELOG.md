# Catatan Perubahan

## v1.14.0 (2026-12-15)

Rilis ini mempercepat pemeriksaan nilai, terutama esai, di musim penilaian akhir semester.

- **Pindah siswa tanpa kembali ke daftar** (Hasil › Detail & Koreksi). Tombol **Sebelumnya** dan **Berikutnya** ada di bilah atas (selalu terlihat) dan di bawah halaman setelah esai terakhir, lengkap dengan nama siswa dan posisi "Siswa 3 dari 28". Urutannya sama dengan tabel di halaman Hasil, dan tab yang sedang dibuka (Esai atau PG) tetap terbuka.
- **Ke yang belum dinilai.** Satu tombol langsung membuka siswa berikutnya yang sudah mengumpulkan tetapi esainya belum dinilai, beserta jumlah siswa yang masih menunggu.
- **Nilai tidak hilang saat pindah.** Bila masih ada nilai esai yang belum disimpan, guru ditanya dulu: **Simpan & lanjut**, pindah tanpa menyimpan, atau batal.

## v1.13.0 (2026-12-08)

Rilis ini untuk sekolah yang harus memindahkan kelas ke laptop lain di tengah minggu ujian, tanpa kehilangan hasil ujian.

- **Simpan untuk pindah laptop** (Pengaturan › Backup & Reset). Semua data dan gambar soal disimpan dalam satu file `NILUJI pindahan - <sekolah> - <tanggal>` di flashdisk, dengan panduan langkah dan tombol **Tampilkan di folder**. Guru tidak perlu mencari folder data aplikasi.
- **Ambil dari laptop lain.** Laptop yang belum dipakai menerima semua data dari file. Laptop yang sudah dipakai kelas lain cukup **digabungkan hasil ujiannya**: jawaban, nilai, nilai esai, dan riwayat keluar halaman ditambahkan tanpa mengubah data yang sudah ada. Pratinjau menunjukkan apa yang ditambahkan dan ujian mana yang dilewati beserta alasannya; cadangan dibuat otomatis lebih dulu.
- **Bobot PG dan esai boleh diubah setelah ujian selesai.** Ubah Bobot Nilai PG di Kelola Ujian (mis. 70% menjadi 40%), Nilai Akhir semua siswa langsung dihitung ulang.

## v1.12.0 (2026-12-07)

Rilis ini membantu guru menilai mutu soal setelah ujian: soal mana yang terlalu mudah atau sulit, mana yang membedakan siswa pintar dan kurang, dan mana yang kuncinya kemungkinan salah.

- **Tab Analisis Soal lebih lengkap.** Ringkasan peserta, rata-rata, dan reliabilitas (KR-20), lalu setiap soal menampilkan tingkat kesukaran, daya beda, dan keputusan (diterima, revisi, dibuang). Pilihan jawaban diberi warna: pengecoh yang tidak dipilih siapa pun, atau yang justru menarik siswa bernilai tinggi. Ada saringan **Perlu perhatian**.
- **Peringatan "Kunci perlu dicek".** Bila siswa bernilai tinggi justru banyak salah di satu soal, NILUJI menandainya. Betulkan kuncinya di Bank Soal, lalu tekan **Nilai Ulang**.
- **Export Analisis Soal ke Excel** (tombol di tab Analisis Soal dan di menu Export): lembar Ringkasan, Analisis PG, Analisis Esai, Pengecoh, Matriks Jawaban, dan Per Rombel.
- **Satu laptop untuk beberapa kelas.** Export semua analisis untuk satu jenis ujian (semua kelas dan mapel) atau untuk satu kelas sekaligus dalam satu file .zip. Rombel dalam satu kelas digabung lalu dibandingkan di lembar Per Rombel.
- **Siswa cukup mengetik alamat IP.** Membuka `http://alamat-IP` langsung masuk ke portal ujian, tidak lagi ke tampilan admin.

## v1.11.1 (2026-12-05)

Rilis perbaikan untuk persiapan SAS, ditambah aplikasi Android siswa yang lebih ketat dan siap untuk Google Play.

- **Huruf Arab terbaca jelas** di NILUJI dan di layar siswa. Font Arab kini dibawa aplikasi sendiri dan ukurannya disesuaikan, jadi tidak bergantung pada font di komputer atau HP.
- **Jumlah Jenis Ujian di Dashboard kembali benar.** Menarik paket sekolah sebelumnya membuat jenis ujian ganda (satu per mapel). Duplikat yang sudah ada dibersihkan otomatis saat aplikasi dibuka, tanpa mengubah soal.
- **Tarik Soal Online** kini juga menampilkan soal per mapel dari paket sekolah yang sudah dipublikasikan. Bila paket diperbaiki dan dipublikasikan ulang, soal per mapel ikut terbarui.

### NILUJI Siswa (Android) v1.11.1

- Aplikasi tidak bisa dipakai selama Opsi pengembang atau USB debugging menyala.
- Layar terbagi diblokir saat ujian, dan jendela mengambang aplikasi lain disembunyikan (Android 12+).
- Tangkapan layar dan rekam layar diblokir sejak aplikasi dibuka.
- Ukuran lebih kecil: `NILUJI-Siswa-1.11.1.apk` untuk hampir semua HP (arm64), dan `NILUJI-Siswa-1.11.1-arm-hp-lama.apk` untuk HP lama.

## v1.11.0 (2026-12-04)

Rilis ini membantu guru mengawasi ujian tanpa berkeliling melihat layar siswa satu per satu, dan membuat file hasil bisa dihitung ulang dengan tangan.

### Pantau Langsung

- Menu baru **Pantau Langsung** (juga tombol di Dashboard pada setiap ujian). Pilih ujian, lalu lihat daftar siswa dengan status (mengerjakan, keluar halaman, terputus, selesai), nomor soal yang sedang dibuka, jumlah terjawab dan ragu-ragu, serta sisa waktu. Data diperbarui setiap 3 detik.
- Klik seorang siswa untuk melihat soal persis seperti di layarnya: urutan soal dan pilihan yang sudah diacak, jawaban yang dipilih, dan soal yang sedang dibuka. Kunci jawaban disembunyikan kecuali guru menyalakannya.
- Kotak pencarian menemukan kata di soal atau pilihan jawaban dan menunjukkan nomornya di layar siswa itu, misalnya saat siswa bertanya tentang "nomor 8 pilihan C".
- Aksi per siswa: tambah 10 menit, buka kunci perangkat, paksa kumpulkan, dan **Reset** agar siswa bisa mengerjakan ulang dari awal.
- Siswa yang belum masuk ujian ditampilkan terpisah.

### File hasil ujian

- Rekap per kelas punya kolom Jumlah PG, PG Benar, PG Salah, dan PG Kosong.
- File per siswa punya kolom Skor per soal dan baris jumlah di bawah tabel (benar, salah, kosong, serta jumlah esai yang sudah dinilai), jadi guru bisa menghitung ulang dengan tangan.

### Halaman ujian siswa

- Tampilan lebih ringkas supaya siswa fokus ke soal. Ukuran huruf dan mode tampilan (satu per satu atau semua) pindah ke tombol pengaturan.

### Lainnya

- **Kelola Ujian** menampilkan kolom Tanggal dan jam pelaksanaan, dan daftarnya urut menurut jadwal.
- Menu **Pengaturan › Backup & Reset** untuk mencadangkan, memulihkan, atau mengosongkan semua data. Reset butuh dua konfirmasi dan selalu membuat backup lengkap lebih dulu.

## v1.10.0 (2026-12-04)

Rilis ini membuat persiapan SAS lebih cepat. Guru cukup menarik satu paket sekolah untuk mendapatkan siswa, soal, dan jadwal ujian. Rilis ini juga merapikan penilaian esai dan file hasil ujian.

### Paket sekolah

- Menu baru **Pengaturan › Tarik Paket Sekolah**. Pilih kecamatan, gugus, sekolah, kelas, dan jenis ujian, lalu ketik NPSN sekolah. NILUJI menarik siswa (dari Google Sheet data siswa), soal per mata pelajaran, dan jadwal ujian sekaligus.
- Menarik ulang memperbarui data yang sama, tidak menggandakan.
- Admin menerbitkan paket lewat **Publikasikan Paket Sekolah** di halaman Fitur. Token dan daftar gugusnya sama dengan Publikasikan Bank Soal Gugus. Data siswa tidak ikut diterbitkan.

### Penilaian esai

- Setiap ujian bisa diberi rentang nilai esai. Untuk ujian baru, bawaannya 0 sampai 3, dan kolom nilai langsung terisi 2 untuk jawaban yang diisi siswa.
- Mengubah rentang pada ujian yang sudah berjalan menyesuaikan nilai yang sudah diberikan ke batas terdekat.
- Di halaman hasil, setiap soal esai punya tombol **Simpan**. Ada pengingat bila masih ada nilai yang belum disimpan, dan tombol **Simpan semua nilai** untuk menyimpan semuanya sekaligus.

### File hasil ujian

- Ekspor Excel kini berkop sekolah, punya identitas ujian, dan memakai tabel bergaris dengan judul kolom yang ikut tercetak di setiap halaman. Jawaban Benar/Salah diberi warna.
- Rekap diurutkan menurut nama dan diberi nomor. Ekspor per siswa menghasilkan satu file per siswa, dengan satu lembar untuk setiap ujian yang diikutinya.

### Halaman ujian siswa

- Siswa yang tidak sengaja me-refresh browser langsung kembali ke ujiannya tanpa mengetik PIN lagi. Kunci perangkat tetap diperiksa, jadi perangkat lain tetap ditolak.

## v1.9.0 (2026-12-02)

Rilis ini menambah pembaruan otomatis, jadi versi berikutnya tidak perlu diunduh dan dipasang manual lagi.

### Pembaruan otomatis

- Setiap kali dibuka dan ada internet, NILUJI memeriksa versi baru. Bila ada, muncul jendela berisi catatan rilis dan tombol **Update sekarang** untuk mengunduh dan memasangnya.
- Pembaruan bisa juga dicek kapan saja lewat tombol **Cek pembaruan** di halaman Tentang.
- File pembaruan ditandatangani; NILUJI menolak memasang file yang tanda tangannya tidak cocok.
- Database, gambar soal, dan backup tetap aman karena pembaruan hanya mengganti program. Di Windows, pemasangan meminta izin administrator.
- Versi 1.8.0 dan sebelumnya belum punya fitur ini, jadi versi 1.9.0 perlu dipasang manual satu kali. Sesudah itu pembaruan berjalan dari dalam aplikasi.

## v1.8.0 (2026-12-02)

Rilis ini membuat tabel di naskah soal tetap menjadi tabel saat diimpor, dan membuat impor siswa serta tarik soal gugus bisa dipilih lebih spesifik.

### Tabel di soal

- Impor soal dari Word dan PDF kini mempertahankan tabel di dalam soal, misalnya tabel **No. | Alat | Perubahan Energi**. Sebelumnya isi tabel tergabung menjadi baris-baris teks yang sulit dibaca siswa.
- Di PDF, isi sel yang terpotong ke baris berikutnya dan judul kolom yang terdiri dari dua baris ikut terbaca. Opsi jawaban, tabel kunci jawaban, dan soal yang disusun dalam tabel tetap dibaca seperti sebelumnya.
- Halaman ujian siswa, pratinjau soal, dan halaman hasil menampilkan tabel lengkap dengan garisnya.
- Editor soal punya menu **Tabel** untuk menyisipkan tabel serta menambah atau menghapus baris dan kolom.

### Pilih kelas saat mengimpor siswa

- **Tarik Data Siswa** dan **Impor Siswa** dari file Excel/CSV punya pilihan **Kelas**, sehingga bisa mengambil satu atau beberapa kelas/rombel saja, misalnya hanya 5 · Teja 2. Siswa di luar kelas yang dipilih tidak ikut disimpan.

### Tarik banyak paket soal gugus sekaligus

- Setelah memilih gugus, **Tarik Soal Online** menampilkan daftar semua paket soal gugus itu. Daftarnya bisa disaring per kelas dan mata pelajaran (boleh lebih dari satu), lalu beberapa paket dicentang dan ditarik sekaligus.
- Mata pelajaran sekolah dan nama jenis ujian diatur per paket sebelum soal disimpan ke Bank Soal.

## v1.7.0 (2026-12-01)

Rilis ini menambah pemantauan siswa yang keluar dari halaman ujian, membaca pangkat dengan benar saat impor soal, dan memindahkan instalasi Windows ke Program Files.

### Pantau siswa yang keluar dari halaman ujian

- Halaman ujian melaporkan saat siswa pindah tab, membuka aplikasi lain, mengunci layar, atau mengklik jendela lain, dan saat kembali. Siswa tidak dikunci; pengawas yang memutuskan.
- Tabel Hasil Ujian menampilkan **Di luar halaman**, **Keluar 3×**, dan **Terputus** (tidak ada sinyal lebih dari 45 detik). Dashboard menampilkan jumlahnya per ujian aktif, dan halaman Detail siswa menampilkan riwayat keluar beserta lamanya.

### Pangkat dan simbol matematika

- Impor soal dari Word dan PDF kini membaca pangkat dan indeks bawah. Sebelumnya `2² x 3²` terbaca `22 x 32`, sehingga soal bisa salah arti.
- Editor soal punya tombol **Pangkat** (x²), **Indeks bawah** (x₂), dan menu **Simbol** (×, ÷, ±, √, π, °, ≤, ≥, ½, dan lainnya).
- Di pilihan jawaban, ketik `3^2` untuk 3², `x^(n+1)` untuk xⁿ⁺¹, atau `H_2O` untuk H₂O.

### Instalasi Windows

- Installer `.exe` kini memasang NILUJI untuk semua pengguna di `C:\Program Files\Niluji` (sebelumnya per pengguna di `AppData\Local\Niluji`), sehingga saat memasang Windows meminta izin administrator.
- Saat memperbarui, NILUJI versi lama di `AppData\Local` dicopot otomatis supaya tidak ada dua aplikasi. Database, gambar soal, dan backup tetap aman karena disimpan di `AppData\Roaming\com.narr07.niluji`.

## v1.6.0 (2026-11-30)

Rilis ini membuat Bank Soal dan Hasil Ujian jauh lebih ringkas (cukup satu halaman, tanpa berpindah-pindah submenu) dan melengkapi template impor untuk setiap format.

### Bank Soal lebih ringkas

- Bank Soal kini satu halaman. Kelas, mata pelajaran, dan jenis ujian dipilih berjajar di baris atas, dan daftar soal langsung tampil di bawahnya. Tidak perlu lagi membuka empat halaman berturut-turut atau kembali lewat breadcrumb untuk pindah mapel.
- Pilihan terakhir diingat, jadi saat menu Bank Soal dibuka lagi, paket yang sedang dikerjakan langsung terbuka.
- Jenis ujian baru bisa dibuat langsung dari kotak **Jenis Ujian**: ketik namanya lalu tekan Enter. Pilihan awalnya kini **Semua kelas & semua mapel**, sehingga STS atau SAS cukup dibuat sekali. Ganti nama dan hapus ada di tombol ⋮ di sebelahnya.
- Selama pilihan belum lengkap, halaman menampilkan langkah berikutnya dan daftar paket soal yang sudah ada. Klik salah satu paket untuk langsung membukanya.

### Hasil Ujian lebih ringkas

- **Hasil Ujian** juga kini satu halaman dengan pilihan Kelas, Mata Pelajaran, dan Jenis Ujian di baris atas. Daftar siswa dan Analisis Soal tampil di bawahnya sebagai dua tab.
- Sebelum memilih, halaman menampilkan kartu setiap ujian beserta jumlah peserta, yang sudah selesai, dan yang masih mengerjakan. Ujian yang sedang dalam jadwal diberi tanda **Berlangsung**.
- Tombol **Pantau Hasil** di Dashboard dan Kelola Ujian langsung membuka ujiannya. Export per kelas dan per jenis ujian kini ada di satu tombol **Export**.

### Template impor untuk setiap format

- Tombol **Template** baru di sebelah **Import Soal** berisi contoh untuk setiap format yang bisa diimpor: naskah dan kunci jawaban Word dan PDF, Excel (`.xlsx` dan `.xls`) serta CSV untuk PG dan esai, Markdown, dan paket ZIP berisi contoh gambar beserta petunjuk `BACA-SAYA.txt`. Template siswa kini juga tersedia dalam format `.xls`.
- Template disimpan lewat dialog **Simpan sebagai**, jadi letak filenya jelas.
- Impor Excel/CSV kini mengambil gambar otomatis dari folder `gambar` di sebelah file soal (atau folder yang sama), mengikuti aturan impor Markdown. Gambar tidak perlu lagi dipilih satu per satu.
- Gambar yang namanya tidak ditemukan kini disebutkan setelah impor, bukan dilewati diam-diam. Impor Markdown juga menyebut nama gambar yang hilang.
- Contoh Markdown lama merujuk gambar yang tidak ikut terunduh sehingga gagal diimpor. Sekarang tersedia versi `.md` tanpa gambar dan versi ZIP lengkap dengan gambarnya.

### Perbaikan

- Saat siswa mengetik jawaban esai, peringatan kuning "Koneksi sempat melambat atau terputus" tidak lagi muncul selama jeda simpan otomatis. Peringatan itu kini hanya tampil bila pengiriman jawaban benar-benar gagal dan sedang dicoba ulang. Status "Menyimpan..." lalu "Tersimpan" di bagian atas tetap menunjukkan proses simpan seperti biasa.

## v1.5.0 (2026-11-26)

Rilis ini membawa bank soal per gugus untuk pembuat soal kecamatan, pemisahan kelas dan rombel siswa, serta kartu peserta yang lebih hemat kertas.

### Yang perlu dilakukan setelah memperbarui

- Siswa lama yang tersimpan dengan kelas seperti IVA atau VB dibetulkan otomatis saat aplikasi pertama kali dibuka, setelah database dicadangkan. Periksa menu **Siswa**: kalau masih ada kartu **Kelas tidak terdaftar**, daftarkan kelasnya di **Pengaturan › Data Kelas**, lalu klik **Cocokkan kelas otomatis**.
- Cetak ulang kartu peserta bila kartu lama memuat QR alamat ujian. QR di kartu lama bisa menunjuk ke alamat yang sudah berubah.
- Sekolah yang memakai Tarik Soal Online memilih gugusnya sekali di halaman itu.

### Bank soal per gugus

- Pembuat soal kecamatan bisa menerbitkan paket soal untuk gugus tertentu atau semua gugus lewat **Tentang › Fitur › Publikasikan Bank Soal Gugus**. Bank soal lokal tidak berubah, dan judul yang dilihat sekolah bisa dibedakan dari nama jenis ujian lokal.
- Hanya pemegang token GitHub dengan izin tulis ke repositori bank soal yang bisa menerbitkan. Token disimpan di penyimpanan kunci sistem operasi, tidak di database.
- Paket yang sudah terbit bisa dihapus dari daftar **Sudah terbit** setelah konfirmasi "Tidak / Ya, hapus". Soal, gambar, dan entri katalognya terhapus dalam satu commit, jadi daftar di sekolah langsung bersih.
- Gugus yang masih punya paket terbit tidak bisa dihapus atau diganti namanya, supaya tidak ada soal yang tertinggal tanpa gugus.
- **Tarik Soal Online** kini memakai pilihan gugus: sekolah memilih gugusnya sekali (tersimpan, bisa diganti), lalu kelas, mata pelajaran, dan jenis ujian. Soal bisa disimpan ke mata pelajaran dan nama jenis ujian pilihan sekolah.
- Teks di Tarik Soal Online tidak lagi bertumpuk.

### Kelas dan rombel siswa

- Data siswa kini menyimpan **kelas** (tingkat, misalnya 4) dan **rombel** (misalnya IVA) secara terpisah. Bank soal dan ujian tetap per kelas, jadi satu STS Kelas 4 berlaku untuk semua rombel kelas 4.
- Impor Excel/CSV dan Tarik Data Siswa membaca tulisan seperti IVA, IV B, 4A, atau Kelas 4-A sebagai Kelas 4 dengan rombelnya. Kelas yang tidak dikenali ditandai di pratinjau dan tidak ikut tersimpan.
- Siswa lama yang tersimpan dengan kelas seperti IVA dibetulkan otomatis saat aplikasi dibuka, setelah database dicadangkan. Sebelumnya siswa ini tidak tampil di menu Siswa dan ditolak saat masuk ujian.
- Menu Siswa menampilkan kartu **Kelas tidak terdaftar** bila ada siswa yang kelasnya tidak cocok dengan Data Kelas, lengkap dengan tombol **Cocokkan kelas otomatis**. Halaman kelas bisa disaring per rombel, dan form siswa punya isian rombel.
- Kartu peserta menampilkan rombel di samping kelas.
- Judul kolom tabel siswa tetap terlihat saat daftar siswa digulir.

### Kartu peserta tanpa alamat ujian

- QR dan alamat server dihapus dari kartu peserta. Alamat IP laptop pengawas bisa berubah, misalnya setelah router dinyalakan ulang, sehingga kartu yang sudah dicetak bisa menunjuk ke alamat yang salah. Siswa kini memindai **QR Akses Ujian** yang ditampilkan pengawas dari Dashboard.
- Aplikasi NILUJI Siswa mengarahkan siswa memindai QR Akses Ujian di layar pengawas, bukan QR di kartu.
- Kartu dicetak dari lembar khusus berukuran A4: 10 kartu per lembar (2 kolom × 5 baris), dengan nama dan PIN yang lebih besar. Semua kartu berukuran sama (9,7 × 5,6 cm) dan dibatasi garis kotak tipis yang dipakai bersama, jadi satu guntingan memisahkan dua kartu. Sebelumnya yang tercetak adalah seluruh jendela aplikasi.

### Bank Soal lebih cepat terbuka

- Halaman daftar soal tidak lagi tersendat saat pertama kali dibuka. Sebelumnya halaman itu memuat ±2,1 MB kode sekaligus (editor soal, pembaca Excel, Word, dan PDF) walaupun belum dipakai; kini ±0,7 MB, dan sisanya baru dimuat saat modalnya dibuka.
- Pembaca Excel dan pembuat ZIP di halaman Hasil Ujian juga baru dimuat saat guru mengekspor.

### Perbaikan

- Import soal dari PDF tidak lagi ditolak dengan pesan "Ekstensi file '.pdf' tidak diizinkan".
- Tombol **Acak Ulang PIN** di jendela Kartu Peserta kembali berfungsi. Sebelumnya jendela konfirmasinya muncul di belakang jendela Kartu Peserta sehingga tidak bisa diklik. Kini muncul peringatan "Tidak / Ya, acak ulang" berisi jumlah siswa yang terdampak.

## v1.4.0 (2026-11-26)

Rilis ini menyederhanakan cara siswa masuk ujian dan membuat import naskah soal jauh lebih andal, termasuk import langsung dari PDF.

### Yang perlu dilakukan setelah memperbarui

- **Periksa pengaturan Wajib PIN pada ujian lama.** Ujian yang sudah ada tetap memakai pengaturannya. Bila ingin siswa cukup memakai NISN dan token, matikan **Wajib PIN Kartu** lewat Edit ujian.
- **Nyalakan Wajib PIN untuk ujian penting** seperti UTS atau UAS. Tanpa PIN, siswa yang tahu NISN temannya dan token ujian bisa masuk atas nama teman itu.

### Login siswa

- Siswa cukup mengetik **NISN**, lalu **Token Ujian**. Nama tidak perlu diketik lagi.
- Setelah NISN diisi, nama siswa ditampilkan untuk dipastikan. Tombol **Bukan saya** mengembalikan siswa ke isian NISN bila salah ketik.
- PIN Kartu Peserta kini opsional per ujian. Kolom PIN hanya muncul bila ujiannya diatur **Wajib PIN Kartu**, dan ujian baru tidak mewajibkan PIN secara bawaan.
- Halaman ujian yang meminta PIN tidak dihitung sebagai percobaan gagal. PIN yang salah tetap dibatasi seperti sebelumnya.

### Import naskah soal dari PDF

- Menu **Import Soal > Dari PDF Soal (.pdf)** membaca PDF berisi teks, misalnya hasil Save as PDF dari Word, tanpa internet.
- Nomor soal, opsi a-e (satu per baris, berjajar, atau 2×2), bagian PG/uraian, bacaan bersama, tata letak dua kolom, kepala dan nomor halaman, serta gambar soal dikenali otomatis.
- PDF hasil scan atau foto ditolak dengan pesan yang jelas, karena tidak berisi teks.

### Import naskah soal dari Word

- Import Word memakai pembaca naskah yang sama dengan PDF. Penomoran otomatis Word, opsi di dalam tabel, judul bagian berbahasa Inggris, dan bacaan bersama kini terbaca.
- File kunci jawaban tidak wajib lagi, dan jumlah soal PG/esai tidak perlu diisi manual.
- Salah ketik yang umum di naskah dibetulkan lalu dilaporkan, misalnya nomor soal yang tertulis ulang dari 1 atau label opsi a, a, b, c. Label opsi yang tidak bisa dibaca dengan yakin ditandai Cek manual beserta alasannya.
- Bila file kunci menyebut jumlah soal, NILUJI memberi peringatan kalau jumlah yang terbaca berbeda.
- Tautan **Contoh Naskah Soal.docx** dan **Contoh Kunci Jawaban.docx** di jendela Import Word kembali berfungsi. Kedua file ini sebelumnya tidak pernah masuk ke repositori.

### Kunci jawaban di tabel pratinjau

- Tabel pratinjau import Word dan PDF punya kolom **Kunci** yang bisa dipilih langsung, jadi naskah tanpa kunci tidak perlu dibuka satu per satu lewat Edit.
- Kunci bisa berasal dari file kunci terpisah, bagian kunci di akhir naskah, tanda bintang di naskah (`*c.`), atau baris `Kunci: C` di bawah soal.

### Tarik Data Siswa

- Data dari Google Sheets kini ditampilkan sebagai pratinjau dulu dan tidak langsung disimpan.
- Setiap siswa diberi status Baru, Berubah, Sama, atau Tidak valid. Untuk siswa yang berubah, data lamanya ikut ditampilkan.
- Guru memilih siswa yang disimpan. Baris tidak valid (NISN atau nama kosong, NISN dobel) tidak bisa disimpan.
- Backup database dibuat otomatis sebelum menyimpan.

### Aplikasi Android untuk siswa

- Aplikasi baru **NILUJI Siswa** di folder `apk-siswa/`: masuk ujian dengan memindai QR kartu peserta, hanya membuka server ujian yang dipilih, dan memakai mode ujian Android (blokir tangkapan layar, layar tetap menyala, penyematan aplikasi, konfirmasi tombol kembali).

### Pengembangan

- Test server tidak lagi sesekali gagal karena dua test berbagi folder database yang sama.

## v1.3.0 (2026-11-19)

Perubahan ini berfokus pada keamanan ujian, ketepatan nilai, dan keselamatan data. Nomor v1.1.0 dan v1.2.0 dilewati karena tag tersebut sudah ada di repositori tanpa rilis yang terbit.

### Yang perlu dilakukan setelah memperbarui

- **Cetak ulang kartu bila diminta.** Buka **Siswa > Kartu Peserta**. Bila muncul peringatan PIN versi lama, klik **Acak Ulang PIN** lalu cetak ulang kartunya. PIN lama tidak diganti otomatis supaya kartu yang sudah dibagikan tidak mendadak gagal.
- **Periksa data kelas siswa.** Siswa kini hanya bisa masuk ke ujian kelasnya. Form ujian memberi peringatan bila kelas yang dipilih belum punya siswa.
- **Periksa ujian lama yang berbobot PG 100% dan punya esai.** Dulu ujian seperti ini diam-diam dihitung 70% PG dan 30% esai. Sekarang 100% berarti nilai akhir hanya dari PG.
- **Atur PIN Export** di **Pengaturan > Data Sekolah** sebelum memakai fitur ekspor. PIN `1234` lama tidak berlaku lagi.
- **Muat ulang halaman ujian siswa** bila aplikasi diperbarui saat ada sesi berjalan, karena sesi lama harus masuk ulang untuk mendapat token baru.

### Keamanan ujian

- Server memberi token rahasia per sesi saat siswa masuk. Jawaban, kumpul PG, dan kumpul akhir ditolak tanpa token itu, jadi siswa tidak bisa lagi mengubah atau mengumpulkan ujian siswa lain.
- Token sesi diganti saat sesi pindah perangkat, dan perangkat lama langsung kehilangan akses setelah pengawas membuka kunci.
- Jawaban hanya diterima untuk soal milik sesi itu dan pilihan yang benar-benar ada.
- Siswa tidak bisa masuk ke ujian kelas lain. Siswa tanpa data kelas tetap diizinkan.
- Ujian baru mewajibkan PIN secara bawaan, dan siswa tanpa PIN tidak lolos pada ujian yang mewajibkannya.
- Percobaan login dan PIN yang gagal dibatasi: 8 kali per siswa dari satu perangkat dalam 5 menit, dan 30 kali per perangkat dalam 1 menit.
- PIN, token sesi, dan token ujian otomatis memakai generator acak yang aman. Token otomatis kini 6 huruf, token manual minimal 4 karakter dan disimpan dalam huruf besar.
- Sesi yang sudah selesai tidak lagi mengirim soal, jawaban, nilai, atau token perangkat.
- Status online siswa hanya bisa dihapus oleh perangkat yang login.
- Sesi yang ditinggalkan siswa dikumpulkan otomatis 3 menit setelah waktunya habis, dan pengawas bisa membukanya lagi dengan tambahan 10 menit.

### Ketepatan nilai

- Bobot PG dipakai persis seperti yang diisi guru.
- Nilai akhir tetap kosong dengan status **Menunggu nilai esai** sampai semua jawaban esai dinilai. Esai yang tidak dijawab otomatis bernilai 0.
- Mengumpulkan ulang tidak lagi mengubah waktu atau nilai yang sudah tersimpan.

### Jawaban siswa

- Tiap soal hanya punya satu pengiriman yang berjalan, sehingga teks esai lama tidak bisa menimpa teks baru. Ketikan esai dikirim setelah jeda singkat.
- Saat waktu habis, jawaban yang tertunda dikirim dulu sebelum ujian dikumpulkan.
- Pengumpulan dicoba ulang otomatis saat koneksi terganggu, dan layar siswa menampilkan statusnya.
- Jawaban yang ditolak server ditampilkan dan tidak diulang terus-menerus.
- Pintasan keyboard tidak lagi aktif bersama Ctrl, Alt, atau Command.

### Hasil ujian

- Setiap sesi menyimpan salinan soal, kunci, dan skornya. Mengubah Bank Soal tidak lagi mengubah ujian yang sudah dimulai atau hasilnya.
- Tombol **Nilai Ulang** di halaman hasil menerapkan kunci dan skor terbaru bila guru membetulkan kunci yang salah.
- Soal, ujian, dan mata pelajaran yang sudah punya hasil tidak bisa dihapus.
- Database otomatis dicadangkan sebelum reset sesi, nilai ulang, hapus ujian, hapus mata pelajaran, dan pemulihan.
- Daftar hasil kini dihitung dengan satu query, sehingga lebih ringan saat dipantau selama ujian.

### Backup

- Backup harian dibuat saat aplikasi dibuka, diperbarui tiap jam, dan disimpan untuk 14 hari pemakaian.
- Backup manual dan cadangan sebelum perubahan punya batas sendiri, dan gambar soal ikut dicadangkan.
- Menu **Tentang > Fitur** kini bisa memulihkan backup. Pemulihan ditolak selama masih ada siswa yang sedang ujian.
- Backup tidak lagi menahan database lebih lama dari yang diperlukan.

### Impor dan ekspor

- Impor Markdown dan Tarik Soal Online kini mempertahankan opsi E beserta gambarnya.
- Soal Markdown dengan kunci yang tidak cocok dengan pilihannya ditandai untuk dicek manual.
- Halaman ekspor mengingatkan bahwa file memuat kunci jawaban.
- PIN Export bawaan `1234` dihapus. Sekolah harus menentukan PIN sendiri di **Pengaturan > Data Sekolah** sebelum bisa mengekspor.
- Impor Word kini membaca opsi E dan kunci jawaban E.

### Aplikasi desktop

- Izin menjalankan perintah `sh`, plugin yang tidak dipakai (fs, os, store, notification), dan modul auto-import Tauri dihapus.
- Pemuat gambar tidak bisa lagi membaca file di luar folder `uploads`.
- CSP aplikasi desktop tidak lagi mengizinkan skrip inline sembarangan.
- Tarik Data Siswa hanya menerima tautan Google Sheets lewat HTTPS.
- Query server berjalan di luar thread async, dan SQLite memakai `busy_timeout` 5 detik.

### Pengembangan dan rilis

- Workflow **CI** baru menjalankan lint, typecheck, test frontend, build, clippy, dan test Rust. Workflow rilis memakainya sebelum publish.
- Script baru: `lint:fix`, `typecheck`, `test`, `test:rust`, dan `clippy`. Script `lint` tidak lagi mengubah file.
- Versi dependensi frontend dikunci. TypeScript resmi 5.9.3 dan `vue-tsc` menggantikan `tslite`, dan 12 kesalahan tipe lama diperbaiki.
- Versi paket Tauri JavaScript disejajarkan dengan crate Rust, karena perbedaan versinya menggagalkan `tauri build`.
- Test baru mencakup akses HTTP antarsiswa, pembatas percobaan, backup dan pemulihan, penilaian, antrean jawaban, serta parser Markdown.

### Perbaikan tampilan

- Langkah **Isi Identitas Sekolah** di dashboard kini membuka halaman Data Sekolah, bukan halaman 404, dan baru dianggap selesai setelah nama sekolah diganti.

### Dokumentasi

- README dan situs dokumentasi disesuaikan dengan perilaku sebenarnya, termasuk format ekspor, backup, pemulihan, bobot nilai, dan cara rilis.
- Situs dokumentasi tidak lagi melebar di HP. Tautan header pindah ke menu, dan tautan footer serta path panjang kini turun ke baris berikutnya.
- Template soal Markdown di halaman Rilis kini memakai format yang dibaca aplikasi (sebelumnya 0 soal terbaca) dan tidak lagi memuat PIN `1234`.
- Panduan impor CSV/Excel kini memakai kolom yang benar-benar dibaca aplikasi, dengan peringatan agar tidak memakai kolom `tipe` atau `jenis`.
- Rumus yang tampil sebagai kode mentah diganti teks biasa.
- Halaman Rilis tidak lagi mencantumkan v1.1.0 yang tidak ada, hanya menawarkan sistem operasi yang installernya tersedia, dan tombol unduhnya langsung mengarah ke installer.

### Belum diubah

- Halaman siswa tetap memakai HTTP di jaringan lokal, karena HTTPS tanpa domain akan memunculkan peringatan sertifikat di setiap HP siswa. Gunakan WiFi ujian yang tertutup dan berpassword.
- Folder `db-soal/` tidak diubah karena soalnya tidak dipakai untuk ujian.

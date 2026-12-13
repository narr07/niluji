# Unggah NILUJI Siswa ke Google Play

Bahan dan jawaban formulir Play Console untuk aplikasi `com.narr07.niluji.siswa`. Gambar ada di folder [play-store/](play-store/).

## 1. Sebelum mulai

- **Akun Play Console** (biaya sekali USD 25) dengan identitas yang sudah diverifikasi.
- **Akun pribadi baru wajib uji tertutup dulu**: minimal **12 penguji** ikut uji tertutup selama **14 hari berturut-turut** sebelum Play mengizinkan rilis produksi. Guru-guru di gugus bisa jadi penguji (cukup akun Google dan HP Android).
- **Berkas unggahan**: `src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab`. Play hanya menerima AAB, bukan APK.
- **Target API**: 37 (memenuhi syarat Play).

### Kunci penandatanganan (penting)

APK yang sudah dibagikan lewat GitHub ditandatangani dengan keystore NILUJI Siswa yang ada. Saat Play App Signing diminta:

- **Disarankan**: pilih *Use a different app signing key* lalu unggah keystore yang sama (Play Console memberi alat `pepk` untuk mengekspornya). Dengan begitu versi Play dan APK GitHub punya tanda tangan yang sama, jadi siswa bisa memperbarui dari Play tanpa menghapus aplikasi lama.
- Bila memilih kunci buatan Google, versi Play dan APK GitHub tidak bisa saling memperbarui. Siswa yang memasang dari GitHub harus menghapus aplikasinya dulu sebelum memasang dari Play.

Jangan membuat keystore baru.

## 2. Listing toko

| Kolom | Isi |
| :--- | :--- |
| Nama aplikasi (maks. 30) | `NILUJI Siswa` |
| Deskripsi singkat (maks. 80) | `Ikut ujian CBT sekolah dari HP: pindai QR pengawas, jawab, selesai.` |
| Kategori | Pendidikan |
| Email kontak | (isi email kontak Anda) |
| Situs | `https://niluji.permadi.dev` |
| Kebijakan privasi | `https://niluji.permadi.dev/referensi/kebijakan-privasi` |

### Deskripsi lengkap

```text
NILUJI Siswa adalah aplikasi untuk mengikuti ujian berbasis komputer (CBT) sekolah dari HP Android. Aplikasi ini menyambung ke server ujian NILUJI yang dijalankan guru atau pengawas di jaringan WiFi sekolah.

Cara pakai
1. Sambungkan HP ke WiFi ruang ujian.
2. Pindai QR Akses Ujian di layar pengawas, atau ketik alamat server.
3. Isi NISN dan token ujian, lalu kerjakan soal.

Mode ujian yang lebih tertib
- Tangkapan layar dan rekam layar diblokir.
- Aplikasi meminta disematkan supaya siswa tidak berpindah ke aplikasi lain.
- Layar terbagi diblokir dan jendela mengambang aplikasi lain disembunyikan.
- Ujian tidak bisa dikerjakan selama Opsi pengembang atau USB debugging menyala.
- Selama ujian hanya halaman dari server sekolah yang bisa dibuka.
- Layar tetap menyala dan tombol kembali meminta konfirmasi.

Aman dan ringan
- Tanpa iklan, tanpa analitik, tanpa pelacakan.
- Tidak mengirim data ke pengembang. Jawaban hanya dikirim ke server ujian sekolah di jaringan lokal.
- Ukuran unduhan kecil dan berjalan di Android 7.0 ke atas.

Ingin mencoba dulu? Ketuk "Coba Ujian Contoh" di layar awal untuk latihan 5 soal tanpa server.

Catatan: ujian sungguhan membutuhkan server NILUJI yang berjalan di sekolah.
```

### Grafik

| Aset | Berkas | Status |
| :--- | :--- | :--- |
| Ikon 512 × 512 | `play-store/ikon-512.png` | Siap |
| Feature graphic 1024 × 500 | `play-store/feature-graphic-1024x500.png` | Siap |
| Screenshot ponsel (min. 2, rasio 9:16) | `play-store/screenshot-*.png` | Lihat folder |

Aplikasi memblokir tangkapan layar, jadi screenshot tidak bisa diambil langsung dari HP. Screenshot di folder diambil dari tampilan yang sama di browser dengan ukuran layar ponsel.

## 3. Konten aplikasi (App content)

### Akses aplikasi

Aplikasi tidak memakai akun, email, atau sandi. Peninjau Google cukup diberi petunjuk memakai **Ujian Contoh** (ada sejak v1.13.0).

Di Play Console: **Konten aplikasi > Akses aplikasi > Kelola**, pilih **All or some functionality is restricted**, lalu **Tambahkan petunjuk**:

| Kolom | Isi |
| :--- | :--- |
| Nama petunjuk | `Sample exam (no login)` |
| Nama pengguna / Sandi | Kosongkan. Bila ada pilihan "Tidak perlu nama pengguna atau sandi", centang. |
| Informasi lain | Teks di bawah |

```text
No account, username or password is needed. The app has no login.

To review the app without a school server:
1. Open NILUJI Siswa.
2. On the start screen, tap "Coba Ujian Contoh" (Try sample exam).
3. The sample exam has 5 questions and runs fully on the device. Pick answers, use "Berikutnya" (Next), then tap "Selesai" (Finish) and "Ya, selesai" to see the score.
4. Android may ask to pin the app ("Pin app?"); this is the exam lock feature. Either choice works. Press Back and tap "Keluar" (Exit) to leave the exam.

Real school exams need a NILUJI exam server on the school's local Wi-Fi (an address like 192.168.1.10, or the QR code shown by the exam supervisor). Without that server, entering an address shows "Server tidak bisa dihubungi" (server cannot be reached); this is expected and not an error.
Note: during real server exams the app is blocked while Developer options or USB debugging is on. The start screen and the sample exam are not blocked.
```

### Iklan

Tidak, aplikasi tidak berisi iklan.

### Rating konten (kuesioner IARC)

- Kategori: **Referensi, Berita, atau Pendidikan**.
- Jawab **Tidak** untuk semua pertanyaan kekerasan, seksual, bahasa kasar, zat terlarang, perjudian.
- Interaksi pengguna, berbagi lokasi, pembelian digital: **Tidak**.
- Hasil yang diharapkan: semua umur (3+ / Semua Umur).

### Target audiens

Pengguna utamanya siswa SD, jadi pilih kelompok umur **6–8, 9–12, dan 13–15** (sesuaikan dengan jenjang yang memakai). Karena ada kelompok di bawah 13 tahun, aplikasi mengikuti **Kebijakan Keluarga** Google Play. Aplikasi sudah memenuhinya: tanpa iklan, tanpa SDK analitik atau pelacakan, tanpa ID iklan, dan punya kebijakan privasi.

### Keamanan data (Data safety)

Play menganggap data "dikumpulkan" bila dikirim keluar dari HP, termasuk ke server sekolah. Jawaban yang jujur:

| Pertanyaan | Jawaban |
| :--- | :--- |
| Apakah aplikasi mengumpulkan atau membagikan data pengguna? | **Ya** |
| Apakah semua data dienkripsi saat transit? | **Tidak** (portal ujian memakai HTTP di jaringan lokal) |
| Bisakah pengguna meminta penghapusan data? | Pilih cara yang tersedia: penghapusan dilakukan oleh sekolah pengelola server (jelaskan di kebijakan privasi) |

Jenis data yang dikumpulkan:

| Jenis data | Dikumpulkan | Dibagikan | Wajib? | Tujuan |
| :--- | :--- | :--- | :--- | :--- |
| Info pribadi > Nama | Ya | Tidak | Wajib | Fungsi aplikasi |
| Info pribadi > ID pengguna (NISN) | Ya | Tidak | Wajib | Fungsi aplikasi |
| Aktivitas aplikasi > Konten buatan pengguna lainnya (jawaban ujian) | Ya | Tidak | Wajib | Fungsi aplikasi |

Yang **tidak** dikumpulkan: lokasi, kontak, foto/video (kamera hanya memindai QR dan gambarnya tidak disimpan atau dikirim), ID perangkat, ID iklan, data diagnostik.

### Izin

| Izin | Alasan |
| :--- | :--- |
| `CAMERA` | Memindai QR Akses Ujian. |
| `INTERNET` | Menyambung ke server ujian sekolah di jaringan lokal. |
| `HIDE_OVERLAY_WINDOWS` | Menyembunyikan jendela mengambang aplikasi lain di atas layar ujian. |
| `ACCESS_NETWORK_STATE` | Bawaan pustaka pemindai QR. Aplikasi tidak memakainya secara langsung. |
| `VIBRATE` | Bawaan plugin pemindai QR. Aplikasi tidak memakai getar. |

Tidak ada izin sensitif yang membutuhkan formulir deklarasi khusus.

## 4. Catatan rilis v1.13.0

```text
- Baru: Coba Ujian Contoh, latihan 5 soal tanpa server sekolah.
- Perbaikan: aplikasi tidak lagi berhenti saat ukuran tampilan atau ukuran huruf diubah.
- Pindai QR punya tombol Batal.
```

## 5. Urutan rilis

1. Buat aplikasi baru di Play Console (nama `NILUJI Siswa`, bahasa default Indonesia, jenis Aplikasi, Gratis).
2. Lengkapi semua formulir di bagian **Konten aplikasi** dan **Listing toko utama**.
3. **Pengujian > Pengujian tertutup**: buat jalur, unggah AAB, masukkan daftar email penguji (min. 12), kirim untuk ditinjau.
4. Bagikan tautan ikut-uji ke penguji. Mereka harus tetap ikut selama 14 hari.
5. Setelah 14 hari, ajukan akses produksi dari Dasbor, lalu rilis ke produksi.

Untuk setiap versi berikutnya: naikkan `version` di `package.json`, `src-tauri/tauri.conf.json`, dan `src-tauri/Cargo.toml`, build AAB, lalu unggah ke jalur yang sama. Kode versi dihitung otomatis dari nomor versi.

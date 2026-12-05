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
- Aplikasi tidak bisa dipakai selama Opsi pengembang atau USB debugging menyala.
- Selama ujian hanya halaman dari server sekolah yang bisa dibuka.
- Layar tetap menyala dan tombol kembali meminta konfirmasi.

Aman dan ringan
- Tanpa iklan, tanpa analitik, tanpa pelacakan.
- Tidak mengirim data ke pengembang. Jawaban hanya dikirim ke server ujian sekolah di jaringan lokal.
- Ukuran unduhan kecil dan berjalan di Android 7.0 ke atas.

Catatan: aplikasi ini membutuhkan server NILUJI Desktop yang berjalan di sekolah. Tanpa server itu aplikasi hanya menampilkan layar awal.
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

Pilih **All or some functionality is restricted** lalu tulis:

```text
NILUJI Siswa is a client for school exams. It connects only to a NILUJI Desktop exam server running on the school's local Wi-Fi network (for example http://192.168.1.10). There is no public server and no account login.

Without a server on the same network the app shows its start screen: the QR scan button (camera permission prompt) and the server address field. Entering any address that is not a local network address shows the message "Bukan alamat jaringan lokal". Entering a local address with no server shows "Server tidak bisa dihubungi".

To test the full flow, run NILUJI Desktop (free, https://niluji.permadi.dev) on a Windows PC on the same Wi-Fi, create an exam, then scan the "QR Akses Ujian" shown on its dashboard.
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

## 4. Catatan rilis v1.11.1

```text
- Aplikasi diblokir selama Opsi pengembang atau USB debugging menyala.
- Layar terbagi diblokir saat ujian, dan jendela mengambang aplikasi lain disembunyikan.
- Tangkapan layar dan rekam layar diblokir sejak aplikasi dibuka.
- Ukuran unduhan lebih kecil.
```

## 5. Urutan rilis

1. Buat aplikasi baru di Play Console (nama `NILUJI Siswa`, bahasa default Indonesia, jenis Aplikasi, Gratis).
2. Lengkapi semua formulir di bagian **Konten aplikasi** dan **Listing toko utama**.
3. **Pengujian > Pengujian tertutup**: buat jalur, unggah AAB, masukkan daftar email penguji (min. 12), kirim untuk ditinjau.
4. Bagikan tautan ikut-uji ke penguji. Mereka harus tetap ikut selama 14 hari.
5. Setelah 14 hari, ajukan akses produksi dari Dasbor, lalu rilis ke produksi.

Untuk setiap versi berikutnya: naikkan `version` di `package.json`, `src-tauri/tauri.conf.json`, dan `src-tauri/Cargo.toml`, build AAB, lalu unggah ke jalur yang sama. Kode versi dihitung otomatis dari nomor versi.

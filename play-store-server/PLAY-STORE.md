# Unggah NILUJI Server ke Google Play

Bahan dan jawaban formulir Play Console untuk aplikasi `com.narr07.niluji.server` (server ujian NILUJI di HP atau IFP Android). Gambar ada di folder ini.

## 1. Sebelum mulai

- **Akun Play Console**: akun yang sama dengan NILUJI Siswa.
- **Uji tertutup tidak wajib**: syarat 12 penguji selama 14 hari hanya untuk akun pribadi yang dibuat setelah November 2023. Akun ini sudah lama, dan NILUJI Siswa juga langsung masuk Produksi. Kalau Play Console tetap memintanya, baru jalankan uji tertutup.
- **Target API**: 37, minimal Android 10 (API 29). Sudah memenuhi syarat Play.
- **Kebijakan privasi**: `https://niluji.permadi.dev/referensi/kebijakan-privasi-server`. Halaman ini baru tayang setelah perubahan di folder `docs/` masuk ke `main` dan situs dokumentasi diterbitkan ulang. Pastikan tautannya sudah bisa dibuka sebelum mengisi formulir.

### Kunci penandatanganan

NILUJI Server punya kunci unggah sendiri, terpisah dari NILUJI Siswa:

- `niluji-server.jks` beserta file `.properties`-nya ada di `E:\website\android\keystores\`, dengan salinan di `Documents\NILUJI-kunci-APK\`. Simpan juga satu salinan di flashdisk.
- Saat Play App Signing diminta, pilih **kunci buatan Google** (bawaan). File `niluji-server.jks` menjadi **kunci unggah**. Bila kunci unggah hilang, kunci itu bisa direset lewat dukungan Play tanpa kehilangan aplikasi.
- Jangan membuat keystore baru, jangan meng-commit kunci, dan jangan mengirim file `.properties` ke siapa pun.

### Build AAB rilis

Di Git Bash, dari folder proyek:

```bash
export NILUJI_SERVER_KEYSTORE_PROPERTIES="E:/website/android/keystores/niluji-server.properties"
export NDK_HOME="E:/website/android/sdk/ndk/28.2.13676358"
bun run tauri android build --aab --target aarch64 --target armv7 --target x86_64
```

Hasilnya: `src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab`. Play hanya menerima AAB, bukan APK. Build tiga target membutuhkan beberapa GB ruang kosong di drive E:.

## 2. Listing toko

| Kolom | Isi |
| :--- | :--- |
| Nama aplikasi (maks. 30) | `NILUJI Server` |
| Deskripsi singkat (maks. 80) | `Jalankan ujian CBT sekolah dari HP atau IFP, tanpa laptop dan tanpa internet.` |
| Kategori | Pendidikan |
| Email kontak | (isi email kontak Anda) |
| Situs | `https://niluji.permadi.dev` |
| Kebijakan privasi | `https://niluji.permadi.dev/referensi/kebijakan-privasi-server` |

### Deskripsi lengkap

```text
NILUJI Server menjadikan HP atau IFP (papan interaktif) Android sebagai server ujian berbasis komputer (CBT) untuk sekolah. Siswa mengerjakan ujian dari HP atau laptop masing-masing lewat WiFi atau hotspot yang sama. Tidak perlu laptop, tidak perlu internet saat ujian.

Untuk guru dan pengawas
- Kelola siswa, bank soal (pilihan ganda dan esai, bisa dengan gambar), dan jadwal ujian.
- Tampilkan QR Akses Ujian: siswa cukup memindai QR lalu masuk dengan NISN dan token.
- Pantau siswa yang sedang mengerjakan, buka kunci perangkat bila siswa pindah HP, atau paksa selesai.
- Mode Tayang untuk IFP: QR, alamat, token, dan jumlah siswa tampil besar di depan kelas.
- Nilai otomatis untuk soal pilihan ganda, penilaian esai oleh guru, dan rekap Excel.

Tetap berjalan selama ujian
- Server tetap melayani siswa walau layar HP mati. Notifikasi "Server ujian NILUJI aktif" selalu tampil selama server menyala.
- Semua data tersimpan di perangkat guru sendiri.

Pindah perangkat dengan mudah
- Satu file pindahan .niluji membawa seluruh data dan hasil ujian. Caranya sama dengan NILUJI di laptop, jadi ujian bisa pindah dari laptop ke HP atau sebaliknya.
- Cadangan otomatis dan pemulihan dari menu Backup & Reset.

Aman dan ringan
- Tanpa iklan, tanpa analitik, tanpa pelacakan.
- Data siswa, jawaban, dan nilai tidak dikirim ke pengembang.

Siswa dapat memakai browser biasa, atau aplikasi NILUJI Siswa yang memblokir tangkapan layar dan aplikasi lain selama ujian.
```

### Grafik

| Aset | Berkas | Status |
| :--- | :--- | :--- |
| Ikon 512 × 512 | `ikon-512.png` | Siap |
| Feature graphic 1024 × 500 | `feature-graphic-1024x500.png` | Siap |
| Screenshot ponsel (min. 2, maks. 8) | `screenshot-ponsel-*.png` | Belum. Ambil dari HP berisi data contoh, bukan data siswa asli |
| Screenshot tablet 7" dan 10" (disarankan, untuk IFP dan tablet) | `screenshot-tablet-*.png` | Belum |

Saran isi screenshot: Beranda dengan QR Akses Ujian, daftar Siswa, Bank Soal, Pantau Ujian, Mode Tayang (tablet), dan Hasil.

## 3. Konten aplikasi (App content)

### Akses aplikasi

Pilih **All functionality is available without any special access**. Aplikasi tidak punya login. Bila ingin memberi catatan untuk peninjau, pakai teks ini:

```text
NILUJI Server runs a local exam server on the device. Open the app: the dashboard shows the server address (for example http://192.168.1.9) and an exam access QR code. Any phone or laptop on the same Wi-Fi can open that address in a browser to reach the student exam portal. Students, questions and exam schedules can be added from the Siswa, Bank Soal and Ujian menus. No account or internet connection is required.

To try it quickly: on the dashboard tap "Isi data contoh". This adds 3 sample students, 5 questions and one active exam. Then, on the same device, open Chrome and go to http://127.0.0.1/cbt (the dashboard card shows the exact address; if port 80 is unavailable it is http://127.0.0.1:8080/cbt). Enter NISN 0000000001, then token CONTOH, to take the sample exam. The result appears in the Hasil Ujian menu. "Hapus data contoh" removes the sample data again.
```

### Iklan

Tidak, aplikasi tidak berisi iklan.

### Izin layanan latar depan (Foreground service)

Play meminta deklarasi untuk `FOREGROUND_SERVICE_SPECIAL_USE`. Pilih **Special use** dan isi:

```text
NILUJI Server is a local exam server. Student devices on the same Wi-Fi network take a school exam through an HTTP server running inside this app. The exam lasts 60 to 120 minutes and the teacher's phone screen is usually turned off or locked during that time. A foreground service keeps the server reachable so students do not lose their connection or answers. The service starts only when the teacher opens the app, always shows the ongoing notification "Server ujian NILUJI aktif", and stops when the teacher closes the server.
```

Play juga meminta **tautan video** (YouTube tidak publik atau Google Drive) yang memperlihatkan fitur ini. Isi video, kira-kira 1 menit:

1. Buka NILUJI Server, tunjukkan alamat server dan notifikasi "Server ujian NILUJI aktif".
2. Di HP lain atau laptop, buka alamat itu dan masuk ujian sebagai siswa contoh.
3. Matikan layar HP server.
4. Siswa tetap bisa menjawab dan berpindah soal; jawabannya tersimpan.
5. Nyalakan layar, buka Pantau Ujian, tunjukkan siswa itu tercatat.

### Rating konten (kuesioner IARC)

- Kategori: **Referensi, Berita, atau Pendidikan**.
- Jawab **Tidak** untuk semua pertanyaan kekerasan, seksual, bahasa kasar, zat terlarang, dan perjudian.
- Interaksi pengguna dan berbagi konten: **Tidak** (siswa tidak bisa saling berkirim pesan; hanya menjawab soal ke server guru).
- Berbagi lokasi, pembelian digital: **Tidak**.

### Target audiens

Pengguna aplikasi ini adalah guru dan pengawas, bukan siswa. Pilih kelompok umur **18 ke atas** saja. Dengan begitu NILUJI Server tidak masuk program Keluarga. Siswa tidak memasang aplikasi ini; mereka memakai browser atau NILUJI Siswa.

### Keamanan data (Data safety)

Play menganggap data "dikumpulkan" bila dikirim keluar dari perangkat. NILUJI Server menerima jawaban dari perangkat siswa dan mengirim soal serta nama siswa ke perangkat siswa lewat jaringan lokal. Jawaban yang paling aman dan jujur:

| Pertanyaan | Jawaban |
| :--- | :--- |
| Apakah aplikasi mengumpulkan atau membagikan data pengguna? | **Ya** |
| Apakah semua data dienkripsi saat transit? | **Tidak** (portal ujian memakai HTTP di jaringan lokal) |
| Bisakah pengguna meminta penghapusan data? | **Ya**: guru menghapus data siswa dan hasil dari aplikasi, atau lewat Backup & Reset |

Jenis data yang dikumpulkan:

| Jenis data | Dikumpulkan | Dibagikan | Wajib? | Tujuan |
| :--- | :--- | :--- | :--- | :--- |
| Info pribadi > Nama | Ya | Tidak | Wajib | Fungsi aplikasi |
| Info pribadi > ID pengguna (NISN) | Ya | Tidak | Wajib | Fungsi aplikasi |
| Aktivitas aplikasi > Konten buatan pengguna lainnya (jawaban ujian) | Ya | Tidak | Wajib | Fungsi aplikasi |

Yang **tidak** dikumpulkan: lokasi, kontak, foto/video, ID perangkat, ID iklan, data diagnostik.

### Izin

| Izin | Alasan |
| :--- | :--- |
| `INTERNET` | Menjalankan server ujian di jaringan lokal; mengunduh daftar siswa dan paket soal bila guru memintanya. |
| `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_SPECIAL_USE` | Server tetap berjalan selama ujian walau layar mati (lihat deklarasi di atas). |
| `POST_NOTIFICATIONS` | Notifikasi "Server ujian NILUJI aktif". |
| `WAKE_LOCK` | Menjaga prosesor dan WiFi aktif selama server melayani siswa. |
| `ACCESS_WIFI_STATE`, `ACCESS_NETWORK_STATE` | Membaca alamat jaringan lokal untuk QR Akses Ujian. |

## 4. Catatan rilis v1.13.0

```text
Rilis pertama NILUJI Server untuk Android:
- Server ujian CBT di HP atau IFP, tetap berjalan saat layar mati.
- QR Akses Ujian, Pantau Ujian, dan Mode Tayang untuk layar besar.
- Pindah data dari laptop ke HP atau sebaliknya dengan file .niluji.
```

## 5. Urutan rilis

1. Buat aplikasi baru di Play Console (nama `NILUJI Server`, bahasa default Indonesia, jenis Aplikasi, Gratis).
2. Lengkapi semua formulir di **Konten aplikasi** (termasuk deklarasi layanan latar depan dan videonya) dan **Listing toko utama**.
3. **Pengujian > Pengujian tertutup**: buat jalur, unggah AAB, masukkan daftar email penguji (min. 12), kirim untuk ditinjau.
4. Bagikan tautan ikut-uji ke penguji. Mereka harus tetap ikut selama 14 hari.
5. Setelah 14 hari, ajukan akses produksi dari Dasbor, lalu rilis ke produksi.

Untuk setiap versi berikutnya: naikkan `version` di `package.json`, `src-tauri/tauri.conf.json`, dan `src-tauri/Cargo.toml`, build AAB, lalu unggah ke jalur yang sama. Kode versi dihitung otomatis dari nomor versi.

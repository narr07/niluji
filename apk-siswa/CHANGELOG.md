# Catatan Perubahan NILUJI Siswa

## v1.13.0 (2026-12-13)

- Baru: tombol **Coba Ujian Contoh** di layar awal. Ujian contoh berisi 5 soal, berjalan di HP tanpa server sekolah, dan jawabannya tidak dikirim ke mana pun.
- Perbaikan: aplikasi tidak lagi dimulai ulang atau berhenti saat ukuran tampilan, ukuran huruf, atau tebal huruf di HP diubah.
- Pindai QR kini menampilkan bingkai dan tombol **Batal**. Tombol kembali juga membatalkan pemindaian, tidak menutup aplikasi.
- Opsi pengembang dan USB debugging kini hanya memblokir ujian dari server. Layar awal dan ujian contoh tetap bisa dibuka.

## v1.11.1 (2026-12-05)

Versi aplikasi Android kini mengikuti versi NILUJI Desktop.

- Aplikasi diblokir selama Opsi pengembang atau USB debugging menyala, dengan tombol untuk langsung membuka pengaturannya.
- Layar terbagi diblokir selama ujian, dan jendela mengambang aplikasi lain disembunyikan di Android 12 ke atas.
- Tangkapan layar dan rekam layar tetap diblokir sejak aplikasi dibuka; pratinjau di daftar aplikasi terbaru ikut kosong.
- Ukuran lebih kecil: build rilis dioptimalkan, APK dipecah per arsitektur, dan tersedia AAB untuk Google Play.
- Dukungan Android TV dihapus.

## v0.1.0 (2026-11-19)

Rilis pertama aplikasi Android untuk siswa.

- Menyambung ke server NILUJI lewat pindai QR kartu peserta atau alamat yang diketik.
- Memastikan alamat adalah server NILUJI di jaringan lokal sebelum membuka portal ujian.
- Selama ujian hanya halaman dari server yang dipilih yang boleh dibuka.
- Mode ujian Android: blokir tangkapan layar, layar tetap menyala, penyematan aplikasi, dan konfirmasi tombol kembali.

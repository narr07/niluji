---
title: "NILUJI: Aplikasi Ujian CBT Offline Gratis untuk Sekolah"
description: Aplikasi ujian CBT gratis untuk SD, SMP, dan SMA tanpa internet. Siswa ujian lewat WiFi sekolah, soal diimpor dari Word, PDF, atau Excel, dan nilai langsung keluar.
---

::u-page-hero{class="dark:bg-gradient-to-b from-neutral-900 to-neutral-950"}
---
orientation: horizontal
---
#top
:hero-background

#title
Ujian sekolah [tanpa internet]{.text-primary}, cukup satu laptop guru.

#description
**NILUJI** menjadikan laptop guru sebagai pusat ujian. Siswa mengerjakan lewat browser HP atau laptop di WiFi sekolah, dan nilainya langsung keluar.

#links
  :::u-button
  ---
  icon: i-lucide-download
  size: xl
  to: /rilis
  ---
  Unduh gratis
  :::

  :::u-button
  ---
  color: neutral
  variant: outline
  to: /memulai/langkah-awal
  size: xl
  trailing-icon: i-lucide-arrow-right
  ---
  Lihat 7 langkah pertama
  :::

#default
  :adegan-ujian
::

::u-page-section
#default
  :::versi-baru{nama="NILUJI" catatan="/rilis"}
  :::
::

::u-page-section
#title
Dari soal sampai nilai

#description
Empat langkah yang dikerjakan guru setiap kali ujian. Gambar memakai data contoh.

#default
  :::cara-kerja
  ---
  langkah:
    - ikon: i-lucide-file-up
      judul: Masukkan soal
      teks: Impor naskah Word, PDF, atau Excel. Soal, pilihan, kunci, dan gambarnya terbaca sendiri.
      to: /panduan-guru/impor-dan-ekspor-soal
      layar:
        jenis: tabel
        judul: Pratinjau impor soal
        kolom: [No, Soal, Kunci, Status]
        baris:
          - ["1", "Hasil dari 24 × 5 adalah", "C", "ok:Siap"]
          - ["2", "Bangun yang punya 6 sisi", "A", "ok:Siap"]
          - ["3", "Sudut siku-siku besarnya", "-", "tunggu:Cek manual"]
          - ["4", "Bentuk desimal dari 3/4", "B", "ok:Siap"]
        tombol: Impor ke Bank Soal
    - ikon: i-lucide-projector
      judul: Tampilkan token
      teks: Buat jadwal ujian, lalu tampilkan QR dan token di layar kelas.
      to: /panduan-pengawas/jadwal-dan-token
      layar:
        jenis: formulir
        judul: Buat Ujian Baru
        isian:
          - { label: Kelas dan mapel, nilai: "Kelas 5, Matematika" }
          - { label: Durasi, nilai: 60 menit }
          - { label: Bobot, nilai: "PG 70%, esai 30%" }
        tombol: Buat ujian
        hasil: "Token: K7M2QX"
    - ikon: i-lucide-smartphone
      judul: Siswa mengerjakan
      teks: Siswa masuk dengan NISN dan token. Setiap jawaban langsung tersimpan di laptop guru.
      to: /panduan-siswa/portal-cbt
      layar:
        jenis: hp
        judul: Matematika
        hasil: "42:15"
        soal: "4. Bentuk desimal dari 3/4 adalah ..."
        opsi: ["0,25", "0,75", "1,25", "3,4"]
        pilih: 1
        tombol: Berikutnya
    - ikon: i-lucide-chart-column
      judul: Nilai keluar
      teks: Pilihan ganda dinilai otomatis. Guru memberi nilai esai, lalu mengunduh rekapnya.
      to: /panduan-pengawas/penilaian-dan-analisis
      layar:
        jenis: tabel
        judul: Hasil Ujian Kelas 5
        kolom: [Siswa, PG, Esai, Nilai Akhir]
        baris:
          - [Siswa A, "90", "80", "ok:87"]
          - [Siswa B, "85", "75", "ok:82"]
          - [Siswa C, "78", "-", "tunggu:Menunggu esai"]
        tombol: Export Excel
  ---
  :::
::

::u-page-section
#title
Tonton dulu, 2,5 menit

#description
Video bersuara dari menyalakan aplikasi sampai nilai akhir keluar.

#default
<div class="max-w-4xl mx-auto w-full rounded-2xl overflow-hidden border border-default shadow-xl bg-neutral-950">
  <video controls preload="metadata" poster="/images/tutorial-poster.png" class="w-full aspect-video">
    <source src="/video/niluji-tutorial-lengkap.mp4" type="video/mp4">
    Browser Anda tidak mendukung pemutar video HTML5.
  </video>
</div>
::

::u-page-section
#title
Tetap aman saat ada kendala di kelas

#features
  :::u-page-feature
  ---
  icon: i-lucide-wifi-off
  to: /panduan-siswa/portal-cbt
  ---
  #title
  WiFi putus sebentar

  #description
  Jawaban dikirim ulang otomatis, jadi siswa tidak perlu mengulang.
  :::

  :::u-page-feature
  ---
  icon: i-lucide-battery-low
  to: /panduan-pengawas/pantauan-dan-aksi
  ---
  #title
  HP siswa mati

  #description
  Pengawas membuka kunci perangkat, lalu siswa melanjutkan di HP lain dengan jawaban yang sama.
  :::

  :::u-page-feature
  ---
  icon: i-lucide-radio
  to: /panduan-pengawas/pantauan-dan-aksi
  ---
  #title
  Siswa keluar dari halaman ujian

  #description
  Pantau Langsung menandai siapa yang keluar, berapa lama, dan soal yang sedang dibuka.
  :::

  :::u-page-feature
  ---
  icon: i-lucide-laptop
  to: /referensi/backup-dan-keamanan
  ---
  #title
  Harus pindah laptop

  #description
  Semua data dibawa dalam satu file lewat flashdisk, termasuk hasil ujian yang sudah masuk.
  :::

  :::u-page-feature
  ---
  icon: i-lucide-key-round
  to: /panduan-pengawas/penilaian-dan-analisis
  ---
  #title
  Kunci jawaban salah

  #description
  Betulkan kuncinya, klik Nilai Ulang, dan semua nilai dihitung lagi.
  :::

  :::u-page-feature
  ---
  icon: i-lucide-database-backup
  to: /referensi/backup-dan-keamanan
  ---
  #title
  Laptop bermasalah

  #description
  Cadangan harian dibuat otomatis dan disimpan untuk 14 hari pemakaian.
  :::
::

::u-page-section
#title
Satu keluarga aplikasi sekolah

#description
Masing-masing gratis dan bisa dipakai sendiri-sendiri.

#default
  :::keluarga-aplikasi{ini="NILUJI"}
  :::
::

::u-page-section
  :::u-page-c-t-a
  ---
  links:
    - label: Unduh NILUJI
      to: '/rilis'
      trailingIcon: i-lucide-download
    - label: Baca panduan instalasi
      to: '/memulai/instalasi'
      variant: subtle
      icon: i-lucide-book-open
    - label: Studi kasus di permadi.dev
      to: 'https://permadi.dev/id/projek/niluji'
      target: '_blank'
      variant: ghost
      icon: i-lucide-globe
  title: Coba dengan satu kelas dulu
  description: Gratis dan bersumber terbuka. Tersedia untuk Windows, Linux, dan macOS.
  ---
  :::
::

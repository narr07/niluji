#!/usr/bin/env bash
# Uji asap NILUJI Siswa di emulator Android (dipanggil workflow uji-android-siswa.yml).
#
# Memakai APK rilis (diminifikasi R8, ditandatangani kunci sementara), sama seperti yang ditinjau
# Google Play. Setiap langkah diikuti pemeriksaan: proses aplikasi masih sama dan tidak ada crash
# di buffer crash logcat. Semua langkah tetap dijalankan walau ada yang gagal, lalu hasilnya
# diringkas di akhir.
#
# Yang diuji:
#  1. Aplikasi terbuka.
#  2. Ukuran tampilan (density) dan ukuran huruf (font scale) diubah.
#  3. Aplikasi dipindah ke latar lalu dibuka lagi.
#  4. Tampilan dihancurkan saat ditinggal (HP kehabisan memori), lalu dibuat ulang.
#  5. Tombol Kembali menutup layar awal, lalu aplikasi dibuka lagi.
#  6. Ujian contoh: dibuka, soal dijawab, diselesaikan, lalu kembali ke layar awal.
#  7. Pindai QR: kamera dibuka lalu dibatalkan dengan tombol Batal dan tombol Kembali.
#  8. Alamat server salah diketik.
#  9. Monkey: 1500 sentuhan dan tombol acak.
set -uo pipefail

PAKET=com.narr07.niluji.siswa
HASIL=hasil-uji-siswa
mkdir -p "$HASIL"
GAGAL=()
LAPORAN="$HASIL/ringkasan.md"
echo "| Langkah | Hasil |" > "$LAPORAN"
echo "| --- | --- |" >> "$LAPORAN"

selesai() {
	adb logcat -d > "$HASIL/logcat.txt" 2> /dev/null || true
	adb logcat -b crash -d > "$HASIL/logcat-crash.txt" 2> /dev/null || true
	adb shell wm density reset > /dev/null 2>&1 || true
	adb shell settings put system font_scale 1.0 > /dev/null 2>&1 || true
	adb shell settings put global always_finish_activities 0 > /dev/null 2>&1 || true
}
trap selesai EXIT

pid_aplikasi() { adb shell pidof "$PAKET" 2> /dev/null | tr -d '\r' || true; }
jumlah_crash() { adb logcat -b crash -d 2> /dev/null | grep -c "$PAKET" || true; }
# Aplikasi memblokir tangkapan layar (FLAG_SECURE), jadi yang disimpan adalah teks yang tampil di layar.
layar() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 0
	adb exec-out cat /sdcard/ui.xml 2> /dev/null | grep -o 'text="[^"]*"' | sed 's/^text="//; s/"$//' | grep -v '^$' > "$HASIL/$1.txt" || true
}
buka() { adb shell am start -W -n "$PAKET/.MainActivity" > /dev/null; sleep "${1:-6}"; }

# Hasil langkah: lolos bila crash tidak bertambah dan (bila diminta) PID tetap sama.
CRASH_AWAL=0
periksa() {
	local nama=$1 pid_harus=${2:-}
	local crash
	crash=$(jumlah_crash)
	local pid
	pid=$(pid_aplikasi)
	if [ "$crash" -gt "$CRASH_AWAL" ]; then
		GAGAL+=("$nama: crash")
		echo "| $nama | ❌ crash (lihat logcat-crash.txt) |" >> "$LAPORAN"
		echo "GAGAL: $nama — crash" >&2
		adb logcat -b crash -d | tail -40 >&2
		CRASH_AWAL=$crash
	elif [ -z "$pid" ]; then
		GAGAL+=("$nama: proses mati")
		echo "| $nama | ❌ proses aplikasi mati |" >> "$LAPORAN"
		echo "GAGAL: $nama — proses mati" >&2
	elif [ -n "$pid_harus" ] && [ "$pid" != "$pid_harus" ]; then
		GAGAL+=("$nama: proses dimulai ulang")
		echo "| $nama | ❌ proses dimulai ulang ($pid_harus → $pid) |" >> "$LAPORAN"
		echo "GAGAL: $nama — proses dimulai ulang" >&2
	else
		echo "| $nama | ✅ |" >> "$LAPORAN"
		echo "Lolos: $nama"
	fi
}

# Elemen di layar dicari lewat pohon aksesibilitas (isi WebView ikut terbaca), lalu diketuk.
ketuk_teks() {
	local teks=$1
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 1
	adb exec-out cat /sdcard/ui.xml > "$HASIL/ui.xml" 2> /dev/null || return 1
	local titik
	titik=$(python3 - "$HASIL/ui.xml" "$teks" << 'PY'
import re, sys, xml.etree.ElementTree as ET
pohon = ET.parse(sys.argv[1])
cari = sys.argv[2].lower()
# Urutan: teks sama persis, lalu diawali teks itu, lalu memuat teks itu.
uji = [lambda t: t == cari, lambda t: t.startswith(cari), lambda t: cari in t]
simpul = []
for n in pohon.iter("node"):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds") or "[0,0][0,0]"))
    if x2 > x1 and y2 > y1:
        label = [(n.get(k) or "").strip().lower() for k in ("text", "content-desc", "hint")]
        simpul.append((label, ((x1 + x2) // 2, (y1 + y2) // 2)))
for cocok in uji:
    hit = next((p for label, p in simpul if any(t and cocok(t) for t in label)), None)
    if hit:
        print(*hit)
        break
PY
)
	if [ -z "$titik" ]; then
		echo "Tidak ketemu di layar: $teks" >&2
		return 1
	fi
	# shellcheck disable=SC2086
	adb shell input tap $titik
}

ada_teks() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 1
	adb exec-out cat /sdcard/ui.xml 2> /dev/null | grep -qi "$1"
}

APK=$(find src-tauri/gen/android/app/build/outputs/apk -name '*-signed.apk' | head -1)
echo "APK: $APK"
adb install -r "$APK"
adb logcat -c || true
adb logcat -b crash -c || true

# 1. Dibuka.
buka 10
layar 01-dibuka
PID=$(pid_aplikasi)
echo "PID aplikasi: $PID"
periksa "1. Aplikasi terbuka"
cp "$(find src-tauri/gen/android/app/build/outputs/mapping -name mapping.txt | head -1)" "$HASIL/mapping.txt" 2> /dev/null || true
# ML Kit harus terdaftar di build rilis (R8). Bila tidak, pemindaian QR crash di bingkai kamera pertama.
if adb logcat -d | grep -q "Invalid component registrar"; then
	GAGAL+=("1b. ML Kit tidak terdaftar (aturan R8)")
	echo "| 1b. ML Kit terdaftar | ❌ Invalid component registrar |" >> "$LAPORAN"
else
	echo "| 1b. ML Kit terdaftar | ✅ |" >> "$LAPORAN"
fi

# 2. Ukuran tampilan dan ukuran huruf.
adb shell wm density 560
sleep 6
layar 02a-density
periksa "2a. Ukuran tampilan diubah" "$PID"
adb shell wm density reset
sleep 4
adb shell settings put system font_scale 1.3
sleep 6
layar 02b-huruf-besar
periksa "2b. Ukuran huruf diubah" "$PID"
adb shell settings put system font_scale 1.0
sleep 4

# 3. Latar lalu dibuka lagi.
PID=$(pid_aplikasi)
adb shell input keyevent KEYCODE_HOME
sleep 4
buka
periksa "3. Ke latar lalu dibuka lagi" "$PID"

# 4. Tampilan dihancurkan lalu dibuat ulang.
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME
sleep 5
buka 8
layar 04-dibuat-ulang
periksa "4. Tampilan dihancurkan lalu dibuat ulang"
adb shell settings put global always_finish_activities 0

# 5. Kembali dari layar awal, lalu dibuka lagi.
adb shell input keyevent KEYCODE_BACK
sleep 4
buka 8
layar 05-kembali-dibuka-lagi
periksa "5. Tombol Kembali lalu dibuka lagi"

# 6. Ujian contoh.
if ketuk_teks "Coba Ujian Contoh"; then
	sleep 4
	# Permintaan menyematkan aplikasi dari Android: tolak supaya langkah berikutnya bisa jalan.
	ketuk_teks "No thanks" > /dev/null 2>&1 && sleep 1
	layar 06a-contoh-dibuka
	for _ in 1 2 3 4 5; do
		# Pilih jawaban pertama lalu ke soal berikutnya.
		ketuk_teks "A. " || true
		sleep 1
		ketuk_teks "Berikutnya" || true
		sleep 1
	done
	layar 06b-contoh-dijawab
	ketuk_teks "Selesai" && sleep 2 && ketuk_teks "Ya, selesai" && sleep 2
	layar 06c-contoh-nilai
	if ada_teks "Nilai"; then echo "Nilai ujian contoh tampil."; else GAGAL+=("6. Nilai ujian contoh tidak tampil"); fi
	adb shell input keyevent KEYCODE_BACK
	sleep 2
	ketuk_teks "Keluar" || true
	sleep 3
	layar 06d-kembali-ke-awal
	periksa "6. Ujian contoh"
else
	GAGAL+=("6. Tombol Coba Ujian Contoh tidak ada")
	echo "| 6. Ujian contoh | ❌ tombol tidak ada |" >> "$LAPORAN"
fi

# 7. Pindai QR lalu dibatalkan.
adb shell pm grant "$PAKET" android.permission.CAMERA || true
if ketuk_teks "Pindai QR Akses Ujian"; then
	sleep 10
	layar 07a-kamera
	if ! grep -q "Arahkan kamera" "$HASIL/07a-kamera.txt"; then GAGAL+=("7. Layar pindai QR tidak muncul"); fi
	# Biarkan kamera mengirim bingkai beberapa detik: di sinilah crash ML Kit dulu terjadi.
	sleep 8
	ketuk_teks "Batal" || GAGAL+=("7. Tombol Batal tidak ada")
	sleep 3
	layar 07b-batal
	ketuk_teks "Pindai QR Akses Ujian" && sleep 10
	adb shell input keyevent KEYCODE_BACK
	sleep 3
	layar 07c-kembali-saat-memindai
	if ! grep -q "Coba Ujian Contoh" "$HASIL/07c-kembali-saat-memindai.txt"; then GAGAL+=("7. Kembali saat memindai tidak kembali ke layar awal"); fi
	periksa "7. Pindai QR dibatalkan"
else
	GAGAL+=("7. Tombol Pindai QR tidak ada")
	echo "| 7. Pindai QR | ❌ tombol tidak ada |" >> "$LAPORAN"
fi
buka 3

# 8. Alamat salah.
if ketuk_teks "192.168.1.10"; then
	adb shell input text "8.8.8.8"
	adb shell input keyevent KEYCODE_ENTER
	sleep 3
	layar 08-alamat-salah
fi
periksa "8. Alamat server salah"

# 9. Monkey: sentuhan dan tombol acak, tanpa tombol sistem yang mematikan jaringan.
adb shell monkey -p "$PAKET" --throttle 150 --pct-syskeys 5 --pct-appswitch 5 -s 42 -v 1500 > "$HASIL/monkey.txt" 2>&1 || true
sleep 3
if grep -q "// CRASH\|// NOT RESPONDING" "$HASIL/monkey.txt"; then
	GAGAL+=("9. Monkey menemukan crash/ANR")
	echo "| 9. Monkey 1500 kejadian | ❌ lihat monkey.txt |" >> "$LAPORAN"
else
	buka 3
	periksa "9. Monkey 1500 kejadian"
fi
layar 09-setelah-monkey

adb shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo.txt" 2>&1 || true

echo
cat "$LAPORAN"
if [ ${#GAGAL[@]} -gt 0 ]; then
	echo
	printf 'GAGAL: %s\n' "${GAGAL[@]}" >&2
	exit 1
fi
echo "Semua langkah lolos."

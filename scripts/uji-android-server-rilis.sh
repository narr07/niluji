#!/usr/bin/env bash
# Uji APK RILIS NILUJI Server di emulator (dipanggil workflow uji-android-server.yml, job "rilis").
#
# APK rilis diminifikasi R8 seperti versi Google Play dan ditandatangani kunci sementara. Uji APK
# debug tidak menangkap kelas yang dibuang R8 (pelajaran dari NILUJI Siswa: pindai QR crash hanya
# di build rilis). Setiap langkah diikuti pemeriksaan buffer crash logcat. Semua langkah tetap
# dijalankan walau ada yang gagal, lalu diringkas di akhir.
set -uo pipefail

PAKET=com.narr07.niluji.server
HASIL=hasil-uji-server-rilis
mkdir -p "$HASIL"
GAGAL=()
LAPORAN="$HASIL/ringkasan.md"
printf '| Langkah | Hasil |\n| --- | --- |\n' > "$LAPORAN"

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
buka() { adb shell am start -W -n "$PAKET/.MainActivity" > /dev/null; sleep "${1:-6}"; }
sehat() { curl -fsS --max-time 5 http://127.0.0.1:18080/api/health > /dev/null 2>&1; }
catat() { echo "| $1 | $2 |" >> "$LAPORAN"; }

CRASH_AWAL=0
# Lolos bila crash tidak bertambah, proses hidup, dan (bila diminta) PID sama dan server menjawab.
periksa() {
	local nama=$1 pid_harus=${2:-} cek_server=${3:-ya}
	local crash pid
	crash=$(jumlah_crash)
	pid=$(pid_aplikasi)
	if [ "$crash" -gt "$CRASH_AWAL" ]; then
		GAGAL+=("$nama: crash")
		catat "$nama" "❌ crash (lihat logcat-crash.txt)"
		adb logcat -b crash -d | tail -40 >&2
		CRASH_AWAL=$crash
	elif [ -z "$pid" ]; then
		GAGAL+=("$nama: proses mati")
		catat "$nama" "❌ proses aplikasi mati"
	elif [ -n "$pid_harus" ] && [ "$pid" != "$pid_harus" ]; then
		GAGAL+=("$nama: proses dimulai ulang")
		catat "$nama" "❌ proses dimulai ulang ($pid_harus → $pid)"
	elif [ "$cek_server" = ya ] && ! sehat; then
		GAGAL+=("$nama: server tidak menjawab")
		catat "$nama" "❌ server tidak menjawab"
	else
		catat "$nama" "✅"
		echo "Lolos: $nama"
	fi
}

# Elemen layar dicari lewat pohon aksesibilitas (isi WebView ikut terbaca), lalu diketuk.
ketuk_teks() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 1
	adb exec-out cat /sdcard/ui.xml > "$HASIL/ui.xml" 2> /dev/null || return 1
	local titik
	titik=$(python3 - "$HASIL/ui.xml" "$1" << 'PY'
import re, sys, xml.etree.ElementTree as ET
cari = sys.argv[2].lower()
uji = [lambda t: t == cari, lambda t: t.startswith(cari), lambda t: cari in t]
simpul = []
for n in ET.parse(sys.argv[1]).iter("node"):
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
	[ -n "$titik" ] || return 1
	# shellcheck disable=SC2086
	adb shell input tap $titik
}

layar() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 0
	adb exec-out cat /sdcard/ui.xml 2> /dev/null | grep -o 'text="[^"]*"\|content-desc="[^"]*"' | sed 's/^[a-z-]*="//; s/"$//' | grep -v '^$' > "$HASIL/$1.txt" || true
	adb exec-out screencap -p > "$HASIL/$1.png" 2> /dev/null || true
}

APK=$(find src-tauri/gen/android/app/build/outputs/apk -name '*-signed.apk' | head -1)
echo "APK: $APK"
adb install -r "$APK"
adb shell pm grant "$PAKET" android.permission.POST_NOTIFICATIONS || true
adb logcat -c || true
adb logcat -b crash -c || true
adb forward tcp:18080 tcp:8080

# 1. Dibuka, server menjawab.
buka 5
for _ in $(seq 1 60); do sehat && break; sleep 2; done
layar 01-dibuka
cp "$(find src-tauri/gen/android/app/build/outputs/mapping -name mapping.txt | head -1)" "$HASIL/mapping.txt" 2> /dev/null || true
periksa "1. Aplikasi terbuka, server menjawab"

# 1b. Tidak ada kelas yang dibuang R8 (refleksi/registrar).
if adb logcat -d | grep -E "$(pid_aplikasi)" | grep -qE "Invalid component registrar|ClassNotFoundException|NoSuchMethodError|NoSuchFieldError"; then
	GAGAL+=("1b. Ada kelas/metode yang hilang di build rilis")
	catat "1b. Kelas yang dibuang R8" "❌ lihat logcat.txt"
else
	catat "1b. Kelas yang dibuang R8" "✅ tidak ada"
fi

# 2. Portal siswa tersaji.
if curl -fsSL --max-time 10 http://127.0.0.1:18080/cbt -o "$HASIL/cbt.html" && grep -qi "<html" "$HASIL/cbt.html"; then
	catat "2. Portal siswa /cbt tersaji" "✅"
else
	GAGAL+=("2. Portal /cbt tidak tersaji")
	catat "2. Portal siswa /cbt tersaji" "❌"
fi

# 3. Ukuran tampilan dan huruf.
PID=$(pid_aplikasi)
adb shell wm density 560
sleep 6
periksa "3a. Ukuran tampilan diubah" "$PID"
adb shell wm density reset
sleep 4
adb shell settings put system font_scale 1.3
sleep 6
periksa "3b. Ukuran huruf diubah" "$PID"
adb shell settings put system font_scale 1.0
sleep 4

# 4. Pindah halaman lewat menu.
for menu in Siswa "Bank Soal" Ujian Hasil Pengaturan Dashboard; do
	if ketuk_teks "$menu"; then sleep 3; layar "04-menu-${menu// /-}"; else echo "Menu tidak ketemu: $menu"; fi
done
periksa "4. Membuka menu Siswa, Bank Soal, Ujian, Hasil, Pengaturan" "$PID"

# 5. Latar, dibuat ulang, tombol Kembali.
adb shell input keyevent KEYCODE_HOME
sleep 4
buka
periksa "5a. Ke latar lalu dibuka lagi" "$PID"
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME
sleep 5
buka 8
periksa "5b. Tampilan dihancurkan lalu dibuat ulang" "$PID"
adb shell settings put global always_finish_activities 0
adb shell input keyevent KEYCODE_BACK
sleep 4
periksa "5c. Tombol Kembali (server tetap hidup)" "$PID"
buka 5

# 6. Monkey: sentuhan dan tombol acak. Monkey bisa saja menekan "Matikan server", jadi yang
#    diperiksa hanya crash/ANR, bukan server menjawab.
adb shell monkey -p "$PAKET" --throttle 150 --pct-syskeys 5 --pct-appswitch 5 -s 42 -v 2000 > "$HASIL/monkey.txt" 2>&1 || true
sleep 3
if grep -q "// CRASH\|// NOT RESPONDING" "$HASIL/monkey.txt"; then
	GAGAL+=("6. Monkey menemukan crash/ANR")
	catat "6. Monkey 2000 kejadian" "❌ lihat monkey.txt"
else
	buka 3
	periksa "6. Monkey 2000 kejadian" "" tidak
fi
adb shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo.txt" 2>&1 || true

echo
cat "$LAPORAN"
if [ ${#GAGAL[@]} -gt 0 ]; then
	printf 'GAGAL: %s\n' "${GAGAL[@]}" >&2
	exit 1
fi
echo "Semua langkah lolos."

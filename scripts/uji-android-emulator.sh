#!/usr/bin/env bash
# Uji asap NILUJI Server di emulator Android (dipanggil workflow uji-android-server.yml).
# Emulator diberi RAM 4 GB, sama dengan HP guru paling minimum di PRD.
#
# Yang diperiksa:
# 1. APK terpasang dan aplikasi terbuka.
# 2. Server ujian menjawab di port 8080, dan /cbt menyajikan halaman ujian siswa.
# 3. Tangkapan layar setiap halaman di empat ukuran layar (PRD 8.4).
# 4. Tampilan aplikasi dihancurkan lalu dibuat ulang (seperti HP 4 GB yang kehabisan memori saat
#    guru membuka aplikasi lain): proses dan server harus tetap hidup.
# 5. Server tetap hidup setelah layar dimatikan dan aplikasi dipindah ke latar (layanan latar depan).
# 6. Pemakaian memori aplikasi (dumpsys meminfo) dicatat untuk dibandingkan dengan batas 600 MB.
set -euo pipefail

PAKET=com.narr07.niluji.server
HASIL=hasil-uji-android
mkdir -p "$HASIL"

# Apa pun hasilnya, simpan log dan kembalikan pengaturan emulator.
selesai() {
	adb logcat -d > "$HASIL/logcat.txt" 2> /dev/null || true
	adb shell wm size reset > /dev/null 2>&1 || true
	adb shell wm density reset > /dev/null 2>&1 || true
	adb shell settings put global always_finish_activities 0 > /dev/null 2>&1 || true
}
trap selesai EXIT

pid_aplikasi() {
	adb shell pidof "$PAKET" 2> /dev/null | tr -d '\r' || true
}

APK=$(find src-tauri/gen/android/app/build/outputs/apk -name '*.apk' | head -1)
echo "APK: $APK"
adb install -r "$APK"
adb shell pm grant "$PAKET" android.permission.POST_NOTIFICATIONS || true
adb logcat -c || true
# Tunggu emulator tenang: tema warna sistem yang baru diterapkan membuat ulang activity, dan bila
# itu terjadi di detik pertama aplikasi dibuka (sebelum Tauri siap) aplikasi gagal mulai.
sleep 90
adb shell am start -W -n "$PAKET/.MainActivity"

adb forward tcp:18080 tcp:8080
tunggu_server() {
	for _ in $(seq 1 90); do
		if curl -fsS http://127.0.0.1:18080/api/health > /dev/null 2>&1; then return 0; fi
		sleep 2
	done
	echo "Server tidak menjawab di port 8080" >&2
	return 1
}
tunggu_server
echo "Server menjawab."

curl -fsS http://127.0.0.1:18080/api/health | tee "$HASIL/health.json"
echo
curl -fsSL http://127.0.0.1:18080/cbt -o "$HASIL/cbt.html"
grep -qi "<html" "$HASIL/cbt.html"
echo "Halaman /cbt tersaji ($(wc -c < "$HASIL/cbt.html") byte)."

sleep 10
adb exec-out screencap -p > "$HASIL/01-dibuka.png"
adb shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo-dibuka.txt"
PID=$(pid_aplikasi)
echo "PID aplikasi: $PID"

# 3. Tangkapan layar semua halaman di empat ukuran, lewat DevTools WebView build debug.
adb forward tcp:9222 "localabstract:webview_devtools_remote_$PID"
bun scripts/uji-android-tangkap.ts "$HASIL/layar" || echo "Tangkapan layar halaman gagal; uji lain tetap dilanjutkan."
if [ "$(pid_aplikasi)" != "$PID" ]; then
	echo "GAGAL: proses aplikasi hilang atau berganti saat ukuran layar diubah (PID $PID -> '$(pid_aplikasi)')." >&2
	exit 1
fi
curl -fsS http://127.0.0.1:18080/api/health > /dev/null
echo "Aplikasi dan server bertahan saat ukuran layar diubah."

# 4. Tampilan dihancurkan saat aplikasi ditinggal, lalu dibuat ulang saat dibuka lagi.
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME
sleep 5
curl -fsS http://127.0.0.1:18080/api/health > /dev/null
echo "Server hidup saat tampilan aplikasi dihancurkan."
adb shell am start -W -n "$PAKET/.MainActivity"
sleep 8
adb exec-out screencap -p > "$HASIL/02-dibuat-ulang.png"
if [ "$(pid_aplikasi)" != "$PID" ]; then
	echo "GAGAL: proses aplikasi hilang atau berganti setelah tampilan dibuat ulang (PID $PID -> '$(pid_aplikasi)')." >&2
	exit 1
fi
curl -fsS http://127.0.0.1:18080/api/health > /dev/null
echo "Aplikasi dan server bertahan saat tampilan dibuat ulang."
adb shell settings put global always_finish_activities 0

# 5. Layar mati dan aplikasi di latar: server harus tetap menjawab.
adb shell input keyevent KEYCODE_HOME
adb shell input keyevent KEYCODE_SLEEP
sleep 90
curl -fsS http://127.0.0.1:18080/api/health > /dev/null
echo "Server tetap hidup setelah 90 detik layar mati."
adb shell dumpsys activity services "$PAKET" > "$HASIL/layanan.txt"
grep -q "NilujiServerService" "$HASIL/layanan.txt"
grep -qi "isForeground=true" "$HASIL/layanan.txt"
echo "Layanan latar depan berjalan."

# 6. Memori.
adb shell input keyevent KEYCODE_WAKEUP
adb shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo-latar.txt"
TOTAL_KB=$(grep -m1 -E "TOTAL PSS:|TOTAL:" "$HASIL/meminfo-latar.txt" | grep -oE '[0-9]+' | head -1 || echo 0)
echo "Memori (PSS) di latar: $((TOTAL_KB / 1024)) MB (batas PRD: 600 MB)"

#!/usr/bin/env bash
# Uji NILUJI Server di perangkat Android asli (HP guru atau IFP) yang tersambung lewat adb.
# Tidak mengubah pengaturan perangkat (tanpa wm size, tanpa opsi developer tambahan).
#
# Pemakaian: bash scripts/uji-android-perangkat.sh <file.apk> [detik-layar-mati]
#
# Yang diperiksa:
# 1. APK terpasang dan aplikasi terbuka.
# 2. Server menjawab di port 80 atau 8080 dan /cbt tersaji (lewat adb forward).
# 3. Server bisa dijangkau dari komputer ini lewat WiFi/LAN, seperti HP siswa.
# 4. Tangkapan layar setiap halaman di ukuran layar asli perangkat.
# 5. Server tetap hidup setelah aplikasi di latar dan layar mati (default 300 detik), termasuk
#    penghemat baterai bawaan pabrikan (Xiaomi, Oppo, Vivo, IFP).
# 6. Pemakaian memori.
set -uo pipefail

APK=${1:?Pakai: bash scripts/uji-android-perangkat.sh <file.apk> [detik-layar-mati]}
LAYAR_MATI=${2:-300}
PAKET=com.narr07.niluji.server
HASIL=hasil-uji-perangkat/$(date +%Y%m%d-%H%M%S)
mkdir -p "$HASIL"
ADB=${ADB:-adb}
GAGAL=0
lapor() { echo "$1" | tee -a "$HASIL/ringkasan.txt"; }
gagal() { lapor "GAGAL: $1"; GAGAL=1; }

lapor "Perangkat: $($ADB shell getprop ro.product.manufacturer | tr -d '\r') $($ADB shell getprop ro.product.model | tr -d '\r'), Android $($ADB shell getprop ro.build.version.release | tr -d '\r')"
lapor "RAM: $($ADB shell cat /proc/meminfo | head -1 | tr -s ' ' | cut -d' ' -f2) kB"

lapor "Memasang $APK (di Xiaomi, setujui 'Instal via USB' di layar HP bila diminta)..."
$ADB install -r "$APK" || { gagal "APK tidak terpasang"; exit 1; }
$ADB shell pm grant "$PAKET" android.permission.POST_NOTIFICATIONS 2> /dev/null || true
$ADB logcat -c 2> /dev/null || true
$ADB shell am start -W -n "$PAKET/.MainActivity" | tee "$HASIL/mulai.txt"

# Server memakai port 80 bila perangkat mengizinkan, kalau tidak 8080 (lihat server.rs).
PORT=""
for _ in $(seq 1 60); do
	for p in 80 8080; do
		$ADB forward tcp:18080 "tcp:$p" > /dev/null
		if curl -fsS -m 3 http://127.0.0.1:18080/api/health > /dev/null 2>&1; then PORT=$p; break 2; fi
	done
	sleep 2
done
[ -n "$PORT" ] && lapor "Server menjawab di port $PORT." || { gagal "server tidak menjawab di port 80 maupun 8080"; }
if curl -fsSL http://127.0.0.1:18080/cbt -o "$HASIL/cbt.html" && grep -qi "<html" "$HASIL/cbt.html"; then
	lapor "Halaman /cbt tersaji."
else
	gagal "/cbt tidak tersaji"
fi

# 3. Dari komputer ini lewat jaringan, seperti HP siswa.
IP=$($ADB shell ip -4 -o addr show 2> /dev/null | tr -d '\r' | grep -E ' (wlan|eth|ap|swlan)[0-9]* ' | head -1 | sed -E 's/.*inet ([0-9.]+).*/\1/')
if [ -n "$IP" ]; then
	ALAMAT="http://$IP$([ "$PORT" = 80 ] || echo ":$PORT")"
	if curl -fsS -m 5 "$ALAMAT/api/health" > /dev/null 2>&1; then
		lapor "Server terjangkau lewat jaringan di $ALAMAT (seperti HP siswa)."
	else
		lapor "CATATAN: $ALAMAT tidak terjangkau dari komputer ini. Wajar bila komputer tidak di WiFi yang sama, atau router memblokir antarperangkat (client isolation)."
	fi
else
	lapor "CATATAN: perangkat tidak sedang tersambung WiFi/LAN; uji jaringan dilewati."
fi

sleep 5
$ADB exec-out screencap -p > "$HASIL/01-dibuka.png"
$ADB shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo-dibuka.txt"
PID=$($ADB shell pidof "$PAKET" | tr -d '\r')
lapor "PID aplikasi: $PID"

# 4. Tangkapan layar halaman di ukuran asli (build debug membuka DevTools WebView).
if [ -n "$PID" ] && command -v bun > /dev/null; then
	$ADB forward tcp:9222 "localabstract:webview_devtools_remote_$PID" > /dev/null
	# Bun di Windows butuh path Windows, bukan path Git Bash (/e/...).
	ADB_BUN=$(command -v cygpath > /dev/null && cygpath -w "$(command -v "$ADB")" || command -v "$ADB")
	UJI_TANPA_WM=1 ADB="$ADB_BUN" bun scripts/uji-android-tangkap.ts "$HASIL/layar" > "$HASIL/layar.log" 2>&1 \
		&& lapor "Tangkapan layar halaman: $HASIL/layar" \
		|| lapor "CATATAN: tangkapan layar halaman gagal (lihat layar.log)."
	tail -1 "$HASIL/layar.log" | tee -a "$HASIL/ringkasan.txt"
fi

# 5. Layar mati dan aplikasi di latar.
lapor "Aplikasi ke latar dan layar dimatikan selama $LAYAR_MATI detik..."
$ADB shell input keyevent KEYCODE_HOME
$ADB shell input keyevent KEYCODE_SLEEP
hidup=1
for t in $(seq 30 30 "$LAYAR_MATI"); do
	sleep 30
	if ! curl -fsS -m 5 http://127.0.0.1:18080/api/health > /dev/null 2>&1; then
		hidup=0
		gagal "server berhenti menjawab setelah ±$t detik layar mati"
		break
	fi
done
[ $hidup = 1 ] && lapor "Server tetap hidup setelah $LAYAR_MATI detik layar mati."
[ "$($ADB shell pidof "$PAKET" | tr -d '\r')" = "$PID" ] && lapor "Proses aplikasi tetap sama." || gagal "proses aplikasi mati atau berganti"
$ADB shell dumpsys activity services "$PAKET" > "$HASIL/layanan.txt"
grep -qi "isForeground=true" "$HASIL/layanan.txt" && lapor "Layanan latar depan berjalan." || gagal "layanan latar depan tidak aktif"

# 6. Memori.
$ADB shell input keyevent KEYCODE_WAKEUP
$ADB shell dumpsys meminfo "$PAKET" > "$HASIL/meminfo-latar.txt"
KB=$(grep -m1 -E "TOTAL PSS:|TOTAL:" "$HASIL/meminfo-latar.txt" | grep -oE '[0-9]+' | head -1)
lapor "Memori (PSS) di latar: $(( ${KB:-0} / 1024 )) MB (batas PRD: 600 MB)"

$ADB logcat -d > "$HASIL/logcat.txt" 2> /dev/null || true
lapor "Hasil lengkap: $HASIL"
exit $GAGAL

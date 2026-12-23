# Fungsi bantu adb untuk skrip emulator NILUJI Server (di-source; butuh $PAKET dan $HASIL).

buka() { adb shell am start -W -n "$PAKET/.MainActivity" > /dev/null; sleep "${1:-6}"; }
sehat() { curl -fsS --max-time 5 http://127.0.0.1:18080/api/health > /dev/null 2>&1; }

# Elemen dicari lewat pohon aksesibilitas (isi WebView ikut terbaca), lalu diketuk.
# TERAKHIR=1 memilih kecocokan terakhir (menu samping yang terbuka ada di akhir halaman).
ketuk_teks() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 || return 1
	adb exec-out cat /sdcard/ui.xml > "$HASIL/ui.xml" 2> /dev/null || return 1
	local titik
	titik=$(python3 - "$HASIL/ui.xml" "$1" << 'PY'
import os, re, sys, xml.etree.ElementTree as ET
cari = sys.argv[2].lower()
uji = [lambda t: t == cari, lambda t: t.startswith(cari), lambda t: cari in t]
simpul = []
for n in ET.parse(sys.argv[1]).iter("node"):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds") or "[0,0][0,0]"))
    if x2 > x1 and y2 > y1:
        label = [(n.get(k) or "").strip().lower() for k in ("text", "content-desc", "hint")]
        simpul.append((label, ((x1 + x2) // 2, (y1 + y2) // 2)))
for cocok in uji:
    hit = [p for label, p in simpul if any(t and cocok(t) for t in label)]
    if hit:
        print(*(hit[-1] if os.environ.get("TERAKHIR") else hit[0]))
        break
PY
)
	[ -n "$titik" ] || return 1
	# shellcheck disable=SC2086
	adb shell input tap $titik
}

# Dialog sistem "... isn't responding" dari aplikasi bawaan emulator menutupi layar: tutup.
tutup_dialog() {
	adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
	if adb exec-out cat /sdcard/ui.xml 2> /dev/null | grep -q "isn't responding"; then
		ketuk_teks "Close app" || ketuk_teks "Wait"
		sleep 2
	fi
}

# Di layar lebar menu samping selalu tampil; di ponsel buka dulu lewat "Open sidebar".
ke_menu() {
	local _
	for _ in 1 2 3; do
		tutup_dialog
		if { ketuk_teks "Open sidebar" && sleep 2 && TERAKHIR=1 ketuk_teks "$1"; } || TERAKHIR=1 ketuk_teks "$1"; then
			sleep 2
			adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
			adb exec-out cat /sdcard/ui.xml 2> /dev/null | grep -q 'Close sidebar' && adb shell input keyevent KEYCODE_ESCAPE && sleep 1
			return 0
		fi
		adb shell input keyevent KEYCODE_BACK
		sleep 3
		buka 3
	done
	echo "Menu tidak ketemu: $1" >&2
	return 1
}

ketuk_gulir() {
	local _ ukuran lebar tinggi
	ukuran=$(adb shell wm size | tail -1 | grep -o '[0-9]*x[0-9]*')
	lebar=${ukuran%x*}
	tinggi=${ukuran#*x}
	for _ in 1 2 3 4 5 6; do
		tutup_dialog
		ketuk_teks "$1" && return 0
		adb shell input swipe $((lebar / 2)) $((tinggi * 7 / 10)) $((lebar / 2)) $((tinggi * 3 / 10)) 300
		sleep 1
	done
	return 1
}

# Pasang APK, tunggu emulator tenang, buka aplikasi sampai server menjawab, lalu isi data contoh.
siapkan_data_contoh() {
	local apk
	apk=$(find src-tauri/gen/android/app/build/outputs/apk -name '*.apk' | head -1)
	adb install -r "$apk"
	adb shell pm grant "$PAKET" android.permission.POST_NOTIFICATIONS || true
	adb shell pm disable-user --user 0 com.google.android.googlesdksetup > /dev/null 2>&1 || true
	adb shell settings put global hide_error_dialogs 1 || true
	adb forward tcp:18080 tcp:8080
	# Tema sistem yang baru diterapkan bisa menggagalkan start Tauri di detik-detik pertama.
	sleep 90
	buka 5
	for _ in $(seq 1 60); do sehat && break; sleep 2; done
	sehat || { echo "Server tidak menjawab" >&2; return 1; }
	ke_menu Dashboard
	sleep 3
	ketuk_gulir "Isi data contoh" || { echo "Tombol Isi data contoh tidak ketemu" >&2; return 1; }
	sleep 8
}

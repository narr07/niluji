#!/usr/bin/env bash
# Screenshot Google Play NILUJI Server (workflow screenshot-toko-server.yml).
#
# Emulator Android 15: WebView-nya cukup baru untuk Tailwind v4 (emulator uji Android 13 tampil
# polos). Hanya data contoh fiktif: tombol "Isi data contoh", lalu satu siswa contoh sedang
# mengerjakan dan satu sudah selesai lewat API portal, supaya Pantau Langsung dan Hasil berisi.
set -uo pipefail

PAKET=com.narr07.niluji.server
HASIL=screenshot-toko
mkdir -p "$HASIL"
trap 'adb logcat -d > "$HASIL/logcat.txt" 2> /dev/null || true' EXIT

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

potret() { tutup_dialog; adb exec-out screencap -p > "$HASIL/$1.png" 2> /dev/null && echo "Potret: $1"; }

# Bilah status rapi: jam 07.30, baterai penuh, WiFi penuh, tanpa ikon notifikasi.
bilah_demo() {
	adb shell settings put global sysui_demo_allowed 1
	local d="am broadcast -a com.android.systemui.demo -e command"
	adb shell "$d enter" > /dev/null
	adb shell "$d clock -e hhmm 0730" > /dev/null
	adb shell "$d battery -e level 100 -e plugged false" > /dev/null
	adb shell "$d network -e wifi show -e level 4 -e fully true" > /dev/null
	adb shell "$d network -e mobile hide" > /dev/null
	adb shell "$d notifications -e visible false" > /dev/null
}

APK=$(find src-tauri/gen/android/app/build/outputs/apk -name '*.apk' | head -1)
echo "APK: $APK"
adb install -r "$APK"
adb shell pm grant "$PAKET" android.permission.POST_NOTIFICATIONS || true
# Aplikasi bawaan emulator yang sering tidak merespons; dialog galat sistem disembunyikan.
adb shell pm disable-user --user 0 com.google.android.googlesdksetup > /dev/null 2>&1 || true
adb shell settings put global hide_error_dialogs 1 || true
adb shell dumpsys package com.google.android.webview | grep -m1 versionName | tee "$HASIL/webview.txt"
adb forward tcp:18080 tcp:8080

# Tunggu emulator tenang (tema sistem yang baru diterapkan bisa menggagalkan start Tauri).
sleep 90
buka 5
for _ in $(seq 1 60); do sehat && break; sleep 2; done
sehat || { echo "Server tidak menjawab" >&2; exit 1; }

ke_menu Dashboard
sleep 3
ketuk_gulir "Isi data contoh" || { echo "Tombol Isi data contoh tidak ketemu" >&2; exit 1; }
sleep 8

# Siswa 1 menjawab 3 soal (masih mengerjakan), siswa 2 menjawab semua lalu selesai.
python3 - << 'PY'
import json, urllib.request
def api(path, data):
    req = urllib.request.Request("http://127.0.0.1:18080" + path, json.dumps(data).encode(), {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(req, timeout=15))
for nisn, jawab, selesai in (("0000000001", 3, False), ("0000000002", 99, True)):
    api("/api/login", {"nisn": nisn})
    s = api("/api/exam/join", {"token": "CONTOH", "nisn": nisn, "deviceToken": "toko-" + nisn})
    for i, q in enumerate(s["questions"][:jawab]):
        if q["options"]:
            kunci = q["options"][i % len(q["options"])]["key"]
            api("/api/exam/answer", {"sessionId": s["sessionId"], "sessionToken": s["sessionToken"], "questionId": q["id"], "optionKey": kunci})
    if selesai:
        api("/api/exam/submit", {"sessionId": s["sessionId"], "sessionToken": s["sessionToken"]})
    print("Siswa", nisn, "menjawab", min(jawab, len(s["questions"])), "soal", "dan selesai" if selesai else "")
PY

bilah_demo

# Ponsel 1080×1920 (9:16).
adb shell wm size 1080x1920
adb shell wm density 420
sleep 6
n=1
for menu in Dashboard "Pantau Langsung" "Hasil Ujian" "Bank Soal" Siswa "Kelola Ujian"; do
	ke_menu "$menu" && sleep 5 && potret "ponsel-$n-${menu// /-}"
	n=$((n + 1))
done

# Tablet/IFP 1920×1080 (16:9): termasuk Mode Tayang dari tombol "Tayang" di Kelola Ujian.
adb shell wm size 1920x1080
adb shell wm density 240
sleep 6
n=1
for menu in Dashboard "Pantau Langsung" "Hasil Ujian"; do
	ke_menu "$menu" && sleep 5 && potret "tablet-$n-${menu// /-}"
	n=$((n + 1))
done
ke_menu "Kelola Ujian" && sleep 4 && ketuk_teks "Tayang" && sleep 6 && potret "tablet-4-Mode-Tayang"

adb shell wm size reset
adb shell wm density reset
ls -la "$HASIL"

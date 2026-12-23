#!/usr/bin/env bash
# Video deklarasi layanan latar depan (FOREGROUND_SERVICE_SPECIAL_USE) untuk Google Play.
# Workflow video-fgs-server.yml. Urutan: HP server berjalan + notifikasi, layar HP server
# dimatikan, "HP siswa" (browser di runner) tetap bisa mengerjakan, layar dinyalakan dan Pantau
# Langsung menunjukkan jawabannya. Hanya data contoh fiktif.
set -euo pipefail

PAKET=com.narr07.niluji.server
HASIL=video-fgs
mkdir -p "$HASIL"
trap 'adb logcat -d > "$HASIL/logcat.txt" 2> /dev/null || true' EXIT
# shellcheck source=scripts/android-ui.sh
source scripts/android-ui.sh

siapkan_data_contoh
adb shell settings put global sysui_demo_allowed 1
adb shell am broadcast -a com.android.systemui.demo -e command enter > /dev/null
adb shell am broadcast -a com.android.systemui.demo -e command clock -e hhmm 0730 > /dev/null
adb shell am broadcast -a com.android.systemui.demo -e command battery -e level 100 -e plugged false > /dev/null
adb shell wm size 1080x1920
adb shell wm density 420
sleep 5
ke_menu Dashboard
sleep 3

# Bagian 1: server berjalan, notifikasi, Pantau Langsung masih kosong.
adb shell screenrecord --time-limit 24 --bit-rate 6000000 /sdcard/server-1.mp4 &
REKAM=$!
sleep 4
adb shell cmd statusbar expand-notifications
sleep 7
adb shell cmd statusbar collapse
sleep 2
ke_menu "Pantau Langsung"
wait $REKAM || true
adb pull /sdcard/server-1.mp4 "$HASIL/server-1.mp4"

# Bagian 2: layar HP server dimatikan, siswa mengerjakan.
adb shell input keyevent KEYCODE_SLEEP
sleep 4
adb shell dumpsys power | grep -m1 'mWakefulness=' | tee "$HASIL/layar.txt"
grep -q Asleep "$HASIL/layar.txt" || { echo "Layar tidak mati" >&2; exit 1; }
node scripts/video-fgs-siswa.mjs "$HASIL/siswa"
adb shell dumpsys power | grep -m1 'mWakefulness=' | tee -a "$HASIL/layar.txt"
grep -c Asleep "$HASIL/layar.txt" | grep -qx 2 || { echo "Layar menyala selama siswa mengerjakan" >&2; exit 1; }

# Bagian 3: layar dinyalakan, Pantau Langsung berisi jawaban siswa.
adb shell input keyevent KEYCODE_WAKEUP
sleep 1
adb shell wm dismiss-keyguard
sleep 3
adb shell screenrecord --time-limit 12 --bit-rate 6000000 /sdcard/server-3.mp4 &
REKAM=$!
sleep 1
tutup_dialog
wait $REKAM || true
adb pull /sdcard/server-3.mp4 "$HASIL/server-3.mp4"

# Gabung dengan keterangan bahasa Inggris (dibaca peninjau Play).
FONT=/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf
SISWA=$(find "$HASIL/siswa" -name '*.webm' | head -1)
printf 'NILUJI Server\nlocal exam server\n\nkeeps serving students\nwhile the screen is off' > "$HASIL/t0.txt"
printf '1. Teacher phone: server running.\nOngoing notification\n"Server ujian NILUJI aktif".' > "$HASIL/t1.txt"
printf '2. The teacher phone\nscreen is turned OFF.' > "$HASIL/t2.txt"
printf '3. Student device on the same Wi-Fi\nlogs in and answers questions\nwhile the server screen is off.' > "$HASIL/t3.txt"
printf '4. Screen on again: Pantau Langsung\nshows the answers were received.' > "$HASIL/t4.txt"
kartu() { echo "color=c=0x111827:s=720x1280:d=$2:r=30,drawtext=fontfile=$FONT:textfile=$HASIL/$1:fontcolor=white:fontsize=40:line_spacing=14:x=(w-tw)/2:y=(h-th)/2"; }
klip() { echo "scale=720:1280:force_original_aspect_ratio=decrease,pad=720:1280:(ow-iw)/2:(oh-ih)/2:white,fps=30,setsar=1,format=yuv420p,drawtext=fontfile=$FONT:textfile=$HASIL/$1:fontcolor=white:fontsize=30:line_spacing=10:box=1:boxcolor=0x111827@0.85:boxborderw=18:x=(w-tw)/2:y=h-th-60"; }
ffmpeg -y -loglevel error \
	-i "$HASIL/server-1.mp4" -i "$SISWA" -i "$HASIL/server-3.mp4" \
	-filter_complex "$(kartu t0.txt 3)[k0];[0:v]$(klip t1.txt)[a];$(kartu t2.txt 3)[k2];[1:v]$(klip t3.txt)[b];[2:v]$(klip t4.txt)[c];[k0][a][k2][b][c]concat=n=5:v=1:a=0[v]" \
	-map "[v]" -c:v libx264 -preset medium -crf 23 -movflags +faststart "$HASIL/niluji-server-fgs.mp4"
ls -la "$HASIL"

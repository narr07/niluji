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
mkdir -p "$HASIL/siswa"
node scripts/video-fgs-siswa.mjs "$HASIL/siswa" &
SISWA_PID=$!
for _ in $(seq 1 180); do [ -f "$HASIL/siswa/durasi.txt" ] && break; sleep 1; done
[ -f "$HASIL/siswa/durasi.txt" ] || { echo "Siswa tidak selesai menjawab" >&2; exit 1; }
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
touch "$HASIL/siswa/selesai"
wait $SISWA_PID
adb pull /sdcard/server-3.mp4 "$HASIL/server-3.mp4"

# Gabung dengan keterangan bahasa Inggris (dibaca peninjau Play).
FONT=/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf
SISWA=$(find "$HASIL/siswa" -name '*.webm' | head -1)
# Setiap baris keterangan satu drawtext dari file sendiri: tanpa escape, dan ffmpeg 6.x tidak
# menggambar kotak di karakter baris baru.
teks() { # ukuran y_awal jarak opsi_tambahan baris...
	local ukuran=$1 y0=$2 jarak=$3 opsi=$4 out="" i=0 f
	shift 4
	for baris in "$@"; do
		f=$(mktemp "$HASIL/teks-XXXXXX")
		printf '%s' "${baris:- }" > "$f"
		out+=",drawtext=fontfile=$FONT:textfile=$f:fontcolor=white:fontsize=$ukuran:x=(w-tw)/2:y=$y0+$i*$jarak$opsi"
		i=$((i + 1))
	done
	echo "$out"
}
kartu() { # durasi baris...
	local d=$1
	shift
	echo "color=c=0x111827:s=720x1280:d=$d:r=30$(teks 40 "(h-$#*62)/2" 62 "" "$@")"
}
klip() { # baris...
	echo "scale=720:1280:force_original_aspect_ratio=decrease,pad=720:1280:(ow-iw)/2:(oh-ih)/2:white,fps=30,setsar=1,format=yuv420p$(teks 30 "h-80-$#*52" 52 ":box=1:boxcolor=0x111827@0.85:boxborderw=12" "$@")"
}
K0=$(kartu 3 "NILUJI Server" "local exam server" "" "keeps serving students" "while the screen is off")
A=$(klip "1. Teacher phone: server running." "Ongoing notification" "\"Server ujian NILUJI aktif\".")
K2=$(kartu 3 "2. The teacher phone" "screen is turned OFF.")
B=$(klip "3. Student device on the same Wi-Fi" "logs in and answers questions" "while the server screen is off.")
C=$(klip "4. Screen on again: Pantau Langsung" "shows the answers were received.")
ffmpeg -y -loglevel error \
	-i "$HASIL/server-1.mp4" -t "$(cat "$HASIL/siswa/durasi.txt")" -i "$SISWA" -i "$HASIL/server-3.mp4" \
	-filter_complex "$K0[k0];[0:v]$A[a];$K2[k2];[1:v]$B[b];[2:v]$C[c];[k0][a][k2][b][c]concat=n=5:v=1:a=0[v]" \
	-map "[v]" -c:v libx264 -preset medium -crf 23 -movflags +faststart "$HASIL/niluji-server-fgs.mp4"
ls -la "$HASIL"

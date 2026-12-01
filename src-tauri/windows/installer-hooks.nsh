; Hook installer NSIS NILUJI (bundle > windows > nsis > installerHooks di tauri.conf.json).
;
; Sampai v1.6.0 installer .exe memasang NILUJI per pengguna di %LOCALAPPDATA%\Niluji. Sejak
; v1.7.0 NILUJI dipasang untuk semua pengguna di C:\Program Files\Niluji. Supaya tidak ada dua
; NILUJI di komputer yang sama, versi lama per pengguna dicopot diam-diam sebelum file baru disalin.
;
; Data sekolah AMAN: database dan gambar soal ada di %APPDATA%\com.narr07.niluji, bukan di folder
; program. Uninstaller Tauri hanya menghapus data bila kotak "hapus data aplikasi" dicentang di
; layarnya, dan layar itu tidak pernah tampil pada mode diam (/S).

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}" "InstallLocation"
  ${If} $R0 != ""
    ; Nilainya tersimpan berkutip ("C:\...\Niluji"), kutipnya dibuang dulu.
    StrCpy $R1 $R0 1
    ${If} $R1 == '"'
      StrCpy $R0 $R0 -1 1
    ${EndIf}
    ${If} ${FileExists} "$R0\uninstall.exe"
      DetailPrint "Mencopot NILUJI versi lama di $R0 (data sekolah tidak dihapus)"
      ; _?= membuat installer menunggu uninstall selesai, lalu uninstall.exe dihapus sendiri.
      ExecWait '"$R0\uninstall.exe" /S _?=$R0'
      Delete "$R0\uninstall.exe"
      RMDir "$R0"
    ${EndIf}
  ${EndIf}
!macroend

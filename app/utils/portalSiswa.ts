// Aplikasi desktop dimuat dari protokol Tauri sendiri: http(s)://tauri.localhost di Windows dan
// Android, tauri://localhost di macOS/Linux. Siswa selalu membuka server ujian lewat alamat IP.
export const halamanAdminBoleh = (protocol: string, hostname: string) =>
	protocol === "tauri:" || hostname === "tauri.localhost";

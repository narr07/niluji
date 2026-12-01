// Status kehadiran siswa di halaman ujian untuk pengawas, dari laporan halaman ujian
// (lihat pemantauan di pages/cbt.vue dan exam_session::presence).

export interface SesiKehadiran {
	submittedAt: number | null
	leaveCount?: number
	awaySince?: number | null
	lastSeenAt?: number | null
	// Jam server saat data diambil, supaya lama waktu dihitung dengan jam yang sama.
	now?: number
}

// Halaman ujian mengirim sinyal tiap 15 detik; tiga sinyal terlewat dianggap terputus.
const BATAS_TERPUTUS_DETIK = 45;

export const lamaWaktu = (detik: number) => {
	if (detik < 60) return `${Math.max(detik, 1)} dtk`;
	if (detik < 3600) return `${Math.floor(detik / 60)} mnt`;
	return `${Math.floor(detik / 3600)} jam ${Math.floor((detik % 3600) / 60)} mnt`;
};

export const statusKehadiran = (s: SesiKehadiran): { text: string, icon: string } | null => {
	if (s.submittedAt || !s.now) return null;
	if (s.awaySince) return { text: `Di luar halaman ${lamaWaktu(s.now - s.awaySince)}`, icon: "i-lucide-eye-off" };
	if (s.lastSeenAt && s.now - s.lastSeenAt > BATAS_TERPUTUS_DETIK) return { text: `Terputus ${lamaWaktu(s.now - s.lastSeenAt)}`, icon: "i-lucide-wifi-off" };
	return null;
};

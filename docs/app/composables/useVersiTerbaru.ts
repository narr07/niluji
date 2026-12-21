// Versi rilis terbaru dibaca dari GitHub di browser pengunjung, jadi lencana versi dan tombol unduh
// langsung ikut berubah begitu rilis terbit, tanpa membangun ulang situs. Sebelum terbaca (atau kalau
// API GitHub gagal/terkena batas), yang tampil versi package.json aplikasi saat situs dibangun.
let dimuat = false;

export function useVersiTerbaru() {
	const { repository, version } = useAppConfig();
	const versi = useState("versi-terbaru", () => String(version));
	if (import.meta.client && !dimuat) {
		dimuat = true;
		$fetch<{ tag_name: string }>(`https://api.github.com/repos/${repository}/releases/latest`)
			.then(r => (versi.value = r.tag_name.replace(/^v/, "")))
			.catch(() => {});
	}
	return versi;
}

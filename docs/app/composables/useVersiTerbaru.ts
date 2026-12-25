// Versi rilis terbaru dibaca dari GitHub di browser pengunjung, jadi lencana versi dan tombol unduh
// langsung ikut berubah begitu rilis terbit, tanpa membangun ulang situs. Sebelum terbaca (atau kalau
// API GitHub gagal/terkena batas), yang tampil versi package.json aplikasi saat situs dibangun.
let dimuat = false;

/** Isi catatan rilis terbaru dari GitHub; kosong sebelum terbaca. */
export const useIsiRilis = () => useState("isi-rilis", () => "");

export function useVersiTerbaru() {
	const { repository, version } = useAppConfig();
	const versi = useState("versi-terbaru", () => String(version));
	const isi = useIsiRilis();
	if (import.meta.client && !dimuat) {
		dimuat = true;
		$fetch<{ tag_name: string; body: string | null }>(`https://api.github.com/repos/${repository}/releases/latest`)
			.then((r) => {
				versi.value = r.tag_name.replace(/^v/, "");
				isi.value = r.body ?? "";
			})
			.catch(() => {});
	}
	return versi;
}

import { halamanAdminBoleh } from "~/utils/portalSiswa";

// Server ujian di laptop pengawas menyajikan build yang sama dengan aplikasi admin, jadi alamat
// seperti http://192.168.1.10/hasil di browser siswa (atau di APK siswa) akan membuka tampilan
// admin. Datanya memang tidak bisa diambil dari sana, tetapi siswa jadi bingung. Di luar aplikasi
// desktop, semua halaman selain portal ujian dialihkan ke /cbt. Saat `nuxt dev` halaman admin
// tetap bisa dibuka di browser untuk pengembangan.
export default defineNuxtRouteMiddleware((to) => {
	if (import.meta.dev || to.path === "/cbt") return;
	if (halamanAdminBoleh(window.location.protocol, window.location.hostname)) return;
	return navigateTo({ path: "/cbt", query: to.query }, { replace: true });
});

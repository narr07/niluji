import { invoke, isTauri } from "@tauri-apps/api/core";

// Satu sumber untuk perbedaan NILUJI Desktop dan NILUJI Server untuk Android (IFP dan HP guru).

export interface InfoPerangkat {
	platform: "android" | "windows" | "macos" | "linux"
	ramMb: number | null
	ruangKosongMb: number | null
	ramCukup: boolean
	ruangCukup: boolean
	modeRinganDisarankan: boolean
}

export type PilihanModeRingan = "otomatis" | "nyala" | "mati";

const KUNCI_MODE_RINGAN = "niluji-mode-ringan";

/** Aplikasi NILUJI Server di Android (bukan browser siswa, bukan desktop). */
export const isAndroidApp = () =>
	typeof window !== "undefined" && isTauri() && /Android/i.test(navigator.userAgent);

/** NILUJI Desktop (Windows, macOS, Linux). */
export const isDesktopApp = () => typeof window !== "undefined" && isTauri() && !isAndroidApp();

const info = ref<InfoPerangkat | null>(null);
const pilihanModeRingan = ref<PilihanModeRingan>("otomatis");
let dimuat = false;

const bacaPilihan = (): PilihanModeRingan => {
	try {
		const v = localStorage.getItem(KUNCI_MODE_RINGAN);
		return v === "nyala" || v === "mati" ? v : "otomatis";
	} catch {
		return "otomatis";
	}
};

/**
 * Mode Ringan: aktif otomatis di HP ber-RAM ≤ 5 GB (HP 4 GB adalah perangkat acuan terendah),
 * atau dinyalakan/dimatikan manual di Pengaturan. Hanya mengubah tampilan admin, tidak pernah
 * mengubah ujian siswa.
 */
const modeRingan = computed(() => {
	if (pilihanModeRingan.value === "nyala") return true;
	if (pilihanModeRingan.value === "mati") return false;
	return info.value?.modeRinganDisarankan ?? false;
});

const terapkanKelas = (aktif: boolean) => {
	if (typeof document === "undefined") return;
	document.documentElement.classList.toggle("mode-ringan", aktif);
	document.documentElement.classList.toggle("niluji-android", isAndroidApp());
	// Di aplikasi Android, keyboard layar mengecilkan halaman supaya isian yang diketik tidak tertutup.
	// Halaman ujian siswa (/cbt di browser siswa) tidak terkena, karena itu bukan aplikasi Android.
	if (isAndroidApp()) {
		document.querySelectorAll<HTMLMetaElement>("meta[name=viewport]").forEach((m) => {
			if (!m.content.includes("interactive-widget")) m.content += ", interactive-widget=resizes-content";
		});
	}
};

export const usePerangkat = () => {
	const muat = async () => {
		if (dimuat || !isTauri()) return;
		dimuat = true;
		pilihanModeRingan.value = bacaPilihan();
		try {
			info.value = await invoke<InfoPerangkat>("info_perangkat");
		} catch {
			info.value = null;
		}
		terapkanKelas(modeRingan.value);
	};

	const aturModeRingan = (pilihan: PilihanModeRingan) => {
		pilihanModeRingan.value = pilihan;
		try {
			localStorage.setItem(KUNCI_MODE_RINGAN, pilihan);
		} catch {
			// Penyimpanan lokal penuh/diblokir: pilihan tetap berlaku sampai aplikasi ditutup.
		}
		terapkanKelas(modeRingan.value);
	};

	return {
		info: readonly(info),
		modeRingan,
		pilihanModeRingan: readonly(pilihanModeRingan),
		isAndroid: isAndroidApp(),
		isDesktop: isDesktopApp(),
		muat,
		aturModeRingan
	};
};

/**
 * Memanggil `fn` tiap `ms` milidetik selama halaman terlihat.
 * - Berhenti saat aplikasi tidak terlihat (layar HP mati, aplikasi lain dibuka); begitu terlihat
 *   lagi, langsung diperbarui sekali. Server ujian siswa tidak terpengaruh.
 * - Di Mode Ringan jedanya diperpanjang (misalnya Pantau Langsung 3 → 5 detik).
 * Panggilan berikutnya tidak dimulai selama panggilan sebelumnya belum selesai.
 * `otomatis: false`: tidak mulai sendiri saat halaman tampil; panggil `mulai()` setelah data awal dimuat.
 */
export const usePolling = (
	fn: () => unknown,
	ms: number,
	opsi: { ringanMs?: number, segera?: boolean, otomatis?: boolean } = {}
) => {
	let timer: ReturnType<typeof setTimeout> | undefined;
	let berjalan = false;
	let aktif = false;

	const jeda = () => (modeRingan.value ? (opsi.ringanMs ?? Math.round(ms * 5 / 3)) : ms);
	const terlihat = () => typeof document === "undefined" || document.visibilityState !== "hidden";

	const jadwalkan = () => {
		clearTimeout(timer);
		if (aktif && terlihat()) timer = setTimeout(jalankan, jeda());
	};

	const jalankan = async () => {
		if (berjalan) return;
		berjalan = true;
		try {
			await fn();
		} catch {
			// Kesalahan ditangani oleh `fn` sendiri; polling tetap lanjut.
		} finally {
			berjalan = false;
			jadwalkan();
		}
	};

	const saatTerlihat = () => {
		if (terlihat()) void jalankan();
		else clearTimeout(timer);
	};

	const mulai = () => {
		if (aktif) return;
		aktif = true;
		document.addEventListener("visibilitychange", saatTerlihat);
		if (opsi.segera === false) jadwalkan();
		else void jalankan();
	};

	const berhenti = () => {
		aktif = false;
		clearTimeout(timer);
		document.removeEventListener("visibilitychange", saatTerlihat);
	};

	if (opsi.otomatis !== false) onMounted(mulai);
	onBeforeUnmount(berhenti);

	return { mulai, berhenti, sekarang: jalankan };
};

/**
 * Layar sempit (HP tegak, < 768 px): tabel diganti daftar kartu supaya tidak perlu geser ke samping.
 * IFP, tablet mendatar, dan laptop tetap memakai tabel.
 */
export const useLayarSempit = () => useMediaQuery("(max-width: 767px)");

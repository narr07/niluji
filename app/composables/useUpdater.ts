import type { Update } from "@tauri-apps/plugin-updater";
import { isTauri } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check } from "@tauri-apps/plugin-updater";

// Status pembaruan dibagi antara jendela pembaruan (layout) dan halaman Tentang.
const update = shallowRef<Update | null>(null);
const open = ref(false);
const checking = ref(false);
const installing = ref(false);
const progress = ref(0);
const error = ref("");

const pesanError = (err: unknown) => {
	const text = err instanceof Error ? err.message : String(err);
	if (/signature/i.test(text)) return "Tanda tangan file pembaruan tidak cocok, pembaruan dibatalkan demi keamanan. Unduh installer dari situs NILUJI.";
	if (/network|connect|dns|timed? ?out|request/i.test(text)) return "Gagal menghubungi server pembaruan. Periksa koneksi internet lalu coba lagi.";
	return text;
};

// Cek dan pasang pembaruan dari GitHub Releases. File pembaruan ditandatangani dan diverifikasi
// updater dengan kunci publik di tauri.conf.json sebelum dipasang.
export const useUpdater = () => {
	// `silent`: tanpa pesan bila offline, gagal, atau tidak ada pembaruan (dipakai saat aplikasi dibuka).
	const cek = async (silent = false) => {
		// Di Android pembaruan lewat Play Store, bukan updater desktop.
		if (!isTauri() || isAndroidApp()) return false;
		if (!navigator.onLine) {
			if (!silent) error.value = "Tidak ada koneksi internet.";
			return false;
		}
		checking.value = true;
		error.value = "";
		try {
			const found = await check();
			update.value = found;
			if (found) open.value = true;
			return Boolean(found);
		} catch (err) {
			if (!silent) error.value = pesanError(err);
			return false;
		} finally {
			checking.value = false;
		}
	};

	const pasang = async () => {
		const u = update.value;
		if (!u) return;
		installing.value = true;
		progress.value = 0;
		error.value = "";
		let total = 0;
		let done = 0;
		try {
			await u.downloadAndInstall((ev) => {
				if (ev.event === "Started") total = ev.data.contentLength ?? 0;
				if (ev.event === "Progress") {
					done += ev.data.chunkLength;
					progress.value = total ? Math.min(100, Math.round((done / total) * 100)) : 0;
				}
				if (ev.event === "Finished") progress.value = 100;
			});
			// Windows: installer berjalan lalu aplikasi ditutup. Sistem lain: aplikasi dibuka ulang.
			await relaunch();
		} catch (err) {
			error.value = pesanError(err);
			installing.value = false;
		}
	};

	const nanti = () => {
		open.value = false;
	};

	return { update, open, checking, installing, progress, error, cek, pasang, nanti };
};

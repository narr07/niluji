import { invoke } from "@tauri-apps/api/core";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";

// Simpan dan buka file pilihan pengguna dengan cara yang sama di desktop dan Android.
//
// Desktop: dialog memberi path biasa, langsung dipakai perintah Rust.
// Android: dialog memberi alamat content:// (Download, Google Drive, flashdisk). File disalin lewat
// folder sementara aplikasi (src-tauri/src/berkas_android.rs) supaya perintah Rust tetap sama.

interface Filter { name: string, extensions: string[] }

// Di Android, menekan Batal di pemilih file menghasilkan galat, bukan null.
const dibatalkan = (e: unknown) => /cancel/i.test(String(e));

/**
 * Minta tempat simpan, lalu jalankan `buat(path)` yang menulis file ke path itu.
 * Mengembalikan hasil `buat`, atau undefined bila pengguna membatalkan.
 */
export const simpanBerkas = async <T>(opsi: { namaBawaan: string, filter: Filter, buat: (path: string) => Promise<T> }): Promise<T | undefined> => {
	if (!isAndroidApp()) {
		const path = await saveDialog({ defaultPath: opsi.namaBawaan, filters: [opsi.filter] });
		return path ? opsi.buat(path) : undefined;
	}
	let alamat: string | null;
	try {
		// Tanpa filter: Android tidak mengenal ekstensi seperti .niluji dan malah menyembunyikannya.
		alamat = await saveDialog({ defaultPath: opsi.namaBawaan });
	} catch (e) {
		if (dibatalkan(e)) return undefined;
		throw e;
	}
	if (!alamat) return undefined;
	const sementara = await invoke<string>("android_path_sementara", { nama: opsi.namaBawaan });
	const hasil = await opsi.buat(sementara);
	await invoke("android_salin_ke_uri", { path: sementara, alamat });
	return hasil;
};

/**
 * Minta pengguna memilih satu file. Mengembalikan path yang bisa dibaca perintah Rust, atau
 * undefined bila dibatalkan. Di Android file disalin dulu ke folder sementara aplikasi.
 */
export const pilihBerkas = async (opsi: { filter: Filter, namaSementara: string }): Promise<string | undefined> => {
	if (!isAndroidApp()) {
		const path = await openDialog({ multiple: false, filters: [opsi.filter] });
		return typeof path === "string" ? path : undefined;
	}
	let alamat: string | null;
	try {
		alamat = await openDialog({ multiple: false });
	} catch (e) {
		if (dibatalkan(e)) return undefined;
		throw e;
	}
	if (typeof alamat !== "string") return undefined;
	return invoke<string>("android_salin_dari_uri", { alamat, nama: opsi.namaSementara });
};

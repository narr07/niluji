// Tangkapan layar setiap halaman NILUJI Server di emulator, untuk daftar periksa PRD 8.4.
// Dipanggil oleh scripts/uji-android-emulator.sh setelah DevTools WebView diteruskan ke port 9222.
//
// Ukuran layar diubah sungguhan lewat `wm size` + `wm density` (bukan emulasi DevTools, yang di
// WebView Android menggambar halaman berulang). Pergantian ukuran membuat Android membuat ulang
// tampilan aplikasi, jadi sekaligus menguji bahwa aplikasi dan server bertahan saat itu terjadi.
// Hanya membuka halaman (tidak mengubah data). Laporan ditulis ke ringkasan.md.

import { mkdirSync, writeFileSync } from "node:fs";

const KELUAR = process.argv[2] ?? "hasil-uji-android/layar";
mkdirSync(KELUAR, { recursive: true });

// Perangkat asli (UJI_TANPA_WM=1): satu ukuran saja, ukuran asli layar; pengaturan perangkat tidak diubah.
const TANPA_WM = process.env.UJI_TANPA_WM === "1";
// Lebar CSS = piksel / (density / 160).
const UKURAN = TANPA_WM ? [{ nama: "asli", size: "", density: 0 }] : [
	{ nama: "hp-360x800", size: "720x1600", density: 320 },
	{ nama: "hp-412x915", size: "1080x2400", density: 420 },
	{ nama: "tablet-800x1280", size: "1600x2560", density: 320 },
	{ nama: "mendatar-1280x800", size: "2560x1600", density: 320 }
];
const HALAMAN = ["/", "/siswa", "/soal", "/ujian", "/pantau", "/hasil", "/pengaturan", "/pengaturan/perangkat", "/panduan", "/tentang"];

const adb = (...args: string[]) => {
	const r = Bun.spawnSync([process.env.ADB ?? "adb", ...args]);
	return r.stdout;
};
const jeda = (ms: number) => new Promise((ok) => setTimeout(ok, ms));

interface Jawaban { id?: number, result?: { result?: { value?: unknown } } }

const sambung = async () => {
	for (let i = 0; i < 30; i++) {
		try {
			const daftar = await (await fetch("http://127.0.0.1:9222/json")).json() as { type: string, url: string, webSocketDebuggerUrl: string }[];
			const target = daftar.find((t) => t.type === "page");
			if (target) {
				const ws = new WebSocket(target.webSocketDebuggerUrl);
				await new Promise((ok, gagal) => {
					ws.onopen = ok;
					ws.onerror = gagal;
				});
				return ws;
			}
		} catch {
			// WebView sedang dibuat ulang; coba lagi.
		}
		await jeda(1000);
	}
	throw new Error("WebView NILUJI tidak ditemukan di DevTools");
};

const laporan: string[] = ["| Ukuran | Halaman | Lebar CSS | Gulir mendatar | Elemen melewati tepi kanan |", "| --- | --- | --- | --- | --- |"];
let adaMasalah = false;

// Elemen terlihat yang tepi kanannya melewati layar (mis. isi navbar yang terpotong). Wadah yang
// memang bisa digulir mendatar (tabel lebar) dan isinya dilewati.
const CEK_TEPI = `(() => {
	const lebar = window.innerWidth;
	const hasil = [];
	for (const el of document.querySelectorAll("body *")) {
		const r = el.getBoundingClientRect();
		if (r.width === 0 || r.height === 0 || r.right <= lebar + 1 || r.left >= lebar) continue;
		if (el.closest("svg")) continue;
		let p = el.parentElement, digulir = false;
		while (p) {
			const o = getComputedStyle(p).overflowX;
			if (o === "auto" || o === "scroll") { digulir = true; break; }
			p = p.parentElement;
		}
		if (digulir || getComputedStyle(el).visibility === "hidden") continue;
		const teks = (el.getAttribute("aria-label") || el.textContent || "").trim().slice(0, 30);
		hasil.push(el.tagName.toLowerCase() + (teks ? " \\"" + teks + "\\"" : ""));
	}
	return [document.documentElement.scrollWidth, lebar, [...new Set(hasil)].slice(0, 4)];
})()`;

for (const u of UKURAN) {
	if (!TANPA_WM) {
		adb("shell", "wm", "size", u.size);
		adb("shell", "wm", "density", String(u.density));
		await jeda(6000);
	}
	const ws = await sambung();
	let nomor = 0;
	const menunggu = new Map<number, (v: Jawaban) => void>();
	ws.onmessage = (e) => {
		const pesan = JSON.parse(String(e.data)) as Jawaban;
		if (pesan.id && menunggu.has(pesan.id)) {
			menunggu.get(pesan.id)!(pesan);
			menunggu.delete(pesan.id);
		}
	};
	const nilai = (expression: string) =>
		new Promise<unknown>((ok) => {
			const id = ++nomor;
			menunggu.set(id, (j) => ok(j.result?.result?.value));
			ws.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
		});

	for (const path of HALAMAN) {
		await nilai(`document.querySelector("#__nuxt").__vue_app__.config.globalProperties.$router.push(${JSON.stringify(path)})`);
		await jeda(2500);
		const [scroll, lebar, tepi] = (await nilai(CEK_TEPI)) as [number, number, string[]];
		const meluap = scroll > lebar + 1;
		if (meluap || tepi.length) adaMasalah = true;
		laporan.push(`| ${u.nama} | ${path} | ${lebar} | ${meluap ? `**ya** (${scroll} px)` : "tidak"} | ${tepi.length ? tepi.join(", ") : "-"} |`);
		const file = `${u.nama}${path === "/" ? "-dashboard" : path.replaceAll("/", "-")}.png`;
		writeFileSync(`${KELUAR}/${file}`, adb("exec-out", "screencap", "-p"));
	}
	ws.close();
}
if (!TANPA_WM) {
	adb("shell", "wm", "size", "reset");
	adb("shell", "wm", "density", "reset");
}

writeFileSync(`${KELUAR}/ringkasan.md`, `${laporan.join("\n")}\n`);
console.log(laporan.join("\n"));
console.log(adaMasalah ? "PERINGATAN: ada halaman yang meluap atau terpotong; lihat tabel di atas." : "Tidak ada halaman yang meluap atau terpotong.");

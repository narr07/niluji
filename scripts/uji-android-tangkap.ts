// Tangkapan layar setiap halaman NILUJI Server di emulator, untuk daftar periksa PRD 8.4.
// Dipanggil oleh scripts/uji-android-emulator.sh setelah DevTools WebView diteruskan ke port 9222.
// Hanya membuka halaman (tidak mengubah data). Laporan gulir mendatar ditulis ke ringkasan.md.

import { mkdirSync, writeFileSync } from "node:fs";

const KELUAR = process.argv[2] ?? "hasil-uji-android/layar";
mkdirSync(KELUAR, { recursive: true });

const UKURAN = [
	{ nama: "hp-360x800", width: 360, height: 800 },
	{ nama: "hp-412x915", width: 412, height: 915 },
	{ nama: "tablet-800x1280", width: 800, height: 1280 },
	{ nama: "mendatar-1280x800", width: 1280, height: 800 }
];
const HALAMAN = ["/", "/siswa", "/soal", "/ujian", "/pantau", "/hasil", "/pengaturan", "/pengaturan/perangkat", "/panduan", "/tentang"];

const daftar = await (await fetch("http://127.0.0.1:9222/json")).json() as { type: string, url: string, webSocketDebuggerUrl: string }[];
const target = daftar.find((t) => t.type === "page" && !t.url.includes("/cbt")) ?? daftar[0];
if (!target) throw new Error("WebView NILUJI tidak ditemukan di DevTools");

const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((ok, gagal) => {
	ws.onopen = ok;
	ws.onerror = gagal;
});
interface Jawaban { id?: number, result?: { data?: string, result?: { value?: unknown } } }
let nomor = 0;
const menunggu = new Map<number, (v: Jawaban) => void>();
ws.onmessage = (e) => {
	const pesan = JSON.parse(String(e.data)) as Jawaban;
	if (pesan.id && menunggu.has(pesan.id)) {
		menunggu.get(pesan.id)!(pesan);
		menunggu.delete(pesan.id);
	}
};
const kirim = (method: string, params: Record<string, unknown> = {}) =>
	new Promise<Jawaban>((ok) => {
		const id = ++nomor;
		menunggu.set(id, ok);
		ws.send(JSON.stringify({ id, method, params }));
	});
const nilai = async (expression: string) =>
	(await kirim("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result?.result?.value;
const jeda = (ms: number) => new Promise((ok) => setTimeout(ok, ms));

const laporan: string[] = ["| Ukuran | Halaman | Gulir mendatar |", "| --- | --- | --- |"];
let adaMasalah = false;

for (const u of UKURAN) {
	await kirim("Emulation.setDeviceMetricsOverride", { width: u.width, height: u.height, deviceScaleFactor: 1, mobile: u.width < 1024 });
	for (const path of HALAMAN) {
		await nilai(`document.querySelector("#__nuxt").__vue_app__.config.globalProperties.$router.push(${JSON.stringify(path)})`);
		await jeda(2500);
		const lebar = await nilai("[document.documentElement.scrollWidth, window.innerWidth]") as [number, number];
		const meluap = lebar[0] > lebar[1] + 1;
		if (meluap) adaMasalah = true;
		laporan.push(`| ${u.nama} | ${path} | ${meluap ? `**ya** (${lebar[0]} > ${lebar[1]} px)` : "tidak"} |`);
		const gambar = await kirim("Page.captureScreenshot", { format: "png" });
		const file = `${u.nama}${path === "/" ? "-dashboard" : path.replaceAll("/", "-")}.png`;
		if (gambar.result?.data) writeFileSync(`${KELUAR}/${file}`, Buffer.from(gambar.result.data, "base64"));
	}
}
await kirim("Emulation.clearDeviceMetricsOverride");
ws.close();

writeFileSync(`${KELUAR}/ringkasan.md`, `${laporan.join("\n")}\n`);
console.log(laporan.join("\n"));
console.log(adaMasalah ? "PERINGATAN: ada halaman yang bisa digulir mendatar." : "Tidak ada halaman yang bisa digulir mendatar.");

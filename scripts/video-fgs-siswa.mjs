// "HP siswa" untuk video deklarasi layanan latar depan: browser seukuran ponsel membuka portal
// NILUJI Server (lewat adb forward), masuk sebagai siswa contoh, lalu menjawab 3 soal. Direkam.
// Pemakaian: PW=<jalur playwright/index.mjs> node scripts/video-fgs-siswa.mjs <folder-video>
// Setelah menjawab, durasi rekaman yang dipakai ditulis ke <folder>/durasi.txt, lalu halaman tetap
// terbuka (seperti siswa yang masih mengerjakan) sampai file <folder>/selesai dibuat.
import { existsSync, writeFileSync } from "node:fs";

const { chromium } = await import(process.env.PW ?? "playwright");

const folder = process.argv[2] ?? "video-fgs/siswa";
const ukuran = { width: 405, height: 720 };
const jeda = ms => new Promise(r => setTimeout(r, ms));

const browser = await chromium.launch({ channel: "chrome" });
const ctx = await browser.newContext({ viewport: ukuran, isMobile: true, hasTouch: true, recordVideo: { dir: folder, size: ukuran } });
const page = await ctx.newPage();
const mulai = Date.now();
try {
	await page.goto("http://127.0.0.1:18080/cbt");
	await jeda(2500);
	await page.getByPlaceholder("Contoh: 0123456789").pressSequentially("0000000001", { delay: 120 });
	await jeda(800);
	await page.locator("button[type=submit]").click();
	await page.getByPlaceholder("Contoh: MTK6A").waitFor({ timeout: 20000 });
	await jeda(1500);
	await page.getByPlaceholder("Contoh: MTK6A").pressSequentially("CONTOH", { delay: 150 });
	await jeda(800);
	await page.locator("button[type=submit]").click();

	const pilihan = page.locator("div.space-y-2\\.5 > button");
	await pilihan.first().waitFor({ timeout: 20000 });
	await jeda(2500);
	for (let i = 0; i < 3; i++) {
		await pilihan.nth(i % 3).click();
		await jeda(1800);
		await page.getByRole("button", { name: "Soal selanjutnya" }).locator("visible=true").first().click();
		await jeda(1800);
	}
	await jeda(1500);
	writeFileSync(`${folder}/durasi.txt`, ((Date.now() - mulai) / 1000).toFixed(1));
	console.log("Siswa contoh menjawab 3 soal");
	for (let i = 0; i < 240 && !existsSync(`${folder}/selesai`); i++) await jeda(500);
}
finally {
	await ctx.close();
	await browser.close();
}

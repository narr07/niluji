// Membuat gambar pratinjau tautan (Open Graph, 1200x630) untuk situs dokumentasi:
//   docs/public/og-image.png
// Jalankan dari folder docs: bun scripts/og-image.ts

import { join } from "node:path";
import sharp from "sharp";

const OUT = join(import.meta.dirname, "..", "public", "og-image.png");

// Simbol N dari docs/public/brand/niluji-app-icon.svg.
const symbol = `
	<path d="M 36.0 56.0 L 36.0 200.0 A 20 20 0 0 0 76.0 200.0 L 76.0 56.0 A 20 20 0 0 0 36.0 56.0 Z"/>
	<path d="M 38.68 66.0 L 118.68 204.56 A 20 20 0 0 0 153.32 184.56 L 73.32 46.0 A 20 20 0 0 0 38.68 66.0 Z"/>
	<path d="M 172 64 A 20 20 0 1 0 212 64 A 20 20 0 1 0 172 64 Z"/>
	<path d="M 150.14 208.7 L 218.14 140.7 A 20 20 0 0 0 189.86 112.42 L 121.86 180.42 A 20 20 0 0 0 150.14 208.7 Z"/>`;

const font = "Segoe UI, Arial, Helvetica, sans-serif";
const points = ["100% offline lewat WiFi sekolah", "Impor soal Word, PDF, Excel", "Pantau ujian secara langsung"];

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
	<defs>
		<linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
			<stop offset="0" stop-color="#020617"/>
			<stop offset="1" stop-color="#0f172a"/>
		</linearGradient>
		<radialGradient id="glow" cx="0.85" cy="0.1" r="0.7">
			<stop offset="0" stop-color="#10b981" stop-opacity="0.35"/>
			<stop offset="1" stop-color="#10b981" stop-opacity="0"/>
		</radialGradient>
	</defs>
	<rect width="1200" height="630" fill="url(#bg)"/>
	<rect width="1200" height="630" fill="url(#glow)"/>
	<rect x="0" y="0" width="12" height="630" fill="#10b981"/>

	<g transform="translate(80 84)">
		<rect width="132" height="132" rx="30" fill="#10b981"/>
		<g transform="translate(13 13) scale(0.415)" fill="#ffffff">${symbol}</g>
	</g>
	<text x="240" y="178" font-family="${font}" font-size="88" font-weight="800" fill="#ffffff" letter-spacing="2">NILUJI</text>

	<text x="80" y="318" font-family="${font}" font-size="58" font-weight="700" fill="#ffffff">Aplikasi Ujian CBT Offline</text>
	<text x="80" y="388" font-family="${font}" font-size="58" font-weight="700" fill="#34d399">untuk Sekolah</text>

	${points.map((p, i) => `
	<g transform="translate(80 ${452 + i * 46})">
		<circle cx="10" cy="-10" r="7" fill="#10b981"/>
		<text x="32" y="0" font-family="${font}" font-size="30" fill="#cbd5e1">${p}</text>
	</g>`).join("")}

	<text x="1120" y="580" text-anchor="end" font-family="${font}" font-size="28" font-weight="600" fill="#94a3b8">niluji.permadi.dev</text>
	<text x="1120" y="540" text-anchor="end" font-family="${font}" font-size="26" fill="#64748b">Gratis &amp; open source</text>
</svg>`;

await sharp(Buffer.from(svg)).png({ compressionLevel: 9 }).toFile(OUT);
console.log(`Gambar Open Graph dibuat: ${OUT}`);

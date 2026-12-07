import { describe, expect, it } from "bun:test";
import { halamanAdminBoleh } from "../app/utils/portalSiswa";

describe("halaman admin hanya di aplikasi desktop", () => {
	it("mengizinkan asal aplikasi Tauri", () => {
		expect(halamanAdminBoleh("http:", "tauri.localhost")).toBe(true);
		expect(halamanAdminBoleh("https:", "tauri.localhost")).toBe(true);
		expect(halamanAdminBoleh("tauri:", "localhost")).toBe(true);
	});

	it("mengalihkan browser dan APK siswa yang membuka server ujian", () => {
		expect(halamanAdminBoleh("http:", "192.168.1.10")).toBe(false);
		expect(halamanAdminBoleh("http:", "10.0.0.5")).toBe(false);
		expect(halamanAdminBoleh("http:", "localhost")).toBe(false);
		expect(halamanAdminBoleh("http:", "laptop-guru.local")).toBe(false);
	});
});

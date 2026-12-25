import { writeFile } from "node:fs/promises";
import { join } from "node:path";

// Alamat situs untuk URL kanonis, Open Graph, dan sitemap. Bisa diganti lewat NUXT_PUBLIC_SITE_URL.
const siteUrl = (process.env.NUXT_PUBLIC_SITE_URL || "https://niluji.permadi.dev").replace(/\/+$/, "");

export default defineNuxtConfig({
	modules: [
		"@nuxt/eslint",
		"@nuxt/image",
		"@nuxt/ui",
		"@nuxt/content"
	],

	devtools: {
		enabled: false
	},

	app: {
		baseURL: process.env.NUXT_APP_BASE_URL || "/",
		head: {
			title: "NILUJI: Aplikasi Ujian CBT Offline Gratis untuk Sekolah",
			meta: [
				{
					name: "description",
					content: "Aplikasi ujian CBT gratis untuk SD, SMP, dan SMA tanpa internet. Siswa ujian lewat WiFi sekolah, soal diimpor dari Word, PDF, atau Excel, dan nilai langsung keluar."
				},
				{
					name: "author",
					content: "Dinar Permadi Yusup (permadi.dev)"
				}
			]
		}
	},

	css: ["~/assets/css/main.css"],

	content: {
		build: {
			markdown: {
				toc: {
					searchDepth: 2
				}
			}
		},
		experimental: {
			sqliteConnector: "native"
		}
	},

	runtimeConfig: {
		public: {
			siteUrl
		}
	},

	experimental: {
		asyncContext: true
	},

	compatibilityDate: "2026-01-01",

	nitro: {
		prerender: {
			routes: [
				"/",
				"/rilis"
			],
			crawlLinks: true
		}
	},

	// sitemap.xml dibuat dari halaman yang benar-benar di-prerender, jadi selalu sesuai isi situs
	// tanpa modul tambahan. Halaman error dan file data (payload, API konten) tidak dimasukkan.
	// Alamatnya diakhiri "/" karena halaman disimpan sebagai folder/index.html (sama dengan URL kanonis).
	hooks: {
		"nitro:init"(nitro) {
			const pages = new Set<string>();
			nitro.hooks.hook("prerender:route", (route) => {
				if (route.error || !route.fileName?.endsWith(".html")) return;
				if (/^\/(?:200|404)(?:\.html)?$/.test(route.route)) return;
				pages.add(`${route.route.replace(/\/index\.html$|\.html$|\/$/, "")}/`);
			});
			nitro.hooks.hook("prerender:done", async () => {
				const base = (nitro.options.baseURL || "/").replace(/\/+$/, "");
				const urls = [...pages].sort().map(path => `\t<url><loc>${siteUrl}${base}${path}</loc></url>`);
				const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join("\n")}\n</urlset>\n`;
				await writeFile(join(nitro.options.output.publicDir, "sitemap.xml"), xml);
				nitro.logger.success(`sitemap.xml: ${urls.length} halaman`);
			});
		}
	},

	eslint: {
		config: {
			stylistic: {
				indent: "tab",
				quotes: "double",
				semi: true,
				commaDangle: "never",
				braceStyle: "1tbs"
			}
		}
	},

	icon: {
		serverBundle: "local",
		fallbackToApi: false,
		clientBundle: {
			scan: { globInclude: ["app/**/*.vue", "app/**/*.ts", "content/**/*.md", "content/**/*.yml"] },
			sizeLimitKb: 512,
			icons: [
				"lucide:rocket",
				"lucide:graduation-cap",
				"lucide:shield-check",
				"lucide:laptop",
				"lucide:wrench",
				"lucide:bug",
				"lucide:history",
				"lucide:globe",
				"lucide:user",
				"lucide:star",
				"lucide:download",
				"lucide:book-open",
				"lucide:book-open-check",
				"lucide:arrow-right",
				"lucide:wifi-off",
				"lucide:radio",
				"lucide:file-text",
				"lucide:file-spreadsheet",
				"lucide:file-code",
				"lucide:file-warning",
				"lucide:folder-archive",
				"lucide:bar-chart-3",
				"lucide:database-backup",
				"lucide:id-card",
				"lucide:smartphone",
				"lucide:cloud-download",
				"lucide:server",
				"lucide:user-x",
				"lucide:lock",
				"lucide:clock",
				"lucide:monitor",
				"lucide:terminal",
				"lucide:users",
				"lucide:circle-check",
				"lucide:check",
				"lucide:check-circle",
				"lucide:link",
				"lucide:external-link",
				"lucide:chevron-down",
				"simple-icons:github"
			]
		}
	}
});

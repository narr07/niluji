import process from "node:process";

const host = process.env.TAURI_DEV_HOST;

export default defineNuxtConfig({
	modules: [
		"@vueuse/nuxt",
		"@nuxt/ui",
		"nuxt-svgo",
		"reka-ui/nuxt",
		"@nuxt/eslint",
		"nuxt-charts"
	],
	app: {
		head: {
			title: "Niluji",
			charset: "utf-8",
			viewport: "width=device-width, initial-scale=1",
			meta: [
				{ name: "format-detection", content: "no" },
				{ name: "viewport", content: "width=device-width, initial-scale=1, maximum-scale=1" }
			],
			script: [
				{ src: "/compat.js" }
			]
		}
	},
	css: [
		"@/assets/css/main.css"
	],
	svgo: {
		autoImportPath: "@/assets/"
	},
	ssr: false,
	imports: {
		presets: [
			{
				from: "zod",
				imports: [
					"z",
					{
						name: "infer",
						as: "zInfer",
						type: true
					}
				]
			}
		]
	},
	vite: {
		clearScreen: false,
		envPrefix: ["VITE_", "TAURI_"],
		optimizeDeps: {
			include: ["@nuxt/ui > prosemirror-state"]
		},
		server: {
			strictPort: true,
			hmr: host
				? {
					protocol: "ws",
					host,
					port: 3001
				}
				: undefined,
			watch: {
				ignored: ["**/src-tauri/**"]
			}
		}
	},
	devServer: {
		host: host || "0.0.0.0"
	},
	router: {
		options: {
			scrollBehaviorType: "smooth"
		}
	},
	eslint: {
		config: {
			standalone: true
		}
	},
	devtools: {
		enabled: false
	},
	icon: {
		provider: "none",
		fallbackToApi: false,
		clientBundle: {
			scan: true,
			sizeLimitKb: 512,
			// Ikon yang hanya disebut di file .ts (pemindai ikon hanya membaca .vue): tombol pangkat/indeks/
			// simbol di editor soal dan status kehadiran siswa di pantauan ujian.
			icons: ["lucide:superscript", "lucide:subscript", "lucide:sigma", "lucide:eye-off", "lucide:wifi-off", "lucide:log-out"]
		}
	},
	experimental: {
		typedPages: true
	},
	compatibilityDate: "2026-01-01"
});

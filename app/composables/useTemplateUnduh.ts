import type { DropdownMenuItem } from "@nuxt/ui";
import { invoke } from "@tauri-apps/api/core";
import { save as saveDialog } from "@tauri-apps/plugin-dialog";

// Contoh file untuk setiap format yang bisa diimpor. File-nya ada di public/templates dan dibuat
// oleh scripts/generate-*-templates.ts; tests/importTemplates.test.ts memastikan semuanya bisa
// diimpor ulang utuh.

// Ikon hanya ikut bundel offline kalau juga dipakai di file .vue (pemindai ikon tidak membaca .ts).
interface TemplateFile {
	label: string
	file: string
	icon: string
}

interface TemplateGroup {
	title: string
	files: TemplateFile[]
}

export const TEMPLATE_SOAL: TemplateGroup[] = [
	{
		title: "Naskah Word",
		files: [
			{ label: "Contoh naskah soal (.docx)", file: "naskah-soal-word/contoh-naskah-soal.docx", icon: "i-lucide-file-text" },
			{ label: "Contoh kunci jawaban (.docx)", file: "naskah-soal-word/contoh-kunci-jawaban.docx", icon: "i-lucide-key" }
		]
	},
	{
		title: "PDF",
		files: [
			{ label: "Contoh naskah soal (.pdf)", file: "naskah-soal-pdf/contoh-naskah-soal.pdf", icon: "i-lucide-file-scan" },
			{ label: "Contoh kunci jawaban (.pdf)", file: "naskah-soal-pdf/contoh-kunci-jawaban.pdf", icon: "i-lucide-key" }
		]
	},
	{
		title: "Excel / CSV: pilihan ganda",
		files: [
			{ label: "Excel (.xlsx)", file: "soal-template.xlsx", icon: "i-lucide-file-spreadsheet" },
			{ label: "Excel 97-2003 (.xls)", file: "soal-template.xls", icon: "i-lucide-file-spreadsheet" },
			{ label: "CSV (.csv)", file: "soal-template.csv", icon: "i-lucide-file" }
		]
	},
	{
		title: "Excel / CSV: esai",
		files: [
			{ label: "Excel (.xlsx)", file: "soal-template-esai.xlsx", icon: "i-lucide-file-spreadsheet" },
			{ label: "Excel 97-2003 (.xls)", file: "soal-template-esai.xls", icon: "i-lucide-file-spreadsheet" },
			{ label: "CSV (.csv)", file: "soal-template-esai.csv", icon: "i-lucide-file" }
		]
	},
	{
		title: "Markdown",
		files: [
			{ label: "Markdown (.md)", file: "soal-template.md", icon: "i-lucide-file-code" }
		]
	},
	{
		title: "Dengan gambar (ekstrak ZIP dulu)",
		files: [
			{ label: "Excel + folder gambar (.zip)", file: "soal-template-excel-gambar.zip", icon: "i-lucide-images" },
			{ label: "Markdown + folder gambar (.zip)", file: "soal-template-markdown.zip", icon: "i-lucide-images" }
		]
	}
];

export const TEMPLATE_SISWA: TemplateGroup[] = [
	{
		title: "Data siswa",
		files: [
			{ label: "Excel (.xlsx)", file: "siswa-template.xlsx", icon: "i-lucide-file-spreadsheet" },
			{ label: "Excel 97-2003 (.xls)", file: "siswa-template.xls", icon: "i-lucide-file-spreadsheet" },
			{ label: "CSV (.csv)", file: "siswa-template.csv", icon: "i-lucide-file" }
		]
	}
];

export const useTemplateUnduh = () => {
	const toast = useToast();

	// Disimpan lewat dialog "Simpan sebagai" seperti Export, supaya guru tahu letak filenya.
	const unduh = async (file: string) => {
		const name = file.split("/").pop()!;
		const ext = name.split(".").pop()!;
		try {
			const path = await saveDialog({ defaultPath: name, filters: [{ name: ext.toUpperCase(), extensions: [ext] }] });
			if (!path) return;
			const res = await fetch(`/templates/${file}`);
			if (!res.ok) throw new Error(`Template ${name} tidak ditemukan di aplikasi.`);
			const bytes = new Uint8Array(await res.arrayBuffer());
			await invoke("write_file_bytes", { path, bytes: Array.from(bytes) });
			toast.add({
				title: "Template disimpan",
				description: ext === "zip" ? `${path}. Ekstrak dulu ZIP-nya, lalu baca BACA-SAYA.txt.` : path,
				icon: "i-lucide-check",
				color: "success"
			});
		} catch (error) {
			toast.add({ title: "Template gagal disimpan", description: error instanceof Error ? error.message : String(error), icon: "i-lucide-x", color: "error" });
		}
	};

	const menuItems = (groups: TemplateGroup[]): DropdownMenuItem[][] =>
		groups.map((g) => [
			{ type: "label" as const, label: g.title },
			...g.files.map((f) => ({ label: f.label, icon: f.icon, onSelect: () => unduh(f.file) }))
		]);

	return { unduh, menuItems };
};

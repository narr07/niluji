<script lang="ts" setup>
	import { invoke } from "@tauri-apps/api/core";

	interface Subject {
		id: number
		name: string
		code: string | null
	}

	interface QuestionSummary {
		subject: string
		class: string | null
		jenis: string | null
	}

	interface Exam {
		id: number
		subject: string
		class: string | null
		jenis: string | null
		title: string
		duration: number
		scheduledAt: number | null
		windowEnd: number | null
		token: string
		randomizePg: boolean
		randomizeEssay: boolean
		randomizeOptions?: boolean
		requirePin?: boolean
		pgWeight?: number
		nilaiEsai?: { min: number, max: number, awal: number } | null
	}

	const props = defineProps<{
		subjects: Subject[]
		questions: QuestionSummary[]
		editingExam: Exam | null
	}>();

	const emit = defineEmits<{
		cancel: []
		saved: []
	}>();

	const saving = ref(false);
	const formError = ref("");

	const pad = (n: number) => n.toString().padStart(2, "0");
	const dateParts = (timestamp: number) => {
		const d = new Date(timestamp * 1000);
		return {
			date: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
			time: `${pad(d.getHours())}:${pad(d.getMinutes())}`
		};
	};
	const toTimestamp = (date: string, time: string) => Math.floor(new Date(`${date}T${time}`).getTime() / 1000);

	const today = () => {
		const d = new Date();
		return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
	};

	const TOKEN_LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
	const TOKEN_LENGTH = 6;
	const generateToken = () => {
		// 234 adalah kelipatan 26 terbesar di bawah 256, supaya tiap huruf punya peluang yang sama.
		const letters: string[] = [];
		while (letters.length < TOKEN_LENGTH) {
			for (const byte of crypto.getRandomValues(new Uint8Array(TOKEN_LENGTH * 2))) {
				if (byte < 234 && letters.length < TOKEN_LENGTH) letters.push(TOKEN_LETTERS[byte % TOKEN_LETTERS.length]!);
			}
		}
		return letters.join("");
	};

	// Nilai esai bawaan ujian baru: 0 sampai 3, kolom nilai langsung terisi 2.
	const NILAI_ESAI_BAWAAN = { min: 0, max: 3, awal: 2 } as const;

	const emptyForm = () => ({
		subject: undefined as { label: string, value: number } | undefined,
		class: undefined as string | undefined,
		jenis: undefined as string | undefined,
		title: "",
		examDate: today(),
		startTime: "",
		endTime: "",
		duration: 60,
		token: generateToken(),
		randomizePg: true,
		randomizeEssay: true,
		randomizeOptions: true,
		requirePin: false,
		pgWeight: 70,
		// Ujian lama belum punya rentang nilai esai; esainya dinilai sampai skor tiap soal.
		pakaiNilaiEsai: true,
		esaiMin: NILAI_ESAI_BAWAAN.min,
		esaiMax: NILAI_ESAI_BAWAAN.max,
		esaiAwal: NILAI_ESAI_BAWAAN.awal
	});

	const form = reactive(emptyForm());

	const classesWithQuestions = computed(() => [...new Set(props.questions.map((q) => q.class).filter((c): c is string => !!c))].sort());

	const subjectItemsForClass = computed(() => {
		if (!form.class) return [];
		const names = new Set(props.questions.filter((q) => q.class === form.class).map((q) => q.subject));
		return props.subjects.filter((s) => names.has(s.name)).map((s) => ({ label: s.code || s.name, value: s.id }));
	});

	const jenisItemsForClassAndSubject = computed(() => {
		if (!form.class || !form.subject) return [];
		const subjectName = props.subjects.find((s) => s.id === form.subject!.value)?.name;
		return [
			...new Set(
				props.questions
					.filter((q) => q.class === form.class && q.subject === subjectName && q.jenis)
					.map((q) => q.jenis as string)
			)
		];
	});

	const studentsInClass = ref<number | null>(null);
	watch(
		() => form.class,
		async (selectedClass) => {
			studentsInClass.value = null;
			if (!selectedClass) return;
			const target = selectedClass.trim().toLowerCase();
			try {
				const students = await invoke<{ class: string | null }[]>("list_students");
				if (form.class === selectedClass) {
					studentsInClass.value = students.filter((s) => s.class?.trim().toLowerCase() === target).length;
				}
			} catch {
				studentsInClass.value = null;
			}
		},
		{ immediate: true }
	);

	const nilaiEsaiError = computed(() => {
		if (!form.pakaiNilaiEsai) return "";
		const { esaiMin: min, esaiMax: max, esaiAwal: awal } = form;
		if ([min, max, awal].some((v) => v === undefined || v === null || Number.isNaN(v))) return "Isi nilai minimal, maksimal, dan nilai awal esai.";
		if (max <= min) return "Nilai maksimal harus lebih besar dari nilai minimal.";
		if (awal < min || awal > max) return `Nilai awal harus di antara ${min} dan ${max}.`;
		return "";
	});

	// Rentang yang berubah pada ujian yang sudah ada ikut menyesuaikan nilai esai yang sudah diberikan.
	const rentangBerubah = computed(() => {
		const lama = props.editingExam?.nilaiEsai;
		if (!props.editingExam || !form.pakaiNilaiEsai) return false;
		return !lama || lama.min !== form.esaiMin || lama.max !== form.esaiMax;
	});

	const pgWeightDescription = computed(() => {
		const weight = form.pgWeight ?? 0;
		if (weight >= 100) return "Nilai akhir hanya dari PG, esai tidak dihitung.";
		if (weight <= 0) return "Nilai akhir hanya dari esai, PG tidak dihitung.";
		return `Esai ${100 - weight}% bila ada soal esai.`;
	});
	// Nilai akhir tidak disimpan, selalu dihitung dari nilai PG, nilai esai, dan bobot ini.
	const pgWeightHint = computed(() => (props.editingExam
		? `${pgWeightDescription.value} Boleh diubah walau siswa sudah selesai: Nilai Akhir semua siswa langsung dihitung ulang.`
		: pgWeightDescription.value));

	const onJenisSelected = (value: string | undefined) => {
		form.jenis = value;
		if (value) form.title = value;
	};

	watch(
		() => props.editingExam,
		(exam) => {
			formError.value = "";
			if (!exam) {
				Object.assign(form, emptyForm());
				return;
			}
			const subject = props.subjects.find((s) => s.name === exam.subject);
			const { date, time } = exam.scheduledAt ? dateParts(exam.scheduledAt) : { date: "", time: "" };
			const endTime = exam.windowEnd ? dateParts(exam.windowEnd).time : "";
			Object.assign(form, {
				subject: subject ? { label: subject.code || subject.name, value: subject.id } : undefined,
				class: exam.class ?? undefined,
				jenis: exam.jenis ?? undefined,
				title: exam.title,
				examDate: date,
				startTime: time,
				endTime,
				duration: exam.duration,
				token: exam.token,
				randomizePg: exam.randomizePg,
				randomizeEssay: exam.randomizeEssay,
				randomizeOptions: exam.randomizeOptions ?? true,
				requirePin: exam.requirePin ?? false,
				pgWeight: exam.pgWeight ?? 70,
				pakaiNilaiEsai: Boolean(exam.nilaiEsai),
				esaiMin: exam.nilaiEsai?.min ?? NILAI_ESAI_BAWAAN.min,
				esaiMax: exam.nilaiEsai?.max ?? NILAI_ESAI_BAWAAN.max,
				esaiAwal: exam.nilaiEsai?.awal ?? NILAI_ESAI_BAWAAN.awal
			});
		},
		{ immediate: true }
	);

	const submit = async () => {
		formError.value = "";
		if (
			!form.subject
			|| !form.class
			|| !form.title.trim()
			|| !form.token.trim()
			|| !form.examDate
			|| !form.startTime
			|| !form.endTime
		) {
			formError.value = "Kelas, mata pelajaran, jenis soal, tanggal, jam mulai, jam selesai, dan token wajib diisi.";
			return;
		}

		if (nilaiEsaiError.value) {
			formError.value = nilaiEsaiError.value;
			return;
		}

		const scheduledAt = toTimestamp(form.examDate, form.startTime);
		const windowEnd = toTimestamp(form.examDate, form.endTime);
		if (Number.isNaN(scheduledAt) || Number.isNaN(windowEnd)) {
			formError.value = "Tanggal/jam tidak valid.";
			return;
		}
		if (windowEnd <= scheduledAt) {
			formError.value = "Jam selesai harus setelah jam mulai.";
			return;
		}

		saving.value = true;
		try {
			const payload = {
				subjectId: form.subject.value,
				class: form.class,
				jenis: form.jenis ?? null,
				title: form.title,
				duration: form.duration,
				scheduledAt,
				windowEnd,
				token: form.token,
				randomizePg: form.randomizePg,
				randomizeEssay: form.randomizeEssay,
				randomizeOptions: form.randomizeOptions,
				requirePin: form.requirePin,
				pgWeight: form.pgWeight,
				nilaiEsai: form.pakaiNilaiEsai ? { min: form.esaiMin, max: form.esaiMax, awal: form.esaiAwal } : null
			};
			if (props.editingExam) {
				await invoke("update_exam", { id: props.editingExam.id, ...payload });
			} else {
				await invoke("create_exam", payload);
			}
			emit("saved");
		} catch (e) {
			formError.value = e instanceof Error ? e.message : String(e);
		} finally {
			saving.value = false;
		}
	};
</script>

<template>
	<form class="grid gap-3 sm:grid-cols-2" @submit.prevent="submit">
		<UFormField label="Kelas" :description="classesWithQuestions.length ? undefined : 'Belum ada soal di Bank Soal.'">
			<USelectMenu
				v-model="form.class"
				:items="classesWithQuestions"
				placeholder="Pilih kelas"
				class="w-full"
				@update:model-value="form.subject = undefined; form.jenis = undefined" />
		</UFormField>

		<UFormField
			label="Mata Pelajaran"
			:description="form.class && subjectItemsForClass.length === 0 ? 'Belum ada soal untuk kelas ini.' : undefined">
			<USelectMenu
				v-model="form.subject"
				:items="subjectItemsForClass"
				:disabled="!form.class"
				placeholder="Pilih mata pelajaran"
				class="w-full"
				@update:model-value="form.jenis = undefined" />
		</UFormField>

		<UFormField
			label="Jenis Soal"
			class="sm:col-span-2"
			:description="form.subject && jenisItemsForClassAndSubject.length === 0 ? 'Belum ada jenis soal, buat dulu di Bank Soal.' : undefined">
			<USelectMenu
				:model-value="form.jenis"
				:items="jenisItemsForClassAndSubject"
				:disabled="!form.subject"
				placeholder="Pilih jenis soal"
				class="w-full"
				@update:model-value="onJenisSelected" />
		</UFormField>

		<UFormField label="Tanggal Ujian">
			<UInput v-model="form.examDate" type="date" class="w-full" />
		</UFormField>

		<UFormField label="Token Masuk" description="Terisi otomatis, bisa diganti (minimal 4 karakter).">
			<UInput v-model="form.token" placeholder="Contoh: UTS2026" class="w-full font-mono uppercase">
				<template #trailing>
					<UButton
						size="xs"
						variant="ghost"
						color="neutral"
						icon="lucide:refresh-cw"
						title="Acak ulang token"
						@click="form.token = generateToken()" />
				</template>
			</UInput>
		</UFormField>

		<UFormField label="Jam Mulai">
			<UInput v-model="form.startTime" type="time" class="w-full" />
		</UFormField>

		<UFormField label="Jam Selesai">
			<UInput v-model="form.endTime" type="time" class="w-full" />
		</UFormField>

		<UFormField label="Durasi (menit)">
			<UInputNumber v-model="form.duration" :min="1" class="w-full" />
		</UFormField>

		<UFormField label="Bobot Nilai PG (%)" :description="pgWeightHint">
			<UInputNumber
				v-model="form.pgWeight"
				:min="0"
				:max="100"
				class="w-full" />
		</UFormField>

		<div class="sm:col-span-2 rounded-lg border border-default p-3 space-y-3">
			<div class="flex items-start justify-between gap-3">
				<div>
					<p class="text-sm font-medium">
						Nilai Esai
					</p>
					<p class="text-xs text-muted">
						{{ form.pakaiNilaiEsai
							? `Tiap soal esai dinilai ${form.esaiMin} sampai ${form.esaiMax}. Kolom nilai langsung terisi ${form.esaiAwal} untuk jawaban yang diisi siswa.`
							: "Tiap soal esai dinilai sampai skor soalnya di Bank Soal (pengaturan ujian lama)." }}
					</p>
				</div>
				<USwitch
					v-if="editingExam && !editingExam.nilaiEsai"
					v-model="form.pakaiNilaiEsai"
					label="Atur rentang"
					size="sm" />
			</div>
			<div v-if="form.pakaiNilaiEsai" class="grid grid-cols-3 gap-3">
				<UFormField label="Minimal">
					<UInputNumber
						v-model="form.esaiMin"
						:min="0"
						:step="0.5"
						class="w-full" />
				</UFormField>
				<UFormField label="Maksimal">
					<UInputNumber
						v-model="form.esaiMax"
						:min="0"
						:step="0.5"
						class="w-full" />
				</UFormField>
				<UFormField label="Nilai awal">
					<UInputNumber
						v-model="form.esaiAwal"
						:min="0"
						:step="0.5"
						class="w-full" />
				</UFormField>
			</div>
			<p v-if="nilaiEsaiError" class="text-xs text-error">
				{{ nilaiEsaiError }}
			</p>
			<p v-else-if="rentangBerubah" class="text-xs text-warning">
				Nilai esai yang sudah diberikan di luar rentang baru akan disesuaikan ke batas terdekat.
			</p>
		</div>

		<div class="sm:col-span-2 grid grid-cols-2 sm:grid-cols-4 gap-3 rounded-lg border border-default p-3 bg-elevated/40">
			<label class="flex items-center gap-2 cursor-pointer">
				<USwitch v-model="form.randomizePg" size="sm" />
				<span class="text-xs font-medium">Acak Soal PG</span>
			</label>
			<label class="flex items-center gap-2 cursor-pointer">
				<USwitch v-model="form.randomizeOptions" size="sm" />
				<span class="text-xs font-medium">Acak Opsi Jawaban</span>
			</label>
			<label class="flex items-center gap-2 cursor-pointer">
				<USwitch v-model="form.randomizeEssay" size="sm" />
				<span class="text-xs font-medium">Acak Soal Esai</span>
			</label>
			<label class="flex items-center gap-2 cursor-pointer">
				<USwitch v-model="form.requirePin" size="sm" />
				<span class="text-xs font-medium">Wajib PIN Kartu</span>
			</label>
		</div>

		<UAlert
			v-if="studentsInClass === 0"
			color="warning"
			variant="subtle"
			class="sm:col-span-2"
			icon="lucide:triangle-alert"
			:title="`Belum ada siswa terdaftar di Kelas ${form.class}`"
			description="Siswa yang terdaftar di kelas lain tidak bisa masuk ke ujian ini. Periksa data kelas di menu Siswa." />

		<UAlert
			v-if="formError"
			color="error"
			variant="subtle"
			class="sm:col-span-2"
			:title="formError" />

		<div class="sm:col-span-2 flex gap-2 pt-1">
			<UButton type="submit" :loading="saving">
				{{ editingExam ? "Simpan Perubahan" : "Simpan Ujian" }}
			</UButton>
			<UButton variant="soft" color="neutral" @click="emit('cancel')">
				Batal
			</UButton>
		</div>
	</form>
</template>

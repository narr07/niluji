<script lang="ts" setup>
	definePageMeta({
		layout: false,
		hideFromNav: true,
		colorMode: "light"
	});

	interface OptionView { key: string, text: string, image: string | null }
	interface QuestionView { id: number, questionText: string, questionType: string, image: string | null, options: OptionView[] }
	interface JoinResponse {
		sessionId: number
		sessionToken: string
		examTitle: string
		subjectName: string
		jenis: string | null
		durationSeconds: number
		startedAt: number
		remainingSeconds: number
		deviceToken: string
		pgSubmittedAt: number | null
		submittedAt: number | null
		questions: QuestionView[]
		answers: Record<number, string>
		doubtful: Record<number, boolean>
	}
	interface AnswerResponse {
		remainingSeconds: number
	}

	const REQUEST_TIMEOUT_MS = 10_000;
	const ESSAY_SAVE_DELAY_MS = 600;
	const SUBMIT_RETRY_MS = 3000;
	// Lebih pendek dari masa tenggang 60 detik di server, supaya jawaban terakhir masih diterima.
	const FLUSH_TIMEOUT_MS = 40_000;

	const route = useRoute();
	const stage = ref<"login" | "token" | "exam" | "pg-checkpoint" | "done">("login");

	const nisn = ref("");
	const name = ref("");
	const token = ref("");
	const pin = ref("");
	// Kolom PIN baru muncul setelah server menjawab bahwa ujian ini wajib PIN.
	const pinRequired = ref(false);
	const loading = ref(false);
	const submitting = ref(false);
	const error = ref("");

	const sessionId = ref(0);
	const sessionToken = ref("");
	const presenceToken = ref("");
	const finishMessage = ref("");
	const finishError = ref("");
	const examTitle = ref("");
	// Judul layar awal: jenis ujian hari ini dari server (kosong bila tidak ada atau beragam).
	const jenisUjian = ref("");
	// Judul di atas soal: nama mata pelajaran ujian yang sedang dikerjakan.
	const subjectName = ref("");
	const questions = ref<QuestionView[]>([]);
	const answers = ref<Record<number, string>>({});
	const doubtful = ref<Record<number, boolean>>({});
	const remaining = ref(0);
	const pgSubmittedAt = ref<number | null>(null);

	const fontScale = ref<"sm" | "base" | "lg">("base");
	const fontScaleClass = computed(() => {
		if (fontScale.value === "sm") return "text-sm";
		if (fontScale.value === "lg") return "text-lg leading-relaxed";
		return "text-base";
	});

	const saveStatus = ref<Record<number, AnswerSaveStatus>>({});
	const rejectedSaves = ref(new Map<number, string>());
	const hasPendingSaves = computed(() => Object.values(saveStatus.value).some((s) => s === "saving" || s === "error"));
	const hasErrorSaves = computed(() => Object.values(saveStatus.value).some((s) => s === "error"));
	const rejectedMessages = computed(() => [...new Set(rejectedSaves.value.values())]);

	const pgQuestions = computed(() => questions.value.filter((q) => q.questionType !== "essay"));
	const essayQuestions = computed(() => questions.value.filter((q) => q.questionType === "essay"));
	const hasEssay = computed(() => essayQuestions.value.length > 0);
	const currentQuestions = computed(() => (pgSubmittedAt.value ? essayQuestions.value : pgQuestions.value));

	const viewMode = ref<"satu" | "scroll">("satu");
	const mobileNavOpen = ref(false);
	const currentIndex = ref(0);
	const currentQuestion = computed(() => currentQuestions.value[currentIndex.value]);
	const isAnswered = (q: QuestionView) => {
		const a = answers.value[q.id];
		return typeof a === "string" && a.trim().length > 0;
	};
	const isDoubtful = (q: QuestionView) => Boolean(doubtful.value[q.id]);

	const goPrev = () => {
		if (currentIndex.value > 0) currentIndex.value--;
	};
	const goNext = () => {
		if (currentIndex.value < currentQuestions.value.length - 1) currentIndex.value++;
	};
	watch(currentQuestions, () => {
		currentIndex.value = 0;
	});

	const confirmOpen = ref(false);
	const confirmFinish = () => {
		confirmOpen.value = false;
		if (!pgSubmittedAt.value && hasEssay.value) doSubmitPg();
		else doSubmit();
	};

	let timer: ReturnType<typeof setInterval>;
	let finishing = false;
	let timeIsUp = false;

	const formatTime = (secs: number) => {
		const m = Math.max(0, Math.floor(secs / 60));
		const s = Math.max(0, secs % 60);
		return `${m}:${s.toString().padStart(2, "0")}`;
	};

	const getOrCreateDeviceToken = () => {
		if (typeof window === "undefined") return "";
		const key = "niluji-device-token";
		let existing = window.localStorage.getItem(key);
		if (!existing) {
			const bytes = window.crypto.getRandomValues(new Uint8Array(16));
			existing = `dev-${Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("")}`;
			window.localStorage.setItem(key, existing);
		}
		return existing;
	};

	// Disimpan per tab browser (hilang saat tab ditutup) supaya siswa yang me-refresh halaman
	// langsung kembali ke ujiannya. Jawaban sendiri selalu tersimpan di komputer pengawas.
	const RESUME_KEY = "niluji-cbt-sesi";
	interface ResumeState { nisn: string, name: string, presenceToken: string, token?: string, sessionToken?: string }

	const readResume = (): ResumeState | null => {
		try {
			const raw = window.sessionStorage.getItem(RESUME_KEY);
			const data = raw ? JSON.parse(raw) as Partial<ResumeState> : null;
			return data && typeof data.nisn === "string" && data.nisn ? data as ResumeState : null;
		} catch {
			return null;
		}
	};

	const writeResume = (extra: Pick<ResumeState, "token" | "sessionToken"> = {}) => {
		try {
			const data: ResumeState = { nisn: nisn.value.trim(), name: name.value, presenceToken: presenceToken.value, ...extra };
			window.sessionStorage.setItem(RESUME_KEY, JSON.stringify(data));
		} catch {
			// Penyimpanan browser penuh atau diblokir: siswa cukup masuk ulang seperti biasa.
		}
	};

	const clearResume = () => {
		try {
			window.sessionStorage.removeItem(RESUME_KEY);
		} catch {
			// Abaikan, lihat writeResume.
		}
	};

	const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

	const postJson = async (path: string, body: unknown) => {
		const controller = new AbortController();
		const timeout = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);
		try {
			return await fetch(path, {
				method: "POST",
				headers: { "Content-Type": "application/json" },
				body: JSON.stringify(body),
				signal: controller.signal
			});
		} finally {
			clearTimeout(timeout);
		}
	};

	// Gagal memuat cukup memakai judul umum, jadi kesalahan di sini tidak ditampilkan.
	const loadInfo = async () => {
		const controller = new AbortController();
		const timeout = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);
		try {
			const res = await fetch("/api/info", { signal: controller.signal });
			if (!res.ok) return;
			const data = await res.json() as { jenis: string | null };
			jenisUjian.value = data.jenis?.trim() ?? "";
		} catch {
			// Server lama tanpa /api/info atau jaringan terputus.
		} finally {
			clearTimeout(timeout);
		}
	};

	const isRetryableStatus = (status: number) => status >= 500 || status === 408 || status === 429;

	const sendAnswer = async (questionId: number, draft: AnswerDraft): Promise<AnswerSendResult> => {
		const res = await postJson("/api/exam/answer", {
			sessionId: sessionId.value,
			sessionToken: sessionToken.value,
			questionId,
			optionKey: draft.value,
			isDoubtful: draft.doubtful
		});
		if (res.ok) {
			const data = (await res.json().catch(() => null)) as AnswerResponse | null;
			if (data && typeof data.remainingSeconds === "number") remaining.value = data.remainingSeconds;
			return { status: "saved" };
		}
		if (isRetryableStatus(res.status)) return { status: "retry" };
		return { status: "rejected", message: await res.text() };
	};

	const answerQueue = new AnswerSaveQueue(sendAnswer, (questionId, status, message) => {
		saveStatus.value[questionId] = status;
		if (status === "rejected") rejectedSaves.value.set(questionId, message ?? "Jawaban ditolak server.");
		else rejectedSaves.value.delete(questionId);
	});

	const doLogin = async () => {
		loading.value = true;
		error.value = "";
		try {
			const res = await postJson("/api/login", { nisn: nisn.value.trim() });
			if (res.status === 429) throw new Error(await res.text());
			if (!res.ok) throw new Error("NISN tidak terdaftar. Periksa lagi angkanya atau tanyakan ke pengawas.");
			const data = await res.json() as { name: string, presenceToken: string };
			name.value = data.name;
			presenceToken.value = data.presenceToken;
			writeResume();
			stage.value = "token";
		} catch (e) {
			error.value = e instanceof Error ? e.message : "Gagal masuk";
		} finally {
			loading.value = false;
		}
	};

	// Terus mencoba selama gangguannya sementara, karena server menerima pengumpulan berulang.
	const postUntilAccepted = async (path: string) => {
		for (;;) {
			try {
				const res = await postJson(path, { sessionId: sessionId.value, sessionToken: sessionToken.value });
				if (res.ok) return true;
				if (!isRetryableStatus(res.status)) {
					finishError.value = await res.text();
					return false;
				}
			} catch {
				// Gangguan jaringan, dicoba lagi di bawah.
			}
			finishMessage.value = "Koneksi terganggu, mencoba mengirim lagi...";
			await wait(SUBMIT_RETRY_MS);
		}
	};

	const doSubmit = async () => {
		if (finishing || (stage.value !== "exam" && stage.value !== "pg-checkpoint")) return;
		finishing = true;
		clearInterval(timer);
		submitting.value = true;
		finishError.value = "";
		finishMessage.value = "Menyimpan jawaban terakhir...";
		try {
			await answerQueue.flush(FLUSH_TIMEOUT_MS);
			finishMessage.value = "Mengumpulkan ujian...";
			if (await postUntilAccepted("/api/exam/submit")) {
				answerQueue.reset();
				stage.value = "done";
			}
		} finally {
			finishing = false;
			submitting.value = false;
			finishMessage.value = "";
		}
	};

	const doSubmitPg = async () => {
		if (finishing || stage.value !== "exam") return;
		finishing = true;
		submitting.value = true;
		finishError.value = "";
		finishMessage.value = "Menyimpan jawaban Pilihan Ganda...";
		try {
			if (!await answerQueue.flush(FLUSH_TIMEOUT_MS)) {
				finishError.value = "Masih ada jawaban yang belum tersimpan. Periksa koneksi WiFi lalu coba lagi.";
				return;
			}
			finishMessage.value = "Mengunci jawaban Pilihan Ganda...";
			if (await postUntilAccepted("/api/exam/submit-pg")) {
				pgSubmittedAt.value = Math.floor(Date.now() / 1000);
				stage.value = "pg-checkpoint";
			}
		} finally {
			finishing = false;
			submitting.value = false;
			finishMessage.value = "";
			if (timeIsUp) void doSubmit();
		}
	};

	const continueToEssay = () => {
		stage.value = "exam";
	};

	const backToToken = () => {
		clearInterval(timer);
		answerQueue.reset();
		finishError.value = "";
		writeResume();
		stage.value = "token";
	};

	const changeStudent = () => {
		clearResume();
		pin.value = "";
		pinRequired.value = false;
		error.value = "";
		stage.value = "login";
	};

	// Token lain berarti ujian lain, yang belum tentu wajib PIN.
	watch(token, () => {
		pinRequired.value = false;
		pin.value = "";
	});

	// resumeToken: token sesi yang tersimpan sebelum halaman di-refresh.
	const doJoin = async (resumeToken?: string) => {
		loading.value = true;
		error.value = "";
		try {
			const deviceToken = getOrCreateDeviceToken();
			const res = await postJson("/api/exam/join", {
				token: token.value,
				nisn: nisn.value.trim(),
				pin: pin.value.trim() || undefined,
				deviceToken,
				sessionToken: resumeToken || undefined
			});
			if (res.status === 428) {
				pinRequired.value = true;
				return;
			}
			if (!res.ok) throw new Error(await res.text());
			const data = await res.json() as JoinResponse;

			if (data.deviceToken && typeof window !== "undefined") {
				window.localStorage.setItem("niluji-device-token", data.deviceToken);
			}

			answerQueue.reset();
			saveStatus.value = {};
			rejectedSaves.value.clear();
			finishError.value = "";
			timeIsUp = false;

			sessionId.value = data.sessionId;
			sessionToken.value = data.sessionToken;
			examTitle.value = data.examTitle;
			subjectName.value = data.subjectName || data.examTitle;
			if (data.jenis) jenisUjian.value = data.jenis;
			questions.value = data.questions;
			pgSubmittedAt.value = data.pgSubmittedAt;
			answers.value = { ...data.answers };
			doubtful.value = { ...(data.doubtful ?? {}) };

			if (data.submittedAt) {
				writeResume({ token: token.value });
				stage.value = "done";
				return;
			}

			writeResume({ token: token.value, sessionToken: data.sessionToken });
			remaining.value = data.remainingSeconds;
			stage.value = "exam";

			clearInterval(timer);
			timer = setInterval(() => {
				remaining.value -= 1;
				if (remaining.value <= 0) {
					timeIsUp = true;
					clearInterval(timer);
					void doSubmit();
				}
			}, 1000);
		} catch (e) {
			error.value = e instanceof Error ? e.message : "Gagal masuk ujian";
		} finally {
			loading.value = false;
		}
	};

	const setAnswer = (questionId: number, optionKey: string) => {
		answers.value[questionId] = optionKey;
		const isEssay = questions.value.find((q) => q.id === questionId)?.questionType === "essay";
		answerQueue.set(
			questionId,
			{ value: optionKey, doubtful: Boolean(doubtful.value[questionId]) },
			isEssay ? ESSAY_SAVE_DELAY_MS : 0
		);
	};

	const toggleDoubtful = (questionId: number) => {
		const next = !doubtful.value[questionId];
		doubtful.value[questionId] = next;
		answerQueue.set(questionId, { value: answers.value[questionId] ?? "", doubtful: next });
	};

	const optionDisplayLetter = (idx: number) => String.fromCharCode(65 + idx);

	const doLogout = async () => {
		await postJson("/api/logout", { nisn: nisn.value, presenceToken: presenceToken.value }).catch(() => null);
		clearResume();
		answerQueue.reset();
		nisn.value = "";
		name.value = "";
		token.value = "";
		pin.value = "";
		pinRequired.value = false;
		sessionId.value = 0;
		sessionToken.value = "";
		presenceToken.value = "";
		questions.value = [];
		pgSubmittedAt.value = null;
		answers.value = {};
		doubtful.value = {};
		saveStatus.value = {};
		rejectedSaves.value.clear();
		stage.value = "login";
	};

	const onKeydown = (ev: KeyboardEvent) => {
		if (stage.value !== "exam" || viewMode.value !== "satu" || !currentQuestion.value) return;
		if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
		const target = ev.target as HTMLElement | null;
		if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)) {
			return;
		}
		if (ev.key === "ArrowLeft") {
			ev.preventDefault();
			goPrev();
		} else if (ev.key === "ArrowRight") {
			ev.preventDefault();
			goNext();
		} else if (ev.key.toLowerCase() === "r") {
			ev.preventDefault();
			toggleDoubtful(currentQuestion.value.id);
		} else if (currentQuestion.value.questionType !== "essay") {
			const idx = ev.key.toUpperCase().charCodeAt(0) - 65;
			if (ev.key.length === 1 && idx >= 0 && idx < currentQuestion.value.options.length) {
				ev.preventDefault();
				const opt = currentQuestion.value.options[idx];
				if (opt) setAnswer(currentQuestion.value.id, opt.key);
			}
		}
	};

	// ---------- Pemantauan halaman ujian ----------
	// Pengawas melihat siswa yang meninggalkan halaman ujian (pindah tab/aplikasi, layar dikunci,
	// klik jendela lain) dan perangkat yang terputus. Hanya dicatat, siswa tidak dikunci.
	const HEARTBEAT_MS = 15_000;
	// Hilang fokus sesaat (mis. menyentuh bilah alamat atau notifikasi) tidak dihitung keluar.
	const BLUR_GRACE_MS = 2_000;
	let heartbeat: ReturnType<typeof setInterval> | undefined;
	let blurTimer: ReturnType<typeof setTimeout> | undefined;
	let reportedAway = false;

	const presenceActive = () => sessionId.value > 0 && (stage.value === "exam" || stage.value === "pg-checkpoint");
	const isAway = () => document.visibilityState === "hidden" || !document.hasFocus();

	const sendPresence = (event: "keluar" | "kembali" | "aktif") => {
		if (!presenceActive()) return;
		// keepalive supaya laporan tetap terkirim walau tab sedang ditutup.
		fetch("/api/exam/presence", {
			method: "POST",
			headers: { "Content-Type": "application/json" },
			// soalId: soal yang sedang dibuka, supaya pengawas bisa memantau dari aplikasi.
			body: JSON.stringify({ sessionId: sessionId.value, sessionToken: sessionToken.value, event, soalId: currentQuestion.value?.id }),
			keepalive: true
		}).catch(() => {
			// Jaringan putus: sinyal yang berhenti sudah cukup menandai perangkat terputus.
		});
	};

	const reportAway = () => {
		if (reportedAway || !presenceActive()) return;
		reportedAway = true;
		sendPresence("keluar");
	};

	const onPresenceChange = () => {
		if (!presenceActive()) return;
		clearTimeout(blurTimer);
		if (!isAway()) {
			if (reportedAway) {
				reportedAway = false;
				sendPresence("kembali");
			}
			return;
		}
		// Halaman tersembunyi langsung dilaporkan, karena di HP JavaScript bisa dibekukan sesudahnya.
		if (document.visibilityState === "hidden") reportAway();
		else blurTimer = setTimeout(() => isAway() && reportAway(), BLUR_GRACE_MS);
	};

	watch(stage, () => {
		clearInterval(heartbeat);
		if (!presenceActive()) return;
		reportedAway = false;
		sendPresence("aktif");
		heartbeat = setInterval(() => !isAway() && sendPresence("aktif"), HEARTBEAT_MS);
	});

	// Pindah soal langsung dilaporkan (sedikit ditunda supaya klik cepat tidak mengirim banyak laporan).
	let pindahSoalTimer: ReturnType<typeof setTimeout> | undefined;
	watch(() => currentQuestion.value?.id, () => {
		clearTimeout(pindahSoalTimer);
		pindahSoalTimer = setTimeout(() => !isAway() && sendPresence("aktif"), 700);
	});

	const presenceEvents = ["blur", "focus"] as const;

	onMounted(() => {
		const qToken = route.query.token;
		if (typeof qToken === "string" && qToken.trim()) {
			token.value = qToken.trim().toUpperCase();
		}
		void loadInfo();
		window.addEventListener("keydown", onKeydown);
		for (const name of presenceEvents) window.addEventListener(name, onPresenceChange);
		document.addEventListener("visibilitychange", onPresenceChange);
		window.addEventListener("pagehide", reportAway);

		const saved = readResume();
		if (saved) {
			nisn.value = saved.nisn;
			name.value = saved.name;
			presenceToken.value = saved.presenceToken;
			if (saved.token && !token.value) token.value = saved.token;
			stage.value = "token";
			// Kembali ke ujian yang sedang dikerjakan. Bila gagal (mis. ujian sudah ditutup),
			// siswa tetap di layar token dengan pesan kesalahannya.
			if (saved.sessionToken && saved.token === token.value) void doJoin(saved.sessionToken);
		}
	});

	onUnmounted(() => {
		clearInterval(timer);
		clearInterval(heartbeat);
		clearTimeout(blurTimer);
		answerQueue.reset();
		if (typeof window !== "undefined") {
			window.removeEventListener("keydown", onKeydown);
			clearTimeout(pindahSoalTimer);
			for (const name of presenceEvents) window.removeEventListener(name, onPresenceChange);
			document.removeEventListener("visibilitychange", onPresenceChange);
			window.removeEventListener("pagehide", reportAway);
		}
	});
</script>

<template>
	<div
		class="min-h-screen p-4 md:p-6 pb-24 md:pb-8 bg-elevated/40 text-default"
		:class="stage === 'exam' ? 'flex items-start justify-center' : 'flex items-center justify-center'">
		<!-- Login -->
		<UCard v-if="stage === 'login'" class="w-full max-w-md shadow-lg border border-default">
			<template #header>
				<div class="text-center space-y-1">
					<div class="inline-flex items-center justify-center size-11 rounded-xl bg-primary/10 text-primary mb-1">
						<UIcon name="lucide:graduation-cap" class="size-6" />
					</div>
					<template v-if="jenisUjian">
						<p class="text-xs text-muted uppercase tracking-wider">
							Portal Ujian Siswa
						</p>
						<h1 class="text-xl font-bold text-highlighted text-balance break-words">
							{{ jenisUjian }}
						</h1>
					</template>
					<h1 v-else class="text-xl font-bold text-highlighted">
						Portal Ujian Siswa
					</h1>
					<p class="text-xs text-muted">
						Masukkan NISN yang tertera di kartu peserta
					</p>
				</div>
			</template>

			<form class="space-y-4" @submit.prevent="doLogin">
				<UFormField label="NISN" required>
					<UInput
						v-model="nisn"
						size="xl"
						color="primary"
						placeholder="Contoh: 0123456789"
						inputmode="numeric"
						autocomplete="off"
						autofocus
						class="w-full font-mono tracking-wider" />
				</UFormField>

				<UButton
					type="submit"
					block
					size="xl"
					color="primary"
					variant="solid"
					class="font-semibold min-h-11"
					:loading="loading">
					Lanjutkan
				</UButton>
			</form>

			<UAlert
				v-if="error"
				color="error"
				variant="subtle"
				icon="lucide:alert-circle"
				class="mt-4"
				:title="error" />
		</UCard>

		<!-- Token & PIN entry -->
		<UCard v-else-if="stage === 'token'" class="w-full max-w-md shadow-lg border border-default">
			<template #header>
				<div class="flex items-center justify-between gap-2">
					<div>
						<p class="text-xs text-muted uppercase tracking-wider">
							Pastikan ini namamu
						</p>
						<h1 class="text-lg font-bold text-highlighted">
							{{ name }}
						</h1>
						<p class="text-xs text-muted font-mono">
							NISN {{ nisn }}
						</p>
					</div>
					<UButton
						size="xs"
						variant="ghost"
						color="neutral"
						icon="lucide:arrow-left"
						@click="changeStudent">
						Bukan saya
					</UButton>
				</div>
			</template>

			<form class="space-y-4" @submit.prevent="doJoin()">
				<UFormField label="Token Ujian" required description="Diumumkan oleh pengawas di ruang ujian.">
					<UInput
						v-model="token"
						size="xl"
						color="primary"
						placeholder="Contoh: MTK6A"
						autocomplete="off"
						autofocus
						class="w-full font-mono uppercase" />
				</UFormField>

				<UFormField
					v-if="pinRequired"
					label="PIN Kartu Peserta"
					required
					description="Ujian ini wajib PIN. Isi 6 digit PIN yang tertera di kartu pesertamu.">
					<UInput
						v-model="pin"
						size="xl"
						color="primary"
						placeholder="6 digit PIN"
						maxlength="6"
						inputmode="numeric"
						autocomplete="off"
						autofocus
						class="w-full font-mono tracking-widest" />
				</UFormField>

				<UButton
					type="submit"
					block
					size="xl"
					color="primary"
					variant="solid"
					icon="lucide:play"
					class="font-semibold min-h-11"
					:loading="loading">
					Mulai Kerjakan Ujian
				</UButton>
			</form>

			<UAlert
				v-if="error"
				color="error"
				variant="subtle"
				icon="lucide:alert-circle"
				class="mt-4"
				:title="error" />
		</UCard>

		<!-- PG -> Esai checkpoint -->
		<UCard v-else-if="stage === 'pg-checkpoint'" class="w-full max-w-md text-center shadow-lg border border-default">
			<template #header>
				<div class="space-y-1">
					<UIcon name="lucide:check-circle-2" class="size-8 text-success mx-auto" />
					<h1 class="text-xl font-bold text-highlighted">
						Sesi Pilihan Ganda Selesai
					</h1>
				</div>
			</template>

			<p class="text-muted mb-6 text-sm leading-relaxed">
				Jawaban Pilihan Ganda kamu sudah dikunci dan tersimpan di server. Waktu ujian tetap berjalan, silakan lanjutkan ke sesi Esai sekarang.
			</p>

			<UAlert
				v-if="finishMessage"
				color="info"
				variant="subtle"
				:title="finishMessage"
				class="mb-4 text-left" />
			<UAlert
				v-if="finishError"
				color="error"
				variant="subtle"
				title="Pengumpulan belum berhasil"
				:description="finishError"
				:actions="[{ label: 'Masuk Ulang', color: 'error', variant: 'soft', onClick: backToToken }]"
				class="mb-4 text-left" />

			<UButton
				block
				size="xl"
				icon="lucide:arrow-right"
				class="min-h-11"
				@click="continueToEssay">
				Lanjut ke Sesi Esai
			</UButton>
		</UCard>

		<!-- Exam -->
		<div v-else-if="stage === 'exam'" class="w-full max-w-5xl space-y-4">
			<!-- Kepala ujian dibuat ringkas supaya siswa fokus ke soal: mapel, nama, status simpan
			     (ikon saja bila aman), dan waktu. Ukuran teks dan cara tampil soal ada di tombol pengaturan. -->
			<UCard class="sticky top-2 z-20 shadow-sm border border-default" :ui="{ body: 'p-3 sm:p-4' }">
				<div class="flex items-center justify-between gap-3">
					<div class="min-w-0">
						<h1 class="font-bold text-highlighted truncate" :title="examTitle">
							{{ subjectName || examTitle }}
						</h1>
						<p class="flex items-center gap-1.5 mt-0.5 text-xs text-muted min-w-0">
							<span class="truncate">{{ name }}</span>
							<span
								v-if="hasErrorSaves"
								class="inline-flex items-center gap-1 text-error font-medium shrink-0">
								<UIcon name="lucide:wifi-off" class="size-3.5" />
								Mencoba simpan ulang...
							</span>
							<span
								v-else-if="hasPendingSaves"
								class="inline-flex items-center gap-1 text-warning shrink-0">
								<UIcon name="lucide:loader-circle" class="size-3.5 animate-spin" />
								Menyimpan...
							</span>
							<UIcon
								v-else
								name="lucide:check-circle-2"
								class="size-3.5 text-success shrink-0"
								title="Semua jawaban tersimpan"
								aria-label="Semua jawaban tersimpan" />
						</p>
					</div>

					<div class="flex items-center gap-1.5 shrink-0">
						<UBadge
							:color="remaining <= 300 ? 'error' : 'primary'"
							size="lg"
							variant="subtle"
							class="font-mono text-sm px-3 py-1.5">
							<UIcon name="lucide:timer" class="size-4 mr-1" />
							{{ formatTime(remaining) }}
						</UBadge>
						<UPopover :content="{ align: 'end' }">
							<UButton
								icon="i-lucide-settings"
								color="neutral"
								variant="ghost"
								class="min-h-9"
								aria-label="Pengaturan tampilan" />
							<template #content>
								<div class="p-3 space-y-3 w-60 text-sm">
									<div class="space-y-1.5">
										<p class="text-xs font-medium text-muted">
											Ukuran teks
										</p>
										<UFieldGroup class="w-full">
											<UButton
												v-for="u in ([['sm', 'Kecil'], ['base', 'Normal'], ['lg', 'Besar']] as const)"
												:key="u[0]"
												:variant="fontScale === u[0] ? 'solid' : 'outline'"
												color="neutral"
												size="sm"
												class="flex-1 justify-center"
												@click="fontScale = u[0]">
												{{ u[1] }}
											</UButton>
										</UFieldGroup>
									</div>
									<div class="space-y-1.5">
										<p class="text-xs font-medium text-muted">
											Tampilan soal
										</p>
										<UFieldGroup class="w-full">
											<UButton
												:variant="viewMode === 'satu' ? 'solid' : 'outline'"
												color="neutral"
												size="sm"
												class="flex-1 justify-center"
												@click="viewMode = 'satu'">
												Satu per satu
											</UButton>
											<UButton
												:variant="viewMode === 'scroll' ? 'solid' : 'outline'"
												color="neutral"
												size="sm"
												class="flex-1 justify-center"
												@click="viewMode = 'scroll'">
												Semua
											</UButton>
										</UFieldGroup>
									</div>
									<p class="hidden md:block text-xs text-muted border-t border-default pt-2">
										Pintasan papan ketik: A-D pilih jawaban, R ragu-ragu, panah kiri/kanan pindah soal.
									</p>
								</div>
							</template>
						</UPopover>
					</div>
				</div>
			</UCard>

			<!-- Mode: satu soal + navigator -->
			<div v-if="viewMode === 'satu' && currentQuestion" class="flex flex-col lg:flex-row gap-4 items-start">
				<UCard class="flex-1 w-full border border-default">
					<template #header>
						<div class="flex items-center justify-between gap-2">
							<div class="flex items-center gap-2">
								<UBadge color="primary" variant="subtle" size="md">
									{{ pgSubmittedAt ? "Esai" : "Soal" }} {{ currentIndex + 1 }} / {{ currentQuestions.length }}
								</UBadge>
								<UBadge
									v-if="isDoubtful(currentQuestion)"
									color="warning"
									variant="subtle"
									size="md">
									<UIcon name="lucide:flag" class="size-3.5 mr-1" />
									Ragu-ragu
								</UBadge>
							</div>
						</div>
					</template>

					<div :class="fontScaleClass" class="space-y-4">
						<div
							class="font-medium text-highlighted leading-relaxed"
							v-html="renderSoalMarkdown(currentQuestion.questionText, currentQuestion.image ? `/${currentQuestion.image}` : undefined)" />

						<img
							v-if="currentQuestion.image && !hasSoalImagePlaceholder(currentQuestion.questionText)"
							:src="`/${currentQuestion.image}`"
							class="max-w-full max-h-80 rounded-lg border border-default object-contain"
							alt="Gambar soal">

						<div v-if="currentQuestion.questionType === 'essay'">
							<UTextarea
								:model-value="answers[currentQuestion.id] ?? ''"
								:rows="6"
								placeholder="Tulis jawaban uraianmu di sini..."
								class="w-full"
								@update:model-value="(v: string) => setAnswer(currentQuestion!.id, v)" />
						</div>
						<div v-else class="space-y-2.5">
							<button
								v-for="(opt, idx) in currentQuestion.options"
								:key="opt.key"
								type="button"
								class="w-full text-left flex items-start gap-3.5 p-3.5 rounded-lg border transition-colors min-h-12 cursor-pointer"
								:class="answers[currentQuestion.id] === opt.key
									? 'border-primary bg-primary/10 text-highlighted ring-1 ring-primary'
									: 'border-default hover:bg-elevated/70 text-default'"
								@click="setAnswer(currentQuestion!.id, opt.key)">
								<span
									class="inline-flex items-center justify-center size-7 rounded-md text-sm font-bold shrink-0 mt-0.5 transition-colors"
									:class="answers[currentQuestion.id] === opt.key
										? 'bg-primary text-white'
										: 'bg-elevated text-default border border-default'">
									{{ optionDisplayLetter(idx) }}
								</span>
								<div class="flex-1 min-w-0 space-y-2">
									<div v-if="opt.text" class="leading-relaxed break-words">
										{{ opt.text }}
									</div>
									<img
										v-if="opt.image"
										:src="`/${opt.image}`"
										class="max-h-36 rounded-md border border-default object-contain"
										alt="Gambar pilihan">
								</div>
							</button>
						</div>
					</div>

					<!-- Desktop bottom navigation inside card -->
					<div class="hidden md:flex items-center justify-between gap-3 mt-6 pt-4 border-t border-default">
						<UButton
							variant="soft"
							color="neutral"
							icon="lucide:chevron-left"
							class="min-h-11"
							:disabled="currentIndex === 0"
							@click="goPrev">
							Sebelumnya
						</UButton>

						<UButton
							:variant="isDoubtful(currentQuestion) ? 'solid' : 'soft'"
							color="warning"
							icon="lucide:flag"
							class="min-h-11"
							@click="toggleDoubtful(currentQuestion.id)">
							{{ isDoubtful(currentQuestion) ? "Ditandai Ragu-ragu" : "Tandai Ragu-ragu" }}
						</UButton>

						<UButton
							v-if="currentIndex < currentQuestions.length - 1"
							trailing-icon="lucide:chevron-right"
							class="min-h-11"
							@click="goNext">
							Selanjutnya
						</UButton>
						<UButton
							v-else
							color="success"
							icon="lucide:check-circle"
							class="min-h-11"
							:disabled="hasPendingSaves"
							@click="confirmOpen = true">
							{{ !pgSubmittedAt && hasEssay ? "Selesai Sesi PG" : "Selesai & Kumpulkan" }}
						</UButton>
					</div>
				</UCard>

				<!-- Daftar nomor: di layar lebar di samping soal. Di HP disembunyikan karena tombol nomor
				     di bilah bawah sudah membukanya, supaya layar HP hanya berisi soal. -->
				<UCard class="hidden md:block w-full lg:w-64 shrink-0 border border-default">
					<template #header>
						<div class="flex items-center justify-between">
							<span class="text-sm font-semibold text-highlighted">Daftar Nomor Soal</span>
							<span class="text-xs text-muted">
								{{ currentQuestions.filter(isAnswered).length }}/{{ currentQuestions.length }}
							</span>
						</div>
					</template>
					<div class="grid grid-cols-6 lg:grid-cols-5 gap-2 max-h-64 lg:max-h-[55vh] overflow-y-auto pr-1">
						<button
							v-for="(q, i) in currentQuestions"
							:key="q.id"
							type="button"
							class="min-h-11 rounded-md border text-sm font-semibold flex flex-col items-center justify-center transition-colors relative cursor-pointer"
							:class="[
								i === currentIndex ? 'ring-2 ring-primary ring-offset-1' : '',
								isDoubtful(q)
									? 'bg-warning/20 text-warning border-warning'
									: isAnswered(q)
										? 'bg-primary text-white border-primary'
										: 'border-default hover:bg-elevated text-default'
							]"
							:aria-label="`Soal nomor ${i + 1}${isDoubtful(q) ? ' (ragu-ragu)' : isAnswered(q) ? ' (terjawab)' : ' (belum dijawab)'}`"
							@click="currentIndex = i">
							<span>{{ i + 1 }}</span>
						</button>
					</div>
					<div class="grid grid-cols-3 gap-2 mt-4 pt-3 border-t border-default text-xs text-muted">
						<span class="inline-flex items-center gap-1.5">
							<span class="size-3 rounded-xs bg-primary inline-block shrink-0" />
							Terjawab
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="size-3 rounded-xs bg-warning/30 border border-warning inline-block shrink-0" />
							Ragu
						</span>
						<span class="inline-flex items-center gap-1.5">
							<span class="size-3 rounded-xs border border-default inline-block shrink-0" />
							Kosong
						</span>
					</div>
				</UCard>
			</div>

			<!-- Mode: semua soal, discroll ke bawah -->
			<template v-else-if="viewMode === 'scroll'">
				<UCard v-for="(q, i) in currentQuestions" :key="q.id" class="border border-default">
					<template #header>
						<div class="flex items-center justify-between gap-2">
							<span class="font-semibold text-highlighted">Soal {{ i + 1 }}</span>
							<UButton
								size="xs"
								:variant="isDoubtful(q) ? 'solid' : 'soft'"
								color="warning"
								icon="lucide:flag"
								@click="toggleDoubtful(q.id)">
								{{ isDoubtful(q) ? "Ragu-ragu" : "Tandai Ragu" }}
							</UButton>
						</div>
					</template>

					<div :class="fontScaleClass" class="space-y-4">
						<div
							class="font-medium text-highlighted leading-relaxed"
							v-html="renderSoalMarkdown(q.questionText, q.image ? `/${q.image}` : undefined)" />

						<img
							v-if="q.image && !hasSoalImagePlaceholder(q.questionText)"
							:src="`/${q.image}`"
							class="max-w-full max-h-80 rounded-lg border border-default object-contain"
							alt="Gambar soal">

						<div v-if="q.questionType === 'essay'">
							<UTextarea
								:model-value="answers[q.id] ?? ''"
								:rows="4"
								placeholder="Tulis jawaban uraianmu di sini..."
								class="w-full"
								@update:model-value="(v: string) => setAnswer(q.id, v)" />
						</div>
						<div v-else class="space-y-2.5">
							<button
								v-for="(opt, idx) in q.options"
								:key="opt.key"
								type="button"
								class="w-full text-left flex items-start gap-3.5 p-3.5 rounded-lg border transition-colors min-h-12 cursor-pointer"
								:class="answers[q.id] === opt.key
									? 'border-primary bg-primary/10 text-highlighted ring-1 ring-primary'
									: 'border-default hover:bg-elevated/70 text-default'"
								@click="setAnswer(q.id, opt.key)">
								<span
									class="inline-flex items-center justify-center size-7 rounded-md text-sm font-bold shrink-0 mt-0.5 transition-colors"
									:class="answers[q.id] === opt.key
										? 'bg-primary text-white'
										: 'bg-elevated text-default border border-default'">
									{{ optionDisplayLetter(idx) }}
								</span>
								<div class="flex-1 min-w-0 space-y-2">
									<div v-if="opt.text" class="leading-relaxed break-words">
										{{ opt.text }}
									</div>
									<img
										v-if="opt.image"
										:src="`/${opt.image}`"
										class="max-h-36 rounded-md border border-default object-contain"
										alt="Gambar pilihan">
								</div>
							</button>
						</div>
					</div>
				</UCard>
			</template>

			<!-- Hanya saat pengiriman benar-benar gagal dan sedang dicoba ulang. Jeda simpan otomatis
				 esai (siswa masih mengetik) cukup ditandai "Menyimpan..." di header, bukan peringatan koneksi. -->
			<UAlert
				v-if="hasErrorSaves"
				color="warning"
				variant="subtle"
				icon="lucide:refresh-cw"
				title="Menyimpan jawaban ke server..."
				description="Koneksi sempat melambat atau terputus. Sistem sedang mencoba lagi secara otomatis. Tunggu sampai status menjadi Tersimpan sebelum menekan Selesai."
				class="mb-3" />

			<UAlert
				v-if="rejectedMessages.length"
				color="error"
				variant="subtle"
				icon="lucide:circle-alert"
				title="Sebagian jawaban ditolak server"
				:description="rejectedMessages.join(' ')"
				class="mb-3" />

			<UAlert
				v-if="finishMessage"
				color="info"
				variant="subtle"
				icon="lucide:loader-circle"
				:title="finishMessage"
				description="Jangan tutup halaman ini."
				class="mb-3" />

			<UAlert
				v-if="finishError"
				color="error"
				variant="subtle"
				icon="lucide:circle-alert"
				title="Pengumpulan belum berhasil"
				:description="finishError"
				:actions="[{ label: 'Masuk Ulang', color: 'error', variant: 'soft', onClick: backToToken }]"
				class="mb-3" />

			<UButton
				v-if="!pgSubmittedAt && hasEssay"
				block
				size="xl"
				class="min-h-12 font-semibold"
				:loading="submitting"
				:disabled="hasPendingSaves"
				@click="confirmOpen = true">
				Selesai Sesi Pilihan Ganda
			</UButton>
			<UButton
				v-else
				block
				size="xl"
				class="min-h-12 font-semibold"
				:loading="submitting"
				:disabled="hasPendingSaves"
				@click="confirmOpen = true">
				Selesai &amp; Kumpulkan Ujian
			</UButton>

			<!-- Mobile Sticky Bottom Bar (for single question mode) -->
			<div
				v-if="viewMode === 'satu' && currentQuestion"
				class="fixed bottom-0 inset-x-0 z-30 md:hidden bg-default/95 backdrop-blur border-t border-default px-3 py-2.5 flex items-center justify-between gap-2 shadow-lg">
				<UButton
					variant="soft"
					color="neutral"
					icon="lucide:chevron-left"
					class="min-h-11 px-3"
					:disabled="currentIndex === 0"
					aria-label="Soal sebelumnya"
					@click="goPrev" />

				<UButton
					:variant="isDoubtful(currentQuestion) ? 'solid' : 'soft'"
					color="warning"
					icon="lucide:flag"
					class="min-h-11 flex-1 justify-center text-xs"
					@click="toggleDoubtful(currentQuestion.id)">
					Ragu
				</UButton>

				<UButton
					variant="outline"
					color="neutral"
					icon="lucide:layout-grid"
					class="min-h-11 flex-1 justify-center text-xs"
					@click="mobileNavOpen = true">
					{{ currentIndex + 1 }}/{{ currentQuestions.length }}
				</UButton>

				<UButton
					v-if="currentIndex < currentQuestions.length - 1"
					trailing-icon="lucide:chevron-right"
					class="min-h-11 px-3"
					aria-label="Soal selanjutnya"
					@click="goNext" />
				<UButton
					v-else
					color="success"
					icon="lucide:check"
					class="min-h-11 px-3"
					:disabled="hasPendingSaves"
					aria-label="Kumpulkan ujian"
					@click="confirmOpen = true" />
			</div>

			<!-- Mobile Navigator Modal -->
			<UModal v-model:open="mobileNavOpen" title="Pilih Nomor Soal">
				<template #body>
					<div class="grid grid-cols-5 gap-2.5 max-h-[60vh] overflow-y-auto p-1">
						<button
							v-for="(q, i) in currentQuestions"
							:key="q.id"
							type="button"
							class="min-h-11 rounded-md border text-sm font-semibold flex items-center justify-center transition-colors"
							:class="[
								i === currentIndex ? 'ring-2 ring-primary' : '',
								isDoubtful(q)
									? 'bg-warning/20 text-warning border-warning'
									: isAnswered(q)
										? 'bg-primary text-white border-primary'
										: 'border-default text-default'
							]"
							@click="currentIndex = i; mobileNavOpen = false">
							{{ i + 1 }}
						</button>
					</div>
				</template>
			</UModal>

			<!-- Confirmation Modal -->
			<UModal v-model:open="confirmOpen" title="Konfirmasi Pengumpulan Jawaban">
				<template #body>
					<div class="space-y-3 text-sm">
						<p class="text-default">
							Periksa kembali ringkasan jawabanmu sebelum mengumpulkan. Jawaban yang sudah dikumpulkan tidak dapat diubah kembali.
						</p>
						<div class="grid grid-cols-3 gap-2 rounded-lg bg-elevated/60 p-3 border border-default text-center">
							<div>
								<div class="text-lg font-bold text-primary">
									{{ currentQuestions.filter(isAnswered).length }}
								</div>
								<div class="text-xs text-muted">
									Terjawab
								</div>
							</div>
							<div>
								<div class="text-lg font-bold text-warning">
									{{ currentQuestions.filter(isDoubtful).length }}
								</div>
								<div class="text-xs text-muted">
									Ragu-ragu
								</div>
							</div>
							<div>
								<div class="text-lg font-bold text-default">
									{{ currentQuestions.length - currentQuestions.filter(isAnswered).length }}
								</div>
								<div class="text-xs text-muted">
									Belum Dijawab
								</div>
							</div>
						</div>
						<UAlert
							v-if="currentQuestions.some(isDoubtful)"
							color="warning"
							variant="subtle"
							icon="lucide:flag"
							title="Masih ada soal yang ditandai Ragu-ragu"
							description="Kamu masih bisa mengecek kembali soal yang ragu-ragu sebelum mengumpulkan." />
					</div>
				</template>
				<template #footer>
					<div class="flex justify-end gap-2 w-full">
						<UButton
							variant="soft"
							color="neutral"
							class="min-h-11"
							@click="confirmOpen = false">
							Periksa Kembali
						</UButton>
						<UButton
							color="primary"
							class="min-h-11"
							:loading="submitting"
							@click="confirmFinish">
							Ya, Kumpulkan Sekarang
						</UButton>
					</div>
				</template>
			</UModal>
		</div>

		<!-- Done -->
		<UCard v-else-if="stage === 'done'" class="w-full max-w-md text-center shadow-lg border border-default">
			<template #header>
				<div class="space-y-1">
					<UIcon name="lucide:party-popper" class="size-8 text-success mx-auto" />
					<h1 class="text-xl font-bold text-highlighted">
						Ujian Selesai
					</h1>
				</div>
			</template>

			<p class="text-muted mb-6 text-sm leading-relaxed">
				Seluruh jawabanmu sudah diterima dan disimpan di server ujian. Hasil akhir akan diumumkan oleh guru mata pelajaran.
			</p>

			<UButton
				block
				size="lg"
				variant="soft"
				icon="lucide:log-out"
				class="min-h-11"
				@click="doLogout">
				Keluar dari Sesi
			</UButton>
		</UCard>
	</div>
</template>

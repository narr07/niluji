/* eslint-disable @typescript-eslint/no-explicit-any -- invoke tiruan menerima argumen bebas */
import { describe, expect, it } from "bun:test";
import { buatDataContoh, hapusDataContoh, SISWA_CONTOH, TOKEN_CONTOH } from "../app/utils/dataContoh";

// DB tiruan seminimal mungkin: cukup untuk memastikan data contoh dibuat lalu terhapus bersih,
// dan data guru yang lain tidak ikut terhapus.
const dbTiruan = () => {
	let id = 100;
	const db = {
		exams: [{ id: 1, token: "ASLI1" }] as { id: number, token: string }[],
		sessions: [] as { sessionId: number, examId: number }[],
		questions: [{ id: 2, jenis: "PTS" }] as { id: number, jenis: string | null }[],
		types: [{ id: 3, name: "PTS", class: null, subjectId: null }] as { id: number, name: string, class: string | null, subjectId: number | null }[],
		students: [{ id: 4, nisn: "0000000001", name: "Budi" }] as { id: number, nisn: string, name: string }[]
	};
	const hapus = <T extends { id?: number, sessionId?: number }>(list: T[], key: number) => list.filter((x) => (x.id ?? x.sessionId) !== key);
	const invoke = async (cmd: string, a: any = {}): Promise<any> => {
		switch (cmd) {
			case "list_exams": return db.exams;
			case "list_subjects": return [{ id: 1, name: "Bahasa" }, { id: 2, name: "Matematika" }];
			case "list_classes_full": return [{ title: "Kelas 6" }];
			case "create_question_type": db.types.push({ id: ++id, name: a.name, class: a.class, subjectId: a.subjectId }); return;
			case "create_question": db.questions.push({ id: ++id, jenis: a.input.jenis }); return;
			case "create_student": db.students.push({ id: ++id, nisn: a.nisn, name: a.name }); return;
			case "create_exam":
				expect(a.subjectId).toBe(2);
				expect(a.windowEnd - a.scheduledAt).toBeGreaterThan(29 * 86400);
				db.exams.push({ id: ++id, token: a.token });
				db.sessions.push({ sessionId: ++id, examId: id - 1 });
				return;
			case "list_exam_sessions": return db.sessions;
			case "reset_exam_session": db.sessions = hapus(db.sessions, a.sessionId); return;
			case "delete_exam":
				if (db.sessions.some((s) => s.examId === a.id)) throw new Error("masih ada sesi");
				db.exams = hapus(db.exams, a.id);
				return;
			case "list_questions": return db.questions;
			case "delete_question": db.questions = hapus(db.questions, a.id); return;
			case "list_question_types": return db.types;
			case "delete_question_type_scoped": expect(a.scope).toBe("all"); db.types = hapus(db.types, a.id); return;
			case "list_students": return db.students;
			case "delete_student": db.students = hapus(db.students, a.id); return;
			default: throw new Error(`perintah tak dikenal: ${cmd}`);
		}
	};
	return { db, invoke: invoke as any };
};

describe("data contoh", () => {
	it("membuat lalu menghapus bersih tanpa menyentuh data lain", async () => {
		const { db, invoke } = dbTiruan();
		await buatDataContoh(invoke);
		expect(db.exams.map((e) => e.token)).toEqual(["ASLI1", TOKEN_CONTOH]);
		expect(db.questions).toHaveLength(6);
		expect(db.students).toHaveLength(1 + SISWA_CONTOH.length);
		await expect(buatDataContoh(invoke)).rejects.toThrow("sudah ada");

		await hapusDataContoh(invoke);
		expect(db.exams).toEqual([{ id: 1, token: "ASLI1" }]);
		expect(db.questions).toEqual([{ id: 2, jenis: "PTS" }]);
		expect(db.types.map((t) => t.name)).toEqual(["PTS"]);
		// Siswa asli ber-NISN sama dengan contoh tetap ada karena namanya bukan "Siswa Contoh".
		expect(db.students).toEqual([{ id: 4, nisn: "0000000001", name: "Budi" }]);
	});
});

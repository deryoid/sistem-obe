import { router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';

interface RpsPenilaian {
    id: number;
    komponen: string;
    kategori: string;
    bobot_persen: number;
}

interface StudentGradeSummary {
    mahasiswa_id: number;
    nim: string;
    nama: string;
    nilai_akhir: number;
    huruf_mutu: string;
    lulus: boolean;
    scores: Record<number, number>;
    cpmk_scores: Record<string, number>;
}

export default function AssessmentsShow({
    kelas,
    mk,
    penilaians,
    cpmks,
    cpls,
    student_summaries,
    class_avg,
}: {
    kelas: { id: number; nama_kelas: string; tahun_akademik: string; semester_label: string };
    mk: { kode: string; nama: string; sks: number };
    penilaians: RpsPenilaian[];
    cpmks: { id: number; kode: string; deskripsi: string }[];
    cpls: { id: number; kode: string; deskripsi: string }[];
    student_summaries: StudentGradeSummary[];
    class_avg: number;
}) {
    const [scoreGrid, setScoreGrid] = useState<Record<string, number>>(() => {
        const initial: Record<string, number> = {};
        for (const s of student_summaries) {
            for (const p of penilaians) {
                initial[`${s.mahasiswa_id}-${p.id}`] = s.scores[p.id] ?? 0;
            }
        }
        return initial;
    });
    const [saving, setSaving] = useState(false);

    const mhsForm = useForm({
        nim: '',
        nama: '',
        angkatan: 2024,
    });

    const addStudent = (e: FormEvent) => {
        e.preventDefault();
        mhsForm.post(`/assessments/${kelas.id}/students`, {
            onSuccess: () => mhsForm.reset('nim', 'nama'),
        });
    };

    const saveAllScores = () => {
        setSaving(true);
        const entries: { mahasiswa_id: number; rps_penilaian_id: number; skor: number }[] = [];
        for (const s of student_summaries) {
            for (const p of penilaians) {
                entries.push({
                    mahasiswa_id: s.mahasiswa_id,
                    rps_penilaian_id: p.id,
                    skor: Number(scoreGrid[`${s.mahasiswa_id}-${p.id}`] ?? 0),
                });
            }
        }
        router.post(
            `/assessments/${kelas.id}/scores`,
            { entries },
            {
                preserveScroll: true,
                onFinish: () => setSaving(false),
            },
        );
    };

    return (
        <AppLayout
            title={`Penilaian Kelas ${kelas.nama_kelas}: ${mk.nama}`}
            subtitle={`${mk.kode} · ${kelas.tahun_akademik} (${kelas.semester_label}) · Rata-rata Kelas: ${class_avg.toFixed(2)}`}
            actions={
                <button
                    type="button"
                    onClick={saveAllScores}
                    disabled={saving}
                    className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800 disabled:opacity-60"
                >
                    {saving ? 'Menyimpan...' : 'Simpan Semua Nilai & Hitung CPMK/CPL'}
                </button>
            }
        >
            <div className="space-y-6">
                <div className="grid gap-4 sm:grid-cols-3">
                    <div className="rounded-xl border border-slate-200 bg-white p-4">
                        <p className="text-xs text-slate-500">Rata-rata Nilai Akhir Kelas</p>
                        <p className="mt-1 text-2xl font-bold text-blue-900">{class_avg.toFixed(2)}</p>
                    </div>
                    <div className="rounded-xl border border-slate-200 bg-white p-4">
                        <p className="text-xs text-slate-500">CPMK Terukur</p>
                        <p className="mt-1 text-sm font-bold text-slate-900">
                            {cpmks.map((c) => c.kode).join(', ') || '-'}
                        </p>
                    </div>
                    <div className="rounded-xl border border-slate-200 bg-white p-4">
                        <p className="text-xs text-slate-500">Kontribusi ke CPL Prodi</p>
                        <p className="mt-1 text-sm font-bold text-emerald-700">
                            {cpls.map((c) => c.kode).join(', ') || '-'}
                        </p>
                    </div>
                </div>

                <section className="rounded-xl border border-slate-200 bg-white p-5">
                    <h2 className="mb-3 text-base font-semibold text-slate-900">
                        Matriks Nilai per Komponen Asesmen RPS
                    </h2>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
                                <tr>
                                    <th className="px-3 py-2.5">NIM</th>
                                    <th className="px-3 py-2.5">Nama Mahasiswa</th>
                                    {penilaians.map((p) => (
                                        <th key={p.id} className="px-2 py-2.5 text-center">
                                            {p.komponen}
                                            <span className="block text-[10px] font-normal text-slate-400">
                                                ({p.bobot_persen}%)
                                            </span>
                                        </th>
                                    ))}
                                    <th className="px-3 py-2.5 text-center">Akhir</th>
                                    <th className="px-3 py-2.5 text-center">Huruf</th>
                                    <th className="px-3 py-2.5">Ketercapaian CPMK</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {student_summaries.map((s) => (
                                    <tr key={s.mahasiswa_id}>
                                        <td className="px-3 py-2 font-mono text-slate-600">{s.nim}</td>
                                        <td className="px-3 py-2 font-medium text-slate-900">{s.nama}</td>
                                        {penilaians.map((p) => {
                                            const key = `${s.mahasiswa_id}-${p.id}`;
                                            return (
                                                <td key={p.id} className="px-2 py-2 text-center">
                                                    <input
                                                        type="number"
                                                        min={0}
                                                        max={100}
                                                        step="0.5"
                                                        value={scoreGrid[key] ?? 0}
                                                        onChange={(e) =>
                                                            setScoreGrid((prev) => ({
                                                                ...prev,
                                                                [key]: Number(e.target.value),
                                                            }))
                                                        }
                                                        className="w-16 rounded border border-slate-300 px-1.5 py-1 text-center text-xs"
                                                    />
                                                </td>
                                            );
                                        })}
                                        <td className="px-3 py-2 text-center font-bold text-slate-900">
                                            {s.nilai_akhir.toFixed(1)}
                                        </td>
                                        <td className="px-3 py-2 text-center">
                                            <span
                                                className={`rounded px-2 py-0.5 font-bold ${
                                                    s.lulus
                                                        ? 'bg-emerald-100 text-emerald-800'
                                                        : 'bg-red-100 text-red-700'
                                                }`}
                                            >
                                                {s.huruf_mutu}
                                            </span>
                                        </td>
                                        <td className="px-3 py-2 text-slate-600">
                                            {Object.entries(s.cpmk_scores)
                                                .map(([k, v]) => `${k}: ${v.toFixed(1)}`)
                                                .join(' · ')}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </section>

                <form onSubmit={addStudent} className="rounded-xl border border-slate-200 bg-white p-5">
                    <h3 className="mb-3 text-sm font-semibold text-slate-900">Tambah Mahasiswa ke Kelas</h3>
                    <div className="grid gap-3 sm:grid-cols-4">
                        <input
                            placeholder="NIM"
                            value={mhsForm.data.nim}
                            onChange={(e) => mhsForm.setData('nim', e.target.value)}
                            className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            required
                        />
                        <input
                            placeholder="Nama Lengkap Mahasiswa"
                            value={mhsForm.data.nama}
                            onChange={(e) => mhsForm.setData('nama', e.target.value)}
                            className="rounded-lg border border-slate-300 px-3 py-2 text-xs sm:col-span-2"
                            required
                        />
                        <button
                            type="submit"
                            className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                        >
                            + Tambah Mahasiswa
                        </button>
                    </div>
                </form>
            </div>
        </AppLayout>
    );
}

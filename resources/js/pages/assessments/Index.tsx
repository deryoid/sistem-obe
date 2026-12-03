import { Link, useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';

interface KelasItem {
    id: number;
    nama_kelas: string;
    tahun_akademik: string;
    semester_label: string;
    mk_kode: string;
    mk_nama: string;
    semester: number;
}

interface CplSummary {
    cpl_id: number;
    kode: string;
    kategori: string;
    deskripsi: string;
    total_mk: number;
    rata_rata_nilai: number | null;
    jumlah_nilai: number;
}

export default function AssessmentsIndex({
    kelas_list,
    rps_options,
    cpl_summary,
}: {
    kelas_list: KelasItem[];
    rps_options: { id: number; label: string }[];
    cpl_summary: CplSummary[];
}) {
    const form = useForm({
        rps_document_id: rps_options[0]?.id ?? 1,
        nama_kelas: 'TRKJ 2A',
        tahun_akademik: '2025/2026',
        semester_label: 'Genap',
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/assessments/kelas');
    };

    return (
        <AppLayout
            title="Tahap 6: Penilaian Mahasiswa & Ketercapaian CPL"
            subtitle="Kelola kelas perkuliahan, input nilai per komponen asesmen RPS, dan pantau akumulasi CPMK hingga CPL."
        >
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="space-y-6">
                    <form onSubmit={submit} className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-base font-semibold text-slate-900">Buka Kelas Penilaian Baru</h2>
                        <div className="space-y-3">
                            <select
                                value={form.data.rps_document_id}
                                onChange={(e) => form.setData('rps_document_id', Number(e.target.value))}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                {rps_options.map((r) => (
                                    <option key={r.id} value={r.id}>
                                        {r.label}
                                    </option>
                                ))}
                            </select>
                            <input
                                placeholder="Nama Kelas (TRKJ 4A)"
                                value={form.data.nama_kelas}
                                onChange={(e) => form.setData('nama_kelas', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                required
                            />
                            <div className="grid grid-cols-2 gap-2">
                                <input
                                    placeholder="Tahun Akademik"
                                    value={form.data.tahun_akademik}
                                    onChange={(e) => form.setData('tahun_akademik', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                    required
                                />
                                <select
                                    value={form.data.semester_label}
                                    onChange={(e) => form.setData('semester_label', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                >
                                    <option value="Ganjil">Ganjil</option>
                                    <option value="Genap">Genap</option>
                                </select>
                            </div>
                            <button
                                type="submit"
                                className="w-full rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                + Buat Kelas Penilaian
                            </button>
                        </div>
                    </form>

                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-base font-semibold text-slate-900">Daftar Kelas Perkuliahan</h2>
                        <div className="space-y-2.5">
                            {kelas_list.map((k) => (
                                <Link
                                    key={k.id}
                                    href={`/assessments/${k.id}`}
                                    className="block rounded-lg border border-slate-200 p-3 transition hover:border-blue-300 hover:bg-blue-50/40"
                                >
                                    <div className="flex items-center justify-between text-xs">
                                        <span className="font-bold text-blue-900">{k.nama_kelas}</span>
                                        <span className="text-slate-500">
                                            {k.tahun_akademik} · {k.semester_label}
                                        </span>
                                    </div>
                                    <p className="mt-1 text-sm font-semibold text-slate-900">
                                        {k.mk_kode} — {k.mk_nama}
                                    </p>
                                </Link>
                            ))}
                        </div>
                    </section>
                </div>

                <section className="rounded-xl border border-slate-200 bg-white p-5 lg:col-span-2">
                    <h2 className="mb-1 text-base font-semibold text-slate-900">
                        Akumulasi Ketercapaian CPL Program Studi D4 TRKJ
                    </h2>
                    <p className="mb-4 text-xs text-slate-500">
                        Agregasi berbobot otomatis dari seluruh komponen penilaian CPMK pada setiap kelas yang sudah
                        dinilai.
                    </p>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-xs">
                            <thead className="border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
                                <tr>
                                    <th className="px-3 py-2.5">CPL</th>
                                    <th className="px-3 py-2.5">Kategori</th>
                                    <th className="px-3 py-2.5">MK Terkait</th>
                                    <th className="px-3 py-2.5">Capaian Rata-Rata</th>
                                    <th className="px-3 py-2.5">Status</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100">
                                {cpl_summary.map((row) => (
                                    <tr key={row.cpl_id}>
                                        <td className="px-3 py-3 font-bold text-blue-900">{row.kode}</td>
                                        <td className="px-3 py-3 text-slate-600">{row.kategori}</td>
                                        <td className="px-3 py-3">{row.total_mk} MK</td>
                                        <td className="px-3 py-3 font-bold text-slate-900">
                                            {row.rata_rata_nilai !== null ? `${row.rata_rata_nilai.toFixed(2)}` : '-'}
                                        </td>
                                        <td className="px-3 py-3">
                                            {row.rata_rata_nilai === null ? (
                                                <span className="rounded bg-slate-100 px-2 py-0.5 text-slate-500">
                                                    Menunggu Nilai
                                                </span>
                                            ) : row.rata_rata_nilai >= 70 ? (
                                                <span className="rounded bg-emerald-100 px-2 py-0.5 font-semibold text-emerald-800">
                                                    Tercapai (≥ 70)
                                                </span>
                                            ) : (
                                                <span className="rounded bg-amber-100 px-2 py-0.5 font-semibold text-amber-800">
                                                    Perlu Evaluasi
                                                </span>
                                            )}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

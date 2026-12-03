import { Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';

interface ProdiProfile {
    institusi: string;
    jurusan: string;
    nama: string;
    kode: string;
    jenjang: string;
    gelar: string;
    akreditasi?: string | null;
    kurikulum_nama: string;
    tahun_kurikulum: number;
    visi: string;
    misi_json: string[];
}

interface CplSummaryRow {
    cpl_id: number;
    kode: string;
    kategori: string;
    deskripsi: string;
    total_mk: number;
    rata_rata_nilai: number | null;
    jumlah_nilai: number;
}

interface RecentRps {
    id: number;
    status: string;
    tahun_ajaran: string;
    semester_label: string;
    mk_kode: string;
    mk_nama: string;
    semester: number;
}

interface DashboardProps {
    prodi: ProdiProfile | null;
    stats: {
        pl: number;
        cpl: number;
        bk: number;
        mk: number;
        total_sks: number;
        cpmk: number;
        sub_cpmk: number;
        rps: number;
        templates: number;
        modul: number;
        bahan: number;
        kelas: number;
        mahasiswa: number;
    };
    cpl_summary: CplSummaryRow[];
    recent_rps: RecentRps[];
}

export default function Dashboard({ prodi, stats, cpl_summary, recent_rps }: DashboardProps) {
    const stages = [
        { step: '1. Profil Lulusan (PL)', value: `${stats.pl} PL`, href: '/curriculum' },
        { step: '2. CPL Prodi', value: `${stats.cpl} CPL`, href: '/curriculum' },
        { step: '3. Bahan Kajian & MK', value: `${stats.bk} BK · ${stats.mk} MK`, href: '/curriculum' },
        { step: '4. Struktur Semester', value: `${stats.total_sks} SKS (Sem 1–8)`, href: '/curriculum' },
        { step: '5. CPMK & Sub-CPMK', value: `${stats.cpmk} CPMK · ${stats.sub_cpmk} Sub`, href: '/curriculum' },
        { step: '6. RPS, Modul & Penilaian', value: `${stats.rps} RPS · ${stats.kelas} Kelas`, href: '/assessments' },
    ];

    return (
        <AppLayout
            title="Dashboard Kurikulum OBE & RPS"
            subtitle={prodi ? `${prodi.nama} · ${prodi.institusi}` : 'Politeknik Negeri Tanah Laut'}
            actions={
                <>
                    <Link
                        href="/rps"
                        className="rounded-lg bg-blue-900 px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-blue-800"
                    >
                        + Susun RPS Baru
                    </Link>
                    <Link
                        href="/materials"
                        className="rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 transition hover:bg-slate-100"
                    >
                        Cari Materi Google & Modul
                    </Link>
                </>
            }
        >
            <div className="space-y-6">
                <section className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {stages.map((s) => (
                        <Link
                            key={s.step}
                            href={s.href}
                            className="rounded-xl border border-slate-200 bg-white p-4 transition hover:border-blue-300 hover:shadow-sm"
                        >
                            <p className="text-xs font-semibold uppercase tracking-wide text-blue-800">{s.step}</p>
                            <p className="mt-1.5 text-xl font-bold text-slate-900">{s.value}</p>
                        </Link>
                    ))}
                </section>

                <div className="grid gap-6 lg:grid-cols-3">
                    <section className="rounded-xl border border-slate-200 bg-white p-5 lg:col-span-2">
                        <div className="mb-4 flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold text-slate-900">
                                    Akumulasi Ketercapaian CPL Prodi (Tahap 6)
                                </h2>
                                <p className="text-xs text-slate-500">
                                    Dihitung real-time dari bobot CPMK dan nilai mahasiswa per komponen RPS.
                                </p>
                            </div>
                            <Link href="/assessments" className="text-xs font-semibold text-blue-700 hover:underline">
                                Kelola Nilai →
                            </Link>
                        </div>

                        <div className="space-y-3">
                            {cpl_summary.map((row) => {
                                const score = row.rata_rata_nilai ?? 0;
                                return (
                                    <div
                                        key={row.cpl_id}
                                        className="rounded-lg border border-slate-100 bg-slate-50 p-3"
                                    >
                                        <div className="flex items-center justify-between gap-3">
                                            <div className="min-w-0">
                                                <div className="flex items-center gap-2">
                                                    <span className="rounded bg-blue-900 px-2 py-0.5 text-xs font-bold text-white">
                                                        {row.kode}
                                                    </span>
                                                    <span className="text-xs font-medium text-slate-500">
                                                        {row.kategori}
                                                    </span>
                                                    <span className="text-xs text-slate-400">
                                                        · {row.total_mk} MK pengampu
                                                    </span>
                                                </div>
                                                <p className="mt-1 truncate text-xs text-slate-700">{row.deskripsi}</p>
                                            </div>
                                            <div className="shrink-0 text-right">
                                                <p className="text-sm font-bold text-slate-900">
                                                    {row.rata_rata_nilai !== null
                                                        ? `${row.rata_rata_nilai.toFixed(1)}`
                                                        : 'Belum ada nilai'}
                                                </p>
                                                {row.jumlah_nilai > 0 && (
                                                    <p className="text-[11px] text-slate-500">
                                                        {row.jumlah_nilai} entri nilai
                                                    </p>
                                                )}
                                            </div>
                                        </div>
                                        <div className="mt-2 h-2 overflow-hidden rounded-full bg-slate-200">
                                            <div
                                                className={`h-full rounded-full ${
                                                    score >= 70
                                                        ? 'bg-emerald-600'
                                                        : score > 0
                                                          ? 'bg-amber-500'
                                                          : 'bg-slate-300'
                                                }`}
                                                style={{
                                                    width: `${Math.min(100, Math.max(score, row.rata_rata_nilai ? 6 : 0))}%`,
                                                }}
                                            />
                                        </div>
                                    </div>
                                );
                            })}
                        </div>
                    </section>

                    <div className="space-y-6">
                        {prodi && (
                            <section className="rounded-xl border border-slate-200 bg-white p-5">
                                <h2 className="text-base font-semibold text-slate-900">Identitas Program Studi</h2>
                                <dl className="mt-3 space-y-2 text-xs">
                                    <div>
                                        <dt className="text-slate-500">Program Studi</dt>
                                        <dd className="font-semibold text-slate-900">{prodi.nama}</dd>
                                    </div>
                                    <div>
                                        <dt className="text-slate-500">Gelar & Akreditasi</dt>
                                        <dd className="font-medium text-slate-800">
                                            {prodi.gelar} · {prodi.akreditasi ?? 'Baik Sekali'}
                                        </dd>
                                    </div>
                                    <div>
                                        <dt className="text-slate-500">Visi Prodi</dt>
                                        <dd className="mt-0.5 leading-relaxed text-slate-700">{prodi.visi}</dd>
                                    </div>
                                </dl>
                            </section>
                        )}

                        <section className="rounded-xl border border-slate-200 bg-white p-5">
                            <div className="mb-3 flex items-center justify-between">
                                <h2 className="text-base font-semibold text-slate-900">RPS Terbaru</h2>
                                <Link href="/rps" className="text-xs font-semibold text-blue-700 hover:underline">
                                    Semua →
                                </Link>
                            </div>
                            <div className="space-y-2">
                                {recent_rps.map((r) => (
                                    <Link
                                        key={r.id}
                                        href={`/rps/${r.id}`}
                                        className="block rounded-lg border border-slate-200 p-3 transition hover:border-blue-300 hover:bg-blue-50/40"
                                    >
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-xs font-bold text-blue-900">{r.mk_kode}</span>
                                            <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px] font-medium uppercase text-slate-700">
                                                {r.status}
                                            </span>
                                        </div>
                                        <p className="mt-1 text-sm font-semibold text-slate-900">{r.mk_nama}</p>
                                        <p className="text-xs text-slate-500">
                                            Sem {r.semester} · {r.tahun_ajaran} ({r.semester_label})
                                        </p>
                                    </Link>
                                ))}
                            </div>
                        </section>
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}

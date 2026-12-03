import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import { type AuthUser, getXsrfToken } from '../../lib/csrf';

interface RpsItem {
    id: number;
    mata_kuliah_id: number;
    mk_kode: string;
    mk_nama: string;
    semester: number;
    sks: number;
    sks_teori?: number;
    sks_praktik?: number;
    template_nama: string;
    template_kode: string;
    template_filename?: string;
    template_semester_type?: string;
    tahun_ajaran: string;
    semester_label: string;
    tahun_cover?: string | null;
    revisi_ke: string;
    dosen_pengampu?: string | null;
    status: string;
    minggu_count?: number;
    rubrik_count?: number;
}

interface MataKuliah {
    id: number;
    kode: string;
    nama: string;
    semester: number;
    sks: number;
}

interface RpsTemplate {
    id: number;
    nama: string;
    kode: string;
    versi_label: string;
    semester_type?: string;
    source_filename?: string | null;
    is_default: boolean;
}

interface MkContext {
    bahan_kajians: { id: number; kode: string; nama: string; deskripsi?: string | null }[];
    cpls: string[];
    sub_cpmk_count: number;
}

interface OldRpsPreview {
    mk_nama?: string | null;
    deskripsi_mk?: string | null;
    weeks: {
        minggu_ke: string;
        is_ujian: boolean;
        kemampuan_akhir: string;
        bahan_kajian: string;
    }[];
    unique_bahan_kajians: string[];
}

export default function RpsIndex({
    rps_list,
    mks,
    templates,
    mk_contexts = {},
    users = [],
}: {
    rps_list: RpsItem[];
    mks: MataKuliah[];
    templates: RpsTemplate[];
    mk_contexts?: Record<string, MkContext>;
    users?: AuthUser[];
}) {
    const [semFilter, setSemFilter] = useState<'all' | 'Ganjil' | 'Genap'>('all');
    const [oldPreview, setOldPreview] = useState<OldRpsPreview | null>(null);
    const [previewLoading, setPreviewLoading] = useState(false);
    const [previewError, setPreviewError] = useState<string | null>(null);

    const findTemplateForSemester = (semLabel: 'Ganjil' | 'Genap'): number => {
        const targetKode = semLabel === 'Ganjil' ? 'rps_lama' : 'rps_baru';
        const byKode = templates.find((t) => t.kode === targetKode);
        if (byKode) return byKode.id;
        const byType = templates.find((t) => t.semester_type === semLabel.toLowerCase());
        return byType?.id ?? templates[0]?.id ?? 1;
    };

    const initialMk = mks[0];
    const initialSem: 'Ganjil' | 'Genap' = initialMk && initialMk.semester % 2 === 0 ? 'Genap' : 'Ganjil';

    const form = useForm<{
        mata_kuliah_id: number;
        rps_template_id: number;
        tahun_ajaran: string;
        semester_label: 'Ganjil' | 'Genap';
        auto_generate: boolean;
        use_old_rps_bk: boolean;
        dosen_pengampu: string;
        dosen_pengampu_2: string;
        penguatan_catatan: string;
        old_rps_file: File | null;
    }>({
        mata_kuliah_id: initialMk?.id ?? 1,
        rps_template_id: findTemplateForSemester(initialSem),
        tahun_ajaran: '2025/2026',
        semester_label: initialSem,
        auto_generate: true,
        use_old_rps_bk: true,
        dosen_pengampu: '',
        dosen_pengampu_2: '',
        penguatan_catatan: '',
        old_rps_file: null,
    });

    const selectedContext = mk_contexts[String(form.data.mata_kuliah_id)] ?? {
        bahan_kajians: [],
        cpls: [],
        sub_cpmk_count: 0,
    };

    const handleOldRpsFileChange = async (file: File | null) => {
        form.setData((prev) => ({
            ...prev,
            old_rps_file: file,
            use_old_rps_bk: Boolean(file),
        }));
        setPreviewError(null);
        if (!file) {
            setOldPreview(null);
            return;
        }
        setPreviewLoading(true);
        try {
            const fd = new FormData();
            fd.append('old_rps_file', file);
            const res = await fetch('/rps/preview-old-rps', {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': getXsrfToken(),
                },
                credentials: 'same-origin',
                body: fd,
            });
            if (!res.ok) {
                throw new Error(await res.text());
            }
            const data = (await res.json()) as OldRpsPreview;
            setOldPreview(data);
        } catch (err) {
            setOldPreview(null);
            setPreviewError(err instanceof Error ? err.message : 'Gagal membaca file RPS lama.');
        } finally {
            setPreviewLoading(false);
        }
    };

    const handleMkChange = (mkId: number) => {
        const mk = mks.find((m) => m.id === mkId);
        const sem: 'Ganjil' | 'Genap' = mk && mk.semester % 2 === 0 ? 'Genap' : 'Ganjil';
        form.setData({
            ...form.data,
            mata_kuliah_id: mkId,
            semester_label: sem,
            rps_template_id: findTemplateForSemester(sem),
        });
    };

    const handleSemesterChange = (sem: 'Ganjil' | 'Genap') => {
        form.setData({
            ...form.data,
            semester_label: sem,
            rps_template_id: findTemplateForSemester(sem),
        });
    };

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/rps', {
            forceFormData: true,
            onSuccess: () => {
                setOldPreview(null);
                setPreviewError(null);
                form.setData((prev) => ({
                    ...prev,
                    old_rps_file: null,
                    penguatan_catatan: '',
                }));
            },
        });
    };

    const ganjilCount = rps_list.filter((r) => r.semester_label.toLowerCase() === 'ganjil').length;
    const genapCount = rps_list.filter((r) => r.semester_label.toLowerCase() === 'genap').length;
    const filteredList =
        semFilter === 'all'
            ? rps_list
            : rps_list.filter((r) => r.semester_label.toLowerCase() === semFilter.toLowerCase());

    return (
        <AppLayout
            title="Penyusunan & Daftar Dokumen RPS OBE"
            subtitle="Semester Ganjil memakai template RPS OBE Sistem Operasi Jaringan.docx, Semester Genap memakai template RPS_Multimedia_Revisi.docx."
        >
            <div className="grid gap-6 lg:grid-cols-3">
                <form onSubmit={submit} className="rounded-xl border border-slate-200 bg-white p-5">
                    <h2 className="mb-3 text-base font-semibold text-slate-900">Buat RPS Baru</h2>
                    <div className="space-y-3">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">Mata Kuliah</label>
                            <select
                                value={form.data.mata_kuliah_id}
                                onChange={(e) => handleMkChange(Number(e.target.value))}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                {mks.map((m) => (
                                    <option key={m.id} value={m.id}>
                                        Sem {m.semester} ({m.semester % 2 === 1 ? 'Ganjil' : 'Genap'}) · {m.kode} —{' '}
                                        {m.nama} ({m.sks} SKS)
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div className="grid grid-cols-2 gap-2">
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Semester</label>
                                <select
                                    value={form.data.semester_label}
                                    onChange={(e) => handleSemesterChange(e.target.value as 'Ganjil' | 'Genap')}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                >
                                    <option value="Ganjil">Ganjil</option>
                                    <option value="Genap">Genap</option>
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Tahun Ajaran</label>
                                <input
                                    value={form.data.tahun_ajaran}
                                    onChange={(e) => form.setData('tahun_ajaran', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                    required
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">
                                Template RPS (Otomatis Sesuai Ganjil/Genap)
                            </label>
                            <select
                                value={form.data.rps_template_id}
                                onChange={(e) => form.setData('rps_template_id', Number(e.target.value))}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                {templates.map((t) => (
                                    <option key={t.id} value={t.id}>
                                        {t.versi_label} — {t.source_filename ?? t.nama}
                                    </option>
                                ))}
                            </select>
                            <p className="mt-1 text-[11px] text-slate-500">
                                Ganjil: RPS OBE Sistem Operasi Jaringan.docx · Genap: RPS_Multimedia_Revisi.docx
                            </p>
                        </div>

                        {users.length > 0 && (
                            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-600">
                                        Dosen Pengampu 1
                                    </label>
                                    <select
                                        value={form.data.dosen_pengampu}
                                        onChange={(e) => form.setData('dosen_pengampu', e.target.value)}
                                        className="w-full rounded-lg border border-slate-300 px-2.5 py-2 text-xs"
                                    >
                                        <option value="">— Akun yang sedang login —</option>
                                        {users.map((u) => (
                                            <option key={u.id} value={u.name}>
                                                {u.name}
                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-medium text-slate-600">
                                        Dosen Pengampu 2 (Opsional)
                                    </label>
                                    <select
                                        value={form.data.dosen_pengampu_2}
                                        onChange={(e) => form.setData('dosen_pengampu_2', e.target.value)}
                                        className="w-full rounded-lg border border-slate-300 px-2.5 py-2 text-xs"
                                    >
                                        <option value="">— Hanya 1 Dosen Pengampu —</option>
                                        {users.map((u) => (
                                            <option key={u.id} value={u.name}>
                                                {u.name}
                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                            </div>
                        )}

                        <div className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs">
                            <div className="flex flex-wrap items-center justify-between gap-1">
                                <span className="font-semibold text-slate-800">Fondasi Kurikulum OBE MK</span>
                                <span className="rounded bg-white px-1.5 py-0.5 text-[10px] font-medium text-slate-600">
                                    {selectedContext.cpls.length} CPL · {selectedContext.sub_cpmk_count} Sub-CPMK ·{' '}
                                    {selectedContext.bahan_kajians.length} BK
                                </span>
                            </div>
                            {selectedContext.bahan_kajians.length > 0 ? (
                                <ul className="mt-1.5 max-h-24 space-y-1 overflow-y-auto text-[11px] text-slate-600">
                                    {selectedContext.bahan_kajians.map((b) => (
                                        <li key={b.id}>
                                            <strong className="text-slate-800">{b.kode}:</strong> {b.nama}
                                        </li>
                                    ))}
                                </ul>
                            ) : (
                                <p className="mt-1 text-[11px] text-slate-500">
                                    Belum ada pemetaan Bahan Kajian MK khusus di database.
                                </p>
                            )}
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">
                                Penguatan Fokus MK / Praktikum (Opsional)
                            </label>
                            <textarea
                                rows={2}
                                placeholder="Contoh: Penguatan keamanan jaringan Linux, studi kasus industri cloud, & proyek mini kelompok."
                                value={form.data.penguatan_catatan}
                                onChange={(e) => form.setData('penguatan_catatan', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>

                        <div className="rounded-lg border border-amber-200 bg-amber-50/70 p-3 text-xs">
                            <div className="flex items-center justify-between gap-2">
                                <span className="font-semibold text-amber-950">Upload RPS Lama (Opsional · .DOCX)</span>
                                {form.data.old_rps_file && (
                                    <button
                                        type="button"
                                        onClick={() => handleOldRpsFileChange(null)}
                                        className="text-[11px] font-medium text-rose-700 hover:underline"
                                    >
                                        Reset
                                    </button>
                                )}
                            </div>
                            <p className="mt-0.5 text-[11px] text-amber-900/80">
                                Unggah RPS lama untuk melihat daftar Bahan Kajian sebelumnya & memperkuat penyusunan RPS
                                baru.
                            </p>
                            <label className="mt-2 inline-flex cursor-pointer items-center rounded-lg border border-amber-300 bg-white px-3 py-1.5 text-[11px] font-semibold text-amber-900 hover:bg-amber-100">
                                {form.data.old_rps_file ? form.data.old_rps_file.name : 'Pilih File RPS Lama (.docx)'}
                                <input
                                    type="file"
                                    accept=".docx,application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                                    className="hidden"
                                    onChange={(e) => handleOldRpsFileChange(e.target.files?.[0] ?? null)}
                                />
                            </label>

                            {previewLoading && (
                                <p className="mt-2 text-[11px] text-amber-800">Membaca Bahan Kajian dari RPS lama...</p>
                            )}
                            {previewError && <p className="mt-2 text-[11px] text-rose-700">{previewError}</p>}

                            {oldPreview && (
                                <div className="mt-2.5 space-y-2 border-t border-amber-200 pt-2">
                                    <div className="flex items-center justify-between text-[11px] text-amber-950">
                                        <span>
                                            Terbaca: <strong>{oldPreview.mk_nama || 'Dokumen RPS Lama'}</strong> (
                                            {oldPreview.weeks.length} pertemuan)
                                        </span>
                                        <span className="rounded bg-white px-1.5 py-0.5 font-semibold text-amber-900">
                                            {oldPreview.unique_bahan_kajians.length} BK
                                        </span>
                                    </div>
                                    <label className="flex items-center gap-1.5 text-[11px] font-medium text-amber-950">
                                        <input
                                            type="checkbox"
                                            checked={form.data.use_old_rps_bk}
                                            onChange={(e) => form.setData('use_old_rps_bk', e.target.checked)}
                                            className="rounded border-amber-400"
                                        />
                                        Gabungkan & perkuat Bahan Kajian RPS lama ke RPS baru
                                    </label>
                                    <div className="max-h-44 space-y-1.5 overflow-y-auto rounded border border-amber-200 bg-white p-2 text-[11px]">
                                        {oldPreview.weeks.filter((w) => w.bahan_kajian.trim()).length > 0 ? (
                                            oldPreview.weeks
                                                .filter((w) => w.bahan_kajian.trim())
                                                .map((w, idx) => (
                                                    <div
                                                        key={`${w.minggu_ke}-${idx}`}
                                                        className="border-b border-slate-100 pb-1 last:border-b-0"
                                                    >
                                                        <span className="font-semibold text-blue-900">
                                                            Minggu {w.minggu_ke}:
                                                        </span>{' '}
                                                        <span className="text-slate-700">{w.bahan_kajian}</span>
                                                    </div>
                                                ))
                                        ) : (
                                            <p className="text-slate-500">
                                                Tabel mingguan tidak ditemukan pada file DOCX ini.
                                            </p>
                                        )}
                                    </div>
                                </div>
                            )}
                        </div>

                        <label className="flex items-start gap-2 rounded-lg border border-blue-200 bg-blue-50/70 p-3 text-xs text-blue-950">
                            <input
                                type="checkbox"
                                checked={form.data.auto_generate}
                                onChange={(e) => form.setData('auto_generate', e.target.checked)}
                                className="mt-0.5 rounded border-slate-300"
                            />
                            <span>
                                <strong>Auto-Generate Inovatif:</strong> Isi bahan kajian terstruktur poin & studi
                                kasus, pustaka web, komposisi bobot 100%, rubrik penilaian, serta rencana 16 minggu.
                            </span>
                        </label>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="w-full rounded-lg bg-blue-900 px-4 py-2.5 text-xs font-semibold text-white hover:bg-blue-800 disabled:opacity-60"
                        >
                            {form.processing ? 'Menyusun RPS...' : '+ Buat Dokumen RPS'}
                        </button>
                    </div>
                </form>

                <section className="rounded-xl border border-slate-200 bg-white p-5 lg:col-span-2">
                    <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-base font-semibold text-slate-900">
                            Daftar Dokumen RPS ({filteredList.length})
                        </h2>
                        <div className="flex flex-wrap gap-1.5 text-xs">
                            <button
                                type="button"
                                onClick={() => setSemFilter('all')}
                                className={`rounded-lg px-3 py-1.5 font-semibold ${
                                    semFilter === 'all'
                                        ? 'bg-slate-900 text-white'
                                        : 'border border-slate-200 text-slate-700 hover:bg-slate-100'
                                }`}
                            >
                                Semua ({rps_list.length})
                            </button>
                            <button
                                type="button"
                                onClick={() => setSemFilter('Ganjil')}
                                className={`rounded-lg px-3 py-1.5 font-semibold ${
                                    semFilter === 'Ganjil'
                                        ? 'bg-indigo-700 text-white'
                                        : 'border border-slate-200 text-slate-700 hover:bg-slate-100'
                                }`}
                            >
                                Ganjil · SOJ ({ganjilCount})
                            </button>
                            <button
                                type="button"
                                onClick={() => setSemFilter('Genap')}
                                className={`rounded-lg px-3 py-1.5 font-semibold ${
                                    semFilter === 'Genap'
                                        ? 'bg-emerald-700 text-white'
                                        : 'border border-slate-200 text-slate-700 hover:bg-slate-100'
                                }`}
                            >
                                Genap · Multimedia ({genapCount})
                            </button>
                        </div>
                    </div>

                    <div className="space-y-3">
                        {filteredList.map((r) => {
                            const isGanjil = r.semester_label.toLowerCase() === 'ganjil';
                            return (
                                <div
                                    key={r.id}
                                    className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-slate-200 p-4 transition hover:border-blue-300"
                                >
                                    <div>
                                        <div className="flex flex-wrap items-center gap-2">
                                            <span className="rounded bg-blue-900 px-2 py-0.5 text-xs font-bold text-white">
                                                {r.mk_kode}
                                            </span>
                                            <span
                                                className={`rounded px-2 py-0.5 text-[11px] font-bold ${
                                                    isGanjil
                                                        ? 'bg-indigo-100 text-indigo-900'
                                                        : 'bg-teal-100 text-teal-900'
                                                }`}
                                            >
                                                {r.semester_label}
                                            </span>
                                            <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px] font-medium text-slate-700">
                                                Sem {r.semester} · {r.sks} SKS ({r.sks_teori ?? 1}T/{r.sks_praktik ?? 1}
                                                P)
                                            </span>
                                            <span className="rounded bg-slate-100 px-2 py-0.5 text-[11px] text-slate-600">
                                                {r.minggu_count ?? 0} mg · {r.rubrik_count ?? 0} rubrik
                                            </span>
                                            <span
                                                className={`rounded px-2 py-0.5 text-[11px] font-semibold uppercase ${
                                                    r.status === 'final'
                                                        ? 'bg-emerald-100 text-emerald-800'
                                                        : 'bg-amber-100 text-amber-800'
                                                }`}
                                            >
                                                {r.status}
                                            </span>
                                        </div>
                                        <h3 className="mt-1.5 text-sm font-bold text-slate-900">{r.mk_nama}</h3>
                                        <p className="mt-0.5 text-xs text-slate-500">
                                            Template: <strong>{r.template_filename ?? r.template_nama}</strong> ·{' '}
                                            {r.tahun_ajaran} · Rev {r.revisi_ke}
                                        </p>
                                    </div>

                                    <div className="flex flex-wrap items-center gap-2">
                                        <button
                                            type="button"
                                            onClick={() => router.post(`/rps/${r.id}/sync-template`)}
                                            className="rounded-lg border border-slate-200 px-2.5 py-1.5 text-[11px] font-medium text-slate-600 hover:bg-slate-100"
                                        >
                                            Sesuaikan Template
                                        </button>
                                        <a
                                            href={`/rps/${r.id}/export-docx`}
                                            className="rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                                        >
                                            Download .DOCX
                                        </a>
                                        <Link
                                            href={`/rps/${r.id}`}
                                            className="rounded-lg bg-blue-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-800"
                                        >
                                            Buka Editor →
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                if (confirm(`Hapus dokumen RPS ${r.mk_nama}?`)) {
                                                    router.delete(`/rps/${r.id}`);
                                                }
                                            }}
                                            className="rounded-lg border border-red-200 px-2.5 py-1.5 text-xs font-semibold text-red-600 hover:bg-red-50"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </div>
                            );
                        })}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}

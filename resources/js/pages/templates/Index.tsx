import { router, useForm } from '@inertiajs/react';
import { type FormEvent, useEffect, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';

interface DetectedTable {
    index: number;
    rows: number;
    cols: number;
    headers: string[];
    kind: string;
    title?: string | null;
    sample_rows: string[][];
}

interface CoverAnalysis {
    has_cover_page: boolean;
    has_cover_table: boolean;
    cover_lines: string[];
    detected_institusi?: string | null;
    detected_jurusan?: string | null;
    detected_prodi?: string | null;
    detected_mk_title?: string | null;
    detected_penyusun?: string | null;
    detected_tahun?: string | null;
    required_cover_fields: string[];
}

interface TemplateFieldSpec {
    key: string;
    label: string;
    source: string;
    required: boolean;
}

interface TemplatePenilaianSpec {
    kategori: string;
    bentuk_penilaian: string;
    komponen: string;
    bobot_persen: number;
    keterangan: string;
}

interface TemplateRubricSpec {
    tipe: string;
    judul: string;
    teknik_penilaian: string;
    columns: string[];
}

interface AnalyzedTemplate {
    semester_type?: string;
    evaluation_mode: string;
    has_cover_page: boolean;
    has_rubrik_sikap: boolean;
    has_kisi_soal: boolean;
    has_rubrik_praktikum: boolean;
    has_komponen_checklist: boolean;
    weekly_columns: string[];
    sections: string[];
    headings: string[];
    cover_analysis?: CoverAnalysis;
    required_fields?: TemplateFieldSpec[];
    default_penilaians?: TemplatePenilaianSpec[];
    rubric_specs?: TemplateRubricSpec[];
    tables: DetectedTable[];
}

interface RpsTemplate {
    id: number;
    nama: string;
    kode: string;
    versi_label: string;
    semester_type: string;
    deskripsi?: string | null;
    source_filename?: string | null;
    is_default: boolean;
    schema_json: AnalyzedTemplate;
}

export default function TemplatesIndex({ templates }: { templates: RpsTemplate[] }) {
    const [selected, setSelected] = useState<RpsTemplate | null>(templates[0] ?? null);
    const [editing, setEditing] = useState(false);

    const uploadForm = useForm<{
        nama: string;
        versi_label: string;
        semester_type: string;
        deskripsi: string;
        template_file: File | null;
    }>({
        nama: '',
        versi_label: 'RPS Custom 2026',
        semester_type: 'genap',
        deskripsi: '',
        template_file: null,
    });

    const editForm = useForm<{
        nama: string;
        versi_label: string;
        semester_type: string;
        deskripsi: string;
        schema_json: AnalyzedTemplate;
    }>({
        nama: selected?.nama ?? '',
        versi_label: selected?.versi_label ?? '',
        semester_type: selected?.semester_type ?? 'umum',
        deskripsi: selected?.deskripsi ?? '',
        schema_json: selected?.schema_json ?? {
            evaluation_mode: 'formatif_sumatif',
            has_cover_page: true,
            has_rubrik_sikap: false,
            has_kisi_soal: false,
            has_rubrik_praktikum: false,
            has_komponen_checklist: false,
            weekly_columns: [],
            sections: [],
            headings: [],
            tables: [],
        },
    });

    useEffect(() => {
        if (!selected) return;
        const fresh = templates.find((t) => t.id === selected.id) ?? selected;
        setSelected(fresh);
        editForm.setData({
            nama: fresh.nama,
            versi_label: fresh.versi_label,
            semester_type: fresh.semester_type ?? fresh.schema_json?.semester_type ?? 'umum',
            deskripsi: fresh.deskripsi ?? '',
            schema_json: fresh.schema_json,
        });
    }, [templates, selected?.id]);

    const submitUpload = (e: FormEvent) => {
        e.preventDefault();
        uploadForm.post('/templates', {
            forceFormData: true,
            onSuccess: () => uploadForm.reset(),
        });
    };

    const submitEdit = (e: FormEvent) => {
        e.preventDefault();
        if (!selected) return;
        editForm.put(`/templates/${selected.id}`, {
            preserveScroll: true,
            onSuccess: () => setEditing(false),
        });
    };

    const toggleRequiredField = (idx: number) => {
        const fields = [...(editForm.data.schema_json.required_fields ?? [])];
        if (!fields[idx]) return;
        fields[idx] = { ...fields[idx], required: !fields[idx].required };
        editForm.setData('schema_json', { ...editForm.data.schema_json, required_fields: fields });
    };

    return (
        <AppLayout
            title="Template Analyzer & Input Database RPS (.docx)"
            subtitle="Menganalisa cover dan seluruh tabel template RPS Ganjil, RPS Genap, atau unggahan .docx baru serta mengatur inputan wajib di database."
        >
            <div className="grid gap-6 lg:grid-cols-3">
                <div className="space-y-4">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-sm font-semibold text-slate-900">Daftar Template Teranalisa</h2>
                        <div className="space-y-2.5">
                            {templates.map((tpl) => {
                                const active = selected?.id === tpl.id;
                                return (
                                    <div
                                        key={tpl.id}
                                        onClick={() => {
                                            setSelected(tpl);
                                            setEditing(false);
                                        }}
                                        className={`cursor-pointer rounded-lg border p-3 transition ${
                                            active
                                                ? 'border-blue-600 bg-blue-50/60'
                                                : 'border-slate-200 hover:border-slate-300'
                                        }`}
                                    >
                                        <div className="flex items-center justify-between gap-2">
                                            <div className="flex items-center gap-1.5">
                                                <span className="text-xs font-bold text-blue-900">
                                                    {tpl.versi_label}
                                                </span>
                                                <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-slate-700">
                                                    {tpl.semester_type ?? tpl.schema_json?.semester_type ?? 'umum'}
                                                </span>
                                            </div>
                                            {tpl.is_default ? (
                                                <span className="rounded bg-emerald-100 px-2 py-0.5 text-[10px] font-bold uppercase text-emerald-800">
                                                    Default
                                                </span>
                                            ) : (
                                                <button
                                                    type="button"
                                                    onClick={(ev) => {
                                                        ev.stopPropagation();
                                                        router.post(`/templates/${tpl.id}/default`);
                                                    }}
                                                    className="text-[11px] font-semibold text-blue-700 hover:underline"
                                                >
                                                    Jadikan Default
                                                </button>
                                            )}
                                        </div>
                                        <p className="mt-1 text-sm font-semibold text-slate-900">{tpl.nama}</p>
                                        <p className="mt-0.5 text-xs text-slate-500">
                                            File: {tpl.source_filename ?? '-'} · Mode:{' '}
                                            {tpl.schema_json?.evaluation_mode}
                                        </p>
                                    </div>
                                );
                            })}
                        </div>
                    </section>

                    <form onSubmit={submitUpload} className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-sm font-semibold text-slate-900">
                            Unggah & Analisa Template Baru (.docx)
                        </h2>
                        <div className="space-y-3">
                            <input
                                placeholder="Nama Template (misal: RPS OBE Genap 2027)"
                                value={uploadForm.data.nama}
                                onChange={(e) => uploadForm.setData('nama', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                required
                            />
                            <div className="grid grid-cols-2 gap-2">
                                <input
                                    placeholder="Label Versi"
                                    value={uploadForm.data.versi_label}
                                    onChange={(e) => uploadForm.setData('versi_label', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                    required
                                />
                                <select
                                    value={uploadForm.data.semester_type}
                                    onChange={(e) => uploadForm.setData('semester_type', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                >
                                    <option value="ganjil">Semester Ganjil (PjBL)</option>
                                    <option value="genap">Semester Genap (Formatif/Sumatif)</option>
                                    <option value="umum">Umum</option>
                                </select>
                            </div>
                            <textarea
                                placeholder="Deskripsi singkat struktur template..."
                                value={uploadForm.data.deskripsi}
                                onChange={(e) => uploadForm.setData('deskripsi', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                rows={2}
                            />
                            <input
                                type="file"
                                accept=".docx"
                                onChange={(e) => uploadForm.setData('template_file', e.target.files?.[0] ?? null)}
                                className="w-full text-xs text-slate-600"
                                required
                            />
                            {uploadForm.errors.template_file && (
                                <p className="text-xs text-red-600">{uploadForm.errors.template_file}</p>
                            )}
                            <button
                                type="submit"
                                disabled={uploadForm.processing}
                                className="w-full rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800 disabled:opacity-60"
                            >
                                {uploadForm.processing ? 'Menganalisa Cover & Tabel...' : 'Analisa & Simpan Template'}
                            </button>
                        </div>
                    </form>
                </div>

                <section className="rounded-xl border border-slate-200 bg-white p-5 lg:col-span-2">
                    {selected ? (
                        <div className="space-y-5">
                            <div className="flex flex-wrap items-start justify-between gap-3 border-b border-slate-200 pb-4">
                                <div>
                                    <h2 className="text-base font-bold text-slate-900">{selected.nama}</h2>
                                    <p className="mt-1 text-xs text-slate-600">{selected.deskripsi}</p>
                                </div>
                                <div className="flex flex-wrap gap-2">
                                    <button
                                        type="button"
                                        onClick={() => router.post(`/templates/${selected.id}/reanalyze`)}
                                        className="rounded-lg border border-blue-200 bg-blue-50 px-3 py-1.5 text-xs font-semibold text-blue-900 hover:bg-blue-100"
                                    >
                                        Analisa Ulang DOCX
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setEditing((v) => !v)}
                                        className="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-800"
                                    >
                                        {editing ? 'Batal Edit Input DB' : 'Edit Inputan Template DB'}
                                    </button>
                                    {!selected.is_default && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                if (confirm('Hapus template ini?')) {
                                                    router.delete(`/templates/${selected.id}`);
                                                }
                                            }}
                                            className="rounded-lg border border-red-200 px-3 py-1.5 text-xs font-semibold text-red-600 hover:bg-red-50"
                                        >
                                            Hapus
                                        </button>
                                    )}
                                </div>
                            </div>

                            {editing && (
                                <form
                                    onSubmit={submitEdit}
                                    className="space-y-4 rounded-xl border border-blue-200 bg-blue-50/40 p-4 text-xs"
                                >
                                    <h3 className="font-bold text-blue-950">
                                        Inputan & Konfigurasi Template di Database
                                    </h3>
                                    <div className="grid gap-3 sm:grid-cols-3">
                                        <input
                                            value={editForm.data.nama}
                                            onChange={(e) => editForm.setData('nama', e.target.value)}
                                            placeholder="Nama Template"
                                            className="rounded border border-slate-300 bg-white px-2.5 py-1.5"
                                            required
                                        />
                                        <input
                                            value={editForm.data.versi_label}
                                            onChange={(e) => editForm.setData('versi_label', e.target.value)}
                                            placeholder="Versi Label"
                                            className="rounded border border-slate-300 bg-white px-2.5 py-1.5"
                                            required
                                        />
                                        <select
                                            value={editForm.data.semester_type}
                                            onChange={(e) => editForm.setData('semester_type', e.target.value)}
                                            className="rounded border border-slate-300 bg-white px-2.5 py-1.5"
                                        >
                                            <option value="ganjil">Semester Ganjil</option>
                                            <option value="genap">Semester Genap</option>
                                            <option value="umum">Umum</option>
                                        </select>
                                    </div>
                                    <div className="grid gap-3 sm:grid-cols-2">
                                        <div>
                                            <label className="mb-1 block font-semibold text-slate-700">
                                                Mode Penilaian
                                            </label>
                                            <select
                                                value={editForm.data.schema_json.evaluation_mode}
                                                onChange={(e) =>
                                                    editForm.setData('schema_json', {
                                                        ...editForm.data.schema_json,
                                                        evaluation_mode: e.target.value,
                                                    })
                                                }
                                                className="w-full rounded border border-slate-300 bg-white px-2.5 py-1.5"
                                            >
                                                <option value="pjbl_komponen">
                                                    pjbl_komponen (RPS Ganjil — PjBL & Kognitif)
                                                </option>
                                                <option value="formatif_sumatif">
                                                    formatif_sumatif (RPS Genap — Formatif/Sumatif + Rubrik)
                                                </option>
                                            </select>
                                        </div>
                                        <div>
                                            <label className="mb-1 block font-semibold text-slate-700">Deskripsi</label>
                                            <input
                                                value={editForm.data.deskripsi}
                                                onChange={(e) => editForm.setData('deskripsi', e.target.value)}
                                                className="w-full rounded border border-slate-300 bg-white px-2.5 py-1.5"
                                            />
                                        </div>
                                    </div>

                                    <div className="flex flex-wrap gap-4">
                                        {(
                                            [
                                                ['has_cover_page', 'Halaman Cover'],
                                                ['has_komponen_checklist', 'Checklist Komponen x CPMK'],
                                                ['has_rubrik_sikap', 'Rubrik Sikap'],
                                                ['has_kisi_soal', 'Kisi-kisi Tugas/UTS/UAS'],
                                                ['has_rubrik_praktikum', 'Rubrik Praktikum'],
                                            ] as const
                                        ).map(([key, label]) => (
                                            <label key={key} className="flex items-center gap-1.5 font-medium">
                                                <input
                                                    type="checkbox"
                                                    checked={Boolean(editForm.data.schema_json[key])}
                                                    onChange={(e) =>
                                                        editForm.setData('schema_json', {
                                                            ...editForm.data.schema_json,
                                                            [key]: e.target.checked,
                                                        })
                                                    }
                                                />
                                                {label}
                                            </label>
                                        ))}
                                    </div>

                                    <div>
                                        <p className="mb-1.5 font-semibold text-slate-700">
                                            Centang Inputan Wajib Cover & Tabel di Form RPS:
                                        </p>
                                        <div className="grid gap-1.5 sm:grid-cols-2">
                                            {(editForm.data.schema_json.required_fields ?? []).map((f, idx) => (
                                                <label
                                                    key={f.key}
                                                    className="flex items-center gap-2 rounded border border-slate-200 bg-white px-2.5 py-1.5"
                                                >
                                                    <input
                                                        type="checkbox"
                                                        checked={f.required}
                                                        onChange={() => toggleRequiredField(idx)}
                                                    />
                                                    <span>
                                                        <strong>[{f.source}]</strong> {f.label}
                                                    </span>
                                                </label>
                                            ))}
                                        </div>
                                    </div>

                                    <button
                                        type="submit"
                                        disabled={editForm.processing}
                                        className="rounded-lg bg-blue-900 px-4 py-2 font-semibold text-white hover:bg-blue-800"
                                    >
                                        {editForm.processing ? 'Menyimpan...' : 'Simpan Inputan Template ke Database'}
                                    </button>
                                </form>
                            )}

                            <div className="grid gap-3 sm:grid-cols-4">
                                <div className="rounded-lg bg-slate-50 p-3">
                                    <p className="text-[11px] uppercase text-slate-500">Semester / Jenis</p>
                                    <p className="mt-1 text-sm font-bold uppercase text-blue-900">
                                        {selected.semester_type ?? selected.schema_json.semester_type ?? '-'}
                                    </p>
                                </div>
                                <div className="rounded-lg bg-slate-50 p-3">
                                    <p className="text-[11px] uppercase text-slate-500">Mode Penilaian</p>
                                    <p className="mt-1 text-sm font-bold text-slate-900">
                                        {selected.schema_json.evaluation_mode}
                                    </p>
                                </div>
                                <div className="rounded-lg bg-slate-50 p-3">
                                    <p className="text-[11px] uppercase text-slate-500">Jumlah Tabel DOCX</p>
                                    <p className="mt-1 text-sm font-bold text-slate-900">
                                        {selected.schema_json.tables?.length ?? 0} tabel
                                    </p>
                                </div>
                                <div className="rounded-lg bg-slate-50 p-3">
                                    <p className="text-[11px] uppercase text-slate-500">Inputan Teranalisa</p>
                                    <p className="mt-1 text-sm font-bold text-emerald-700">
                                        {selected.schema_json.required_fields?.length ?? 0} field
                                    </p>
                                </div>
                            </div>

                            {selected.schema_json.cover_analysis && (
                                <div className="rounded-lg border border-slate-200 bg-slate-50/70 p-4">
                                    <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-700">
                                        Hasil Analisa Cover Template
                                    </h3>
                                    <div className="grid gap-2 text-xs sm:grid-cols-3">
                                        <div>
                                            <span className="text-slate-500">MK Contoh:</span>{' '}
                                            <strong>
                                                {selected.schema_json.cover_analysis.detected_mk_title ?? '-'}
                                            </strong>
                                        </div>
                                        <div>
                                            <span className="text-slate-500">Penyusun Contoh:</span>{' '}
                                            <strong>
                                                {selected.schema_json.cover_analysis.detected_penyusun ?? '-'}
                                            </strong>
                                        </div>
                                        <div>
                                            <span className="text-slate-500">Tahun / Tabel Cover:</span>{' '}
                                            <strong>
                                                {selected.schema_json.cover_analysis.detected_tahun ?? '-'} ·{' '}
                                                {selected.schema_json.cover_analysis.has_cover_table
                                                    ? 'Ada Tabel Cover Prodi/Jurusan'
                                                    : 'Cover Paragraf'}
                                            </strong>
                                        </div>
                                    </div>
                                </div>
                            )}

                            {(selected.schema_json.required_fields?.length ?? 0) > 0 && (
                                <div>
                                    <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                        Checklist Inputan Cover & Tabel yang Harus Dipenuhi RPS
                                    </h3>
                                    <div className="flex flex-wrap gap-1.5">
                                        {selected.schema_json.required_fields?.map((f) => (
                                            <span
                                                key={f.key}
                                                className={`rounded-full px-2.5 py-1 text-[11px] font-medium ring-1 ${
                                                    f.required
                                                        ? 'bg-emerald-50 text-emerald-900 ring-emerald-200'
                                                        : 'bg-slate-50 text-slate-600 ring-slate-200'
                                                }`}
                                            >
                                                [{f.source}] {f.label}
                                            </span>
                                        ))}
                                    </div>
                                </div>
                            )}

                            <div>
                                <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                    Struktur Tabel Hasil Analisa OOXML
                                </h3>
                                <div className="space-y-2.5">
                                    {selected.schema_json.tables?.map((tbl) => (
                                        <div key={tbl.index} className="rounded-lg border border-slate-200 p-3">
                                            <div className="flex items-center justify-between text-xs">
                                                <span className="font-bold text-slate-900">
                                                    Tabel #{tbl.index + 1} · {tbl.kind}
                                                    {tbl.title ? ` (${tbl.title})` : ''}
                                                </span>
                                                <span className="text-slate-500">
                                                    {tbl.rows} baris × {tbl.cols} kolom
                                                </span>
                                            </div>
                                            {tbl.headers.length > 0 && (
                                                <p className="mt-1 text-xs text-slate-600">
                                                    Header: {tbl.headers.filter(Boolean).join(' | ')}
                                                </p>
                                            )}
                                        </div>
                                    ))}
                                </div>
                            </div>
                        </div>
                    ) : (
                        <p className="text-sm text-slate-500">Pilih template untuk melihat hasil analisa.</p>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}

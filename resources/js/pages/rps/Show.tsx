import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { AuthUser } from '../../lib/csrf';

interface Cpl {
    id: number;
    kode: string;
    deskripsi: string;
}

interface Cpmk {
    id: number;
    kode: string;
    deskripsi: string;
}

interface SubCpmk {
    id: number;
    kode: string;
    uraian: string;
}

type RpsMinggu = {
    id?: number;
    minggu_ke: string;
    is_ujian: boolean;
    kemampuan_akhir: string;
    bahan_kajian: string | null;
    bentuk_pembelajaran: string | null;
    metode_pembelajaran: string | null;
    modalitas: string | null;
    alokasi_waktu: string | null;
    pengalaman_belajar: string | null;
    kriteria_penilaian: string | null;
    indikator_penilaian: string | null;
    bobot_persen: number;
    bobot_mingguan_json?: { bobot?: number; label?: string };
    referensi: string | null;
};

type RpsPenilaian = {
    id?: number;
    cpmk_id?: number | null;
    kategori: string;
    bentuk_penilaian: string;
    komponen: string;
    bobot_persen: number;
    keterangan?: string | null;
};

interface RpsRubrik {
    id: number;
    tipe: string;
    judul: string;
    teknik_penilaian?: string | null;
    items_json: Record<string, string | number>[];
}

interface TemplateFieldSpec {
    key: string;
    label: string;
    source: string;
    required: boolean;
}

interface TemplateRubricSpec {
    tipe: string;
    judul: string;
    teknik_penilaian: string;
    columns: string[];
    default_items: Record<string, string | number>[];
}

interface RpsTemplate {
    id: number;
    nama: string;
    kode: string;
    versi_label: string;
    semester_type?: string;
    schema_json: {
        evaluation_mode?: string;
        has_rubrik_sikap?: boolean;
        has_kisi_soal?: boolean;
        has_rubrik_praktikum?: boolean;
        has_komponen_checklist?: boolean;
        required_fields?: TemplateFieldSpec[];
        rubric_specs?: TemplateRubricSpec[];
    };
}

interface RpsShowProps {
    prodi: { institusi: string; nama: string; jurusan: string } | null;
    rps: {
        id: number;
        rps_template_id: number;
        tahun_ajaran: string;
        semester_label: string;
        revisi_ke: string;
        tanggal_pengesahan?: string | null;
        penyusun_rps?: string | null;
        tahun_cover?: string | null;
        koordinator_mk?: string | null;
        dosen_pengampu?: string | null;
        koordinator_prodi?: string | null;
        deskripsi_mk?: string | null;
        tujuan_mk?: string | null;
        pustaka_utama?: string | null;
        pustaka_pendukung?: string | null;
        media_pembelajaran?: string | null;
        team_teaching?: string | null;
        status: string;
    };
    mk: {
        id: number;
        kode: string;
        nama: string;
        sks: number;
        sks_teori: number;
        sks_praktik: number;
        semester: number;
    };
    template: RpsTemplate;
    templates: RpsTemplate[];
    cpls: Cpl[];
    cpmks: Cpmk[];
    sub_cpmks: SubCpmk[];
    minggus: RpsMinggu[];
    penilaians: RpsPenilaian[];
    rubriks: RpsRubrik[];
    moduls: { id: number; pertemuan_ke: number; judul: string; jenis: string }[];
    bahans: { id: number; judul: string; tipe: string }[];
    users?: AuthUser[];
}

export default function RpsShow({
    prodi,
    rps,
    mk,
    template,
    templates,
    cpls,
    cpmks,
    sub_cpmks,
    minggus,
    penilaians,
    rubriks,
    moduls,
    bahans,
    users = [],
}: RpsShowProps) {
    const [tab, setTab] = useState<'identitas' | 'mingguan' | 'penilaian' | 'rubrik' | 'pratinjau'>('identitas');
    const [mingguRows, setMingguRows] = useState<RpsMinggu[]>(minggus);

    const findUserByName = (nama?: string | null): AuthUser | undefined => {
        const clean = nama?.trim().toLowerCase() ?? '';
        if (!clean) return undefined;
        return users.find((u) => {
            const full = u.name.trim().toLowerCase();
            const base = (u.name.split(',')[0] ?? u.name).trim().toLowerCase();
            return full === clean || base === clean || clean.includes(base) || full.includes(clean);
        });
    };

    const splitSignerNames = (raw?: string | null): string[] => {
        if (!raw) return [];
        return raw
            .split(/[;\n]+/)
            .map((s) => s.trim())
            .filter(Boolean);
    };

    const renderSignerCell = (rawName?: string | null, fallbackName?: string | null, showTtd = true) => {
        const directNames = splitSignerNames(rawName);
        const names = directNames.length > 0 ? directNames : splitSignerNames(fallbackName);
        if (names.length === 0) {
            return <span className="block text-center text-slate-500">-</span>;
        }
        return (
            <div className="flex flex-col items-center gap-2 text-center">
                {names.map((person, idx) => {
                    const matched = showTtd ? findUserByName(person) : undefined;
                    return (
                        <div key={`${person}-${idx}`} className="flex flex-col items-center gap-0.5">
                            {matched?.ttd_path && (
                                <img
                                    src={`/users/${matched.id}/ttd`}
                                    alt={`TTD ${matched.name}`}
                                    className="h-10 max-w-28 object-contain"
                                />
                            )}
                            <span>{person}</span>
                        </div>
                    );
                })}
            </div>
        );
    };
    const [penilaianRows, setPenilaianRows] = useState<RpsPenilaian[]>(penilaians);
    const [rubrikRows, setRubrikRows] = useState<RpsRubrik[]>(rubriks);
    const [savingMinggu, setSavingMinggu] = useState(false);
    const [savingPenilaian, setSavingPenilaian] = useState(false);
    const [savingRubrikTipe, setSavingRubrikTipe] = useState<string | null>(null);
    const [autoGenerating, setAutoGenerating] = useState(false);

    const metaForm = useForm({
        rps_template_id: rps.rps_template_id,
        tahun_ajaran: rps.tahun_ajaran,
        semester_label: rps.semester_label,
        revisi_ke: rps.revisi_ke,
        tanggal_pengesahan: rps.tanggal_pengesahan ?? '',
        penyusun_rps: rps.penyusun_rps ?? rps.dosen_pengampu ?? '',
        tahun_cover: rps.tahun_cover ?? '2026',
        koordinator_mk: rps.koordinator_mk ?? '',
        dosen_pengampu: rps.dosen_pengampu ?? '',
        koordinator_prodi: rps.koordinator_prodi ?? '',
        deskripsi_mk: rps.deskripsi_mk ?? '',
        tujuan_mk: rps.tujuan_mk ?? '',
        pustaka_utama: rps.pustaka_utama ?? '',
        pustaka_pendukung: rps.pustaka_pendukung ?? '',
        media_pembelajaran: rps.media_pembelajaran ?? '',
        team_teaching: rps.team_teaching ?? '',
        status: rps.status,
    });

    const totalBobotPenilaian = penilaianRows.reduce((acc, r) => acc + Number(r.bobot_persen || 0), 0);
    const evalMode = template.schema_json?.evaluation_mode ?? 'formatif_sumatif';
    const requiredFields = template.schema_json?.required_fields ?? [];
    const rubricSpecs = template.schema_json?.rubric_specs ?? [];

    const checkFieldFulfilled = (key: string): boolean => {
        if (key === 'penyusun_rps') return Boolean(metaForm.data.penyusun_rps.trim());
        if (key === 'tahun_cover') return Boolean(metaForm.data.tahun_cover.trim());
        if (key === 'revisi_ke') return Boolean(metaForm.data.revisi_ke.trim());
        if (key === 'tanggal_pengesahan') return Boolean(metaForm.data.tanggal_pengesahan.trim());
        if (key === 'koordinator_mk') return Boolean(metaForm.data.koordinator_mk.trim());
        if (key === 'dosen_pengampu') return Boolean(metaForm.data.dosen_pengampu.trim());
        if (key === 'koordinator_prodi') return Boolean(metaForm.data.koordinator_prodi.trim());
        if (key === 'deskripsi_mk') return Boolean(metaForm.data.deskripsi_mk.trim());
        if (key === 'tujuan_mk') return Boolean(metaForm.data.tujuan_mk.trim());
        if (key === 'pustaka_utama') return Boolean(metaForm.data.pustaka_utama.trim());
        if (key === 'media_pembelajaran') return Boolean(metaForm.data.media_pembelajaran.trim());
        if (key === 'cpl_cpmk_sub') return cpls.length > 0 && cpmks.length > 0 && sub_cpmks.length > 0;
        if (key === 'rencana_mingguan') return mingguRows.length >= 10;
        if (key === 'komposisi_penilaian') return Math.abs(totalBobotPenilaian - 100) <= 0.5;
        if (key.startsWith('rubrik_')) {
            const tipe = key.replace('rubrik_', '');
            return rubrikRows.some((rb) => rb.tipe === tipe && rb.items_json.length > 0);
        }
        return true;
    };

    const requiredOnly = requiredFields.filter((f) => f.required);
    const missingFields = requiredOnly.filter((f) => !checkFieldFulfilled(f.key));

    const saveRubrik = (rb: RpsRubrik) => {
        setSavingRubrikTipe(rb.tipe);
        router.post(
            `/rps/${rps.id}/rubriks`,
            {
                tipe: rb.tipe,
                judul: rb.judul,
                teknik_penilaian: rb.teknik_penilaian ?? '',
                items_json: rb.items_json,
            },
            {
                preserveScroll: true,
                onFinish: () => setSavingRubrikTipe(null),
            },
        );
    };

    const initRubrikFromSpec = (spec: TemplateRubricSpec) => {
        const nextRubrik: RpsRubrik = {
            id: Date.now(),
            tipe: spec.tipe,
            judul: spec.judul,
            teknik_penilaian: spec.teknik_penilaian,
            items_json: spec.default_items ?? [],
        };
        setRubrikRows((prev) => [...prev, nextRubrik]);
        saveRubrik(nextRubrik);
    };

    const submitMeta = (e: FormEvent) => {
        e.preventDefault();
        metaForm.put(`/rps/${rps.id}`, { preserveScroll: true });
    };

    const handleAutoGenerate = () => {
        setAutoGenerating(true);
        router.post(
            `/rps/${rps.id}/auto-generate`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setAutoGenerating(false),
            },
        );
    };

    const saveMinggus = () => {
        setSavingMinggu(true);
        router.post(
            `/rps/${rps.id}/minggus`,
            { items: mingguRows },
            {
                preserveScroll: true,
                onFinish: () => setSavingMinggu(false),
            },
        );
    };

    const savePenilaians = () => {
        setSavingPenilaian(true);
        router.post(
            `/rps/${rps.id}/penilaians`,
            { items: penilaianRows },
            {
                preserveScroll: true,
                onFinish: () => setSavingPenilaian(false),
            },
        );
    };

    const addWeek = () => {
        setMingguRows((prev) => [
            ...prev,
            {
                minggu_ke: String(prev.length + 1),
                is_ujian: false,
                kemampuan_akhir: '',
                bahan_kajian: '',
                bentuk_pembelajaran: 'Kuliah & Praktikum',
                metode_pembelajaran: 'Case Method',
                modalitas: 'Luring',
                alokasi_waktu: '1x3x50 menit, 1x3x60 menit',
                pengalaman_belajar: '',
                kriteria_penilaian: '',
                indikator_penilaian: '',
                bobot_persen: 5,
                referensi: '[1]',
            },
        ]);
    };

    const addPenilaian = () => {
        setPenilaianRows((prev) => [
            ...prev,
            {
                cpmk_id: cpmks[0]?.id ?? null,
                kategori: evalMode === 'pjbl_komponen' ? 'Project Base Learning' : 'Kuliah',
                bentuk_penilaian: evalMode === 'pjbl_komponen' ? 'Observasi' : 'Sumatif',
                komponen: 'Komponen Baru',
                bobot_persen: 0,
                keterangan: '',
            },
        ]);
    };

    return (
        <AppLayout
            title={`RPS: ${mk.nama} (${mk.kode})`}
            subtitle={`Semester ${mk.semester} · ${mk.sks} SKS (${mk.sks_teori}T/${mk.sks_praktik}P) · Template: ${template.versi_label}`}
            actions={
                <>
                    <button
                        type="button"
                        onClick={handleAutoGenerate}
                        disabled={autoGenerating}
                        className="rounded-lg bg-emerald-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-600 disabled:opacity-60"
                    >
                        {autoGenerating ? 'Mengisi Otomatis...' : 'Auto-Generate RPS (Web + OBE)'}
                    </button>
                    <a
                        href={`/rps/${rps.id}/export-docx`}
                        className="rounded-lg bg-blue-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-blue-800"
                    >
                        Export .DOCX
                    </a>
                    <button
                        type="button"
                        onClick={() => {
                            setTab('pratinjau');
                            setTimeout(() => window.print(), 200);
                        }}
                        className="rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                    >
                        Cetak PDF
                    </button>
                    <button
                        type="button"
                        onClick={() => {
                            if (confirm(`Hapus dokumen RPS ${mk.nama}?`)) {
                                router.delete(`/rps/${rps.id}`);
                            }
                        }}
                        className="rounded-lg border border-red-200 bg-white px-3 py-1.5 text-xs font-semibold text-red-600 hover:bg-red-50"
                    >
                        Hapus RPS
                    </button>
                </>
            }
        >
            <div className="no-print mb-5 flex flex-wrap gap-2">
                {[
                    { id: 'identitas', label: '1. Identitas & CPL/CPMK' },
                    { id: 'mingguan', label: `2. Rencana Mingguan (${mingguRows.length})` },
                    { id: 'penilaian', label: `3. Bobot Penilaian (${totalBobotPenilaian.toFixed(0)}%)` },
                    { id: 'rubrik', label: `4. Rubrik & Kisi-Kisi (${rubrikRows.length})` },
                    { id: 'pratinjau', label: '5. Pratinjau Cetak Resmi' },
                ].map((item) => (
                    <button
                        key={item.id}
                        type="button"
                        onClick={() => setTab(item.id as typeof tab)}
                        className={`rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                            tab === item.id
                                ? 'bg-blue-900 text-white'
                                : 'border border-slate-200 bg-white text-slate-700 hover:bg-slate-100'
                        }`}
                    >
                        {item.label}
                    </button>
                ))}
            </div>

            {requiredOnly.length > 0 && (
                <div
                    className={`no-print mb-5 rounded-xl border px-4 py-3 text-xs ${
                        missingFields.length === 0
                            ? 'border-emerald-200 bg-emerald-50/70 text-emerald-900'
                            : 'border-amber-200 bg-amber-50/80 text-amber-950'
                    }`}
                >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <span className="font-semibold">
                            Kesesuaian Template ({template.versi_label}): {requiredOnly.length - missingFields.length} /{' '}
                            {requiredOnly.length} inputan cover & tabel terpenuhi
                        </span>
                        {missingFields.length > 0 && (
                            <span className="text-[11px] font-medium text-amber-800">
                                Belum lengkap: {missingFields.map((f) => f.label).join(', ')}
                            </span>
                        )}
                    </div>
                </div>
            )}

            {tab === 'identitas' && (
                <div className="grid gap-6 lg:grid-cols-3">
                    <form
                        onSubmit={submitMeta}
                        className="space-y-4 rounded-xl border border-slate-200 bg-white p-5 lg:col-span-2"
                    >
                        <h2 className="text-base font-semibold text-slate-900">Identitas, Pengesahan & Pustaka RPS</h2>
                        <div className="grid gap-3 sm:grid-cols-3">
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Template RPS</label>
                                <select
                                    value={metaForm.data.rps_template_id}
                                    onChange={(e) => metaForm.setData('rps_template_id', Number(e.target.value))}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                >
                                    {templates.map((t) => (
                                        <option key={t.id} value={t.id}>
                                            {t.versi_label} — {t.nama}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Tahun Ajaran</label>
                                <input
                                    value={metaForm.data.tahun_ajaran}
                                    onChange={(e) => metaForm.setData('tahun_ajaran', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Status</label>
                                <select
                                    value={metaForm.data.status}
                                    onChange={(e) => metaForm.setData('status', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                >
                                    <option value="draft">Draft</option>
                                    <option value="final">Final / Disahkan</option>
                                </select>
                            </div>
                        </div>

                        <div className="grid gap-3 sm:grid-cols-3">
                            <div>
                                <div className="mb-1 flex items-center justify-between gap-2">
                                    <label className="block text-xs font-medium text-slate-600">
                                        Penyusun RPS (Cover & Pengesahan)
                                    </label>
                                    {findUserByName(metaForm.data.penyusun_rps)?.ttd_path && (
                                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700">
                                            TTD siap
                                        </span>
                                    )}
                                </div>
                                {users.length > 0 && (
                                    <select
                                        value=""
                                        onChange={(e) => {
                                            if (e.target.value) metaForm.setData('penyusun_rps', e.target.value);
                                        }}
                                        className="mb-1.5 w-full rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-[11px] text-slate-700"
                                    >
                                        <option value="">— Pilih dari pengguna terdaftar —</option>
                                        {users.map((u) => (
                                            <option key={u.id} value={u.name}>
                                                {u.name}
                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                            </option>
                                        ))}
                                    </select>
                                )}
                                <input
                                    placeholder="Nama Tim Penyusun RPS"
                                    value={metaForm.data.penyusun_rps}
                                    onChange={(e) => metaForm.setData('penyusun_rps', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Tahun Cover</label>
                                <input
                                    placeholder="2025 / 2026"
                                    value={metaForm.data.tahun_cover}
                                    onChange={(e) => metaForm.setData('tahun_cover', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">
                                    Revisi Ke & Tgl Pengesahan
                                </label>
                                <div className="grid grid-cols-3 gap-1.5">
                                    <input
                                        placeholder="00"
                                        value={metaForm.data.revisi_ke}
                                        onChange={(e) => metaForm.setData('revisi_ke', e.target.value)}
                                        className="rounded-lg border border-slate-300 px-2 py-2 text-xs"
                                    />
                                    <input
                                        placeholder="20 Feb 2026"
                                        value={metaForm.data.tanggal_pengesahan}
                                        onChange={(e) => metaForm.setData('tanggal_pengesahan', e.target.value)}
                                        className="col-span-2 rounded-lg border border-slate-300 px-2 py-2 text-xs"
                                    />
                                </div>
                            </div>
                        </div>

                        <div className="grid gap-3 sm:grid-cols-3">
                            <div>
                                <div className="mb-1 flex items-center justify-between gap-2">
                                    <label className="text-xs font-medium text-slate-600">Koordinator MK</label>
                                    {findUserByName(metaForm.data.koordinator_mk)?.ttd_path && (
                                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700">
                                            TTD siap
                                        </span>
                                    )}
                                </div>
                                {users.length > 0 && (
                                    <select
                                        value=""
                                        onChange={(e) => {
                                            if (e.target.value) metaForm.setData('koordinator_mk', e.target.value);
                                        }}
                                        className="mb-1.5 w-full rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-[11px] text-slate-700"
                                    >
                                        <option value="">— Pilih pengguna —</option>
                                        {users.map((u) => (
                                            <option key={u.id} value={u.name}>
                                                {u.name}
                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                            </option>
                                        ))}
                                    </select>
                                )}
                                <input
                                    placeholder="Koordinator MK"
                                    value={metaForm.data.koordinator_mk}
                                    onChange={(e) => metaForm.setData('koordinator_mk', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                            <div>
                                {(() => {
                                    const dosenList = splitSignerNames(metaForm.data.dosen_pengampu);
                                    const dosen1 = dosenList[0] ?? '';
                                    const dosen2 = dosenList[1] ?? '';
                                    const setDosenSlots = (d1: string, d2: string) => {
                                        const combined = [d1.trim(), d2.trim()].filter(Boolean).join('; ');
                                        metaForm.setData('dosen_pengampu', combined);
                                    };
                                    return (
                                        <div className="space-y-2">
                                            <div className="flex items-center justify-between gap-2">
                                                <label className="text-xs font-medium text-slate-600">
                                                    Dosen Pengampu (Maks. 2 Dosen)
                                                </label>
                                                {dosenList.length > 0 && (
                                                    <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[10px] font-medium text-slate-700">
                                                        {dosenList.length === 1
                                                            ? '1 Dosen (1 TTD)'
                                                            : `${dosenList.length} Dosen (${dosenList.length} TTD)`}
                                                    </span>
                                                )}
                                            </div>

                                            <div className="space-y-1 rounded-lg border border-slate-200 bg-slate-50/60 p-2">
                                                <div className="flex items-center justify-between">
                                                    <span className="text-[11px] font-medium text-slate-600">
                                                        Dosen Pengampu 1
                                                    </span>
                                                    {findUserByName(dosen1)?.ttd_path && (
                                                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700">
                                                            TTD siap
                                                        </span>
                                                    )}
                                                </div>
                                                {users.length > 0 && (
                                                    <select
                                                        value=""
                                                        onChange={(e) => {
                                                            if (e.target.value) setDosenSlots(e.target.value, dosen2);
                                                        }}
                                                        className="w-full rounded border border-slate-200 bg-white px-2 py-1 text-[11px] text-slate-700"
                                                    >
                                                        <option value="">— Pilih Dosen 1 —</option>
                                                        {users.map((u) => (
                                                            <option key={u.id} value={u.name}>
                                                                {u.name}
                                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                                            </option>
                                                        ))}
                                                    </select>
                                                )}
                                                <input
                                                    placeholder="Nama Dosen Pengampu 1"
                                                    value={dosen1}
                                                    onChange={(e) => setDosenSlots(e.target.value, dosen2)}
                                                    className="w-full rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                />
                                            </div>

                                            <div className="space-y-1 rounded-lg border border-slate-200 bg-slate-50/60 p-2">
                                                <div className="flex items-center justify-between">
                                                    <span className="text-[11px] font-medium text-slate-600">
                                                        Dosen Pengampu 2 (Opsional)
                                                    </span>
                                                    {findUserByName(dosen2)?.ttd_path && (
                                                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700">
                                                            TTD siap
                                                        </span>
                                                    )}
                                                </div>
                                                {users.length > 0 && (
                                                    <select
                                                        value=""
                                                        onChange={(e) => {
                                                            if (e.target.value === '__CLEAR__') {
                                                                setDosenSlots(dosen1, '');
                                                            } else if (e.target.value) {
                                                                setDosenSlots(dosen1, e.target.value);
                                                            }
                                                        }}
                                                        className="w-full rounded border border-slate-200 bg-white px-2 py-1 text-[11px] text-slate-700"
                                                    >
                                                        <option value="">— Pilih Dosen 2 (Opsional) —</option>
                                                        {dosen2 && (
                                                            <option value="__CLEAR__">
                                                                ✕ Hapus Dosen 2 (hanya 1 dosen)
                                                            </option>
                                                        )}
                                                        {users.map((u) => (
                                                            <option key={u.id} value={u.name}>
                                                                {u.name}
                                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                                            </option>
                                                        ))}
                                                    </select>
                                                )}
                                                <input
                                                    placeholder="Kosongkan jika hanya 1 dosen"
                                                    value={dosen2}
                                                    onChange={(e) => setDosenSlots(dosen1, e.target.value)}
                                                    className="w-full rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                />
                                            </div>
                                        </div>
                                    );
                                })()}
                            </div>
                            <div>
                                <div className="mb-1 flex items-center justify-between gap-2">
                                    <label className="text-xs font-medium text-slate-600">Koordinator Prodi</label>
                                    {findUserByName(metaForm.data.koordinator_prodi)?.ttd_path && (
                                        <span className="rounded bg-emerald-50 px-1.5 py-0.5 text-[10px] font-medium text-emerald-700">
                                            TTD siap
                                        </span>
                                    )}
                                </div>
                                {users.length > 0 && (
                                    <select
                                        value=""
                                        onChange={(e) => {
                                            if (e.target.value) metaForm.setData('koordinator_prodi', e.target.value);
                                        }}
                                        className="mb-1.5 w-full rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-[11px] text-slate-700"
                                    >
                                        <option value="">— Pilih pengguna —</option>
                                        {users.map((u) => (
                                            <option key={u.id} value={u.name}>
                                                {u.name}
                                                {u.ttd_path ? ' (TTD ✓)' : ''}
                                            </option>
                                        ))}
                                    </select>
                                )}
                                <input
                                    placeholder="Koordinator Prodi"
                                    value={metaForm.data.koordinator_prodi}
                                    onChange={(e) => metaForm.setData('koordinator_prodi', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                        </div>

                        <div className="grid gap-3 sm:grid-cols-2">
                            <input
                                placeholder="Media / Perangkat Pembelajaran"
                                value={metaForm.data.media_pembelajaran}
                                onChange={(e) => metaForm.setData('media_pembelajaran', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                            <input
                                placeholder="Team Teaching"
                                value={metaForm.data.team_teaching}
                                onChange={(e) => metaForm.setData('team_teaching', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">
                                Deskripsi Mata Kuliah
                            </label>
                            <textarea
                                rows={3}
                                value={metaForm.data.deskripsi_mk}
                                onChange={(e) => metaForm.setData('deskripsi_mk', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>

                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">Tujuan Mata Kuliah</label>
                            <textarea
                                rows={2}
                                value={metaForm.data.tujuan_mk}
                                onChange={(e) => metaForm.setData('tujuan_mk', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>

                        <div className="grid gap-3 sm:grid-cols-2">
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">Pustaka Utama</label>
                                <textarea
                                    rows={3}
                                    value={metaForm.data.pustaka_utama}
                                    onChange={(e) => metaForm.setData('pustaka_utama', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-600">
                                    Pustaka Pendukung
                                </label>
                                <textarea
                                    rows={3}
                                    value={metaForm.data.pustaka_pendukung}
                                    onChange={(e) => metaForm.setData('pustaka_pendukung', e.target.value)}
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                />
                            </div>
                        </div>

                        <button
                            type="submit"
                            disabled={metaForm.processing}
                            className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                        >
                            Simpan Perubahan RPS
                        </button>
                    </form>

                    <div className="space-y-4">
                        <section className="rounded-xl border border-slate-200 bg-white p-4">
                            <h3 className="mb-2 text-sm font-semibold text-slate-900">
                                CPL Dibebankan ({cpls.length})
                            </h3>
                            <div className="space-y-2 text-xs">
                                {cpls.map((c) => (
                                    <div key={c.id} className="rounded bg-slate-50 p-2.5">
                                        <span className="font-bold text-blue-900">{c.kode}</span>: {c.deskripsi}
                                    </div>
                                ))}
                            </div>
                        </section>

                        <section className="rounded-xl border border-slate-200 bg-white p-4">
                            <h3 className="mb-2 text-sm font-semibold text-slate-900">
                                CPMK ({cpmks.length}) & Sub-CPMK ({sub_cpmks.length})
                            </h3>
                            <div className="space-y-2 text-xs">
                                {cpmks.map((c) => (
                                    <div key={c.id} className="rounded bg-blue-50/70 p-2.5">
                                        <span className="font-bold text-blue-900">{c.kode}</span>: {c.deskripsi}
                                    </div>
                                ))}
                            </div>
                            <div className="mt-3 max-h-56 space-y-1.5 overflow-y-auto text-xs">
                                {sub_cpmks.map((s) => (
                                    <div key={s.id} className="rounded border border-slate-100 p-2">
                                        <span className="font-semibold text-slate-800">{s.kode}</span>: {s.uraian}
                                    </div>
                                ))}
                            </div>
                        </section>

                        <section className="rounded-xl border border-slate-200 bg-white p-4">
                            <div className="mb-2 flex items-center justify-between">
                                <h3 className="text-sm font-semibold text-slate-900">
                                    Modul ({moduls.length}) & Bahan Ajar ({bahans.length})
                                </h3>
                                <Link href="/materials" className="text-xs font-semibold text-blue-700 hover:underline">
                                    Kelola →
                                </Link>
                            </div>
                            <div className="space-y-1.5 text-xs text-slate-600">
                                {moduls.map((m) => (
                                    <div key={m.id}>
                                        • P{m.pertemuan_ke}: {m.judul}
                                    </div>
                                ))}
                                {bahans.map((b) => (
                                    <div key={b.id}>
                                        • [{b.tipe}] {b.judul}
                                    </div>
                                ))}
                            </div>
                        </section>
                    </div>
                </div>
            )}

            {tab === 'mingguan' && (
                <section className="rounded-xl border border-slate-200 bg-white p-5">
                    <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                        <div>
                            <h2 className="text-base font-semibold text-slate-900">
                                Tabel Rencana Pembelajaran Mingguan
                            </h2>
                            <p className="text-xs text-slate-500">
                                Sesuaikan Sub-CPMK, Bahan Kajian, Metode (Case Method / PjBL), Waktu, Kriteria, dan
                                Bobot.
                            </p>
                        </div>
                        <div className="flex gap-2">
                            <button
                                type="button"
                                onClick={addWeek}
                                className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                            >
                                + Tambah Baris
                            </button>
                            <button
                                type="button"
                                onClick={saveMinggus}
                                disabled={savingMinggu}
                                className="rounded-lg bg-blue-900 px-4 py-1.5 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                {savingMinggu ? 'Menyimpan...' : 'Simpan Rencana Mingguan'}
                            </button>
                        </div>
                    </div>

                    <div className="space-y-3">
                        {mingguRows.map((row, idx) => (
                            <div
                                key={idx}
                                className="grid gap-2 rounded-lg border border-slate-200 bg-slate-50/50 p-3 text-xs sm:grid-cols-12"
                            >
                                <div className="sm:col-span-1">
                                    <label className="text-[10px] font-semibold uppercase text-slate-500">Minggu</label>
                                    <input
                                        value={row.minggu_ke}
                                        onChange={(e) => {
                                            const next = [...mingguRows];
                                            next[idx] = { ...row, minggu_ke: e.target.value };
                                            setMingguRows(next);
                                        }}
                                        className="mt-1 w-full rounded border border-slate-300 bg-white px-2 py-1"
                                    />
                                </div>
                                <div className="sm:col-span-4">
                                    <label className="text-[10px] font-semibold uppercase text-slate-500">
                                        Kemampuan Akhir (Sub-CPMK)
                                    </label>
                                    <textarea
                                        rows={2}
                                        value={row.kemampuan_akhir}
                                        onChange={(e) => {
                                            const next = [...mingguRows];
                                            next[idx] = { ...row, kemampuan_akhir: e.target.value };
                                            setMingguRows(next);
                                        }}
                                        className="mt-1 w-full rounded border border-slate-300 bg-white px-2 py-1"
                                    />
                                </div>
                                <div className="sm:col-span-3">
                                    <label className="text-[10px] font-semibold uppercase text-slate-500">
                                        Bahan Kajian
                                    </label>
                                    <textarea
                                        rows={2}
                                        value={row.bahan_kajian ?? ''}
                                        onChange={(e) => {
                                            const next = [...mingguRows];
                                            next[idx] = { ...row, bahan_kajian: e.target.value };
                                            setMingguRows(next);
                                        }}
                                        className="mt-1 w-full rounded border border-slate-300 bg-white px-2 py-1"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="text-[10px] font-semibold uppercase text-slate-500">Metode</label>
                                    <input
                                        value={row.metode_pembelajaran ?? ''}
                                        onChange={(e) => {
                                            const next = [...mingguRows];
                                            next[idx] = { ...row, metode_pembelajaran: e.target.value };
                                            setMingguRows(next);
                                        }}
                                        className="mt-1 w-full rounded border border-slate-300 bg-white px-2 py-1"
                                    />
                                </div>
                                <div className="sm:col-span-1">
                                    <label className="text-[10px] font-semibold uppercase text-slate-500">
                                        Bobot %
                                    </label>
                                    <input
                                        type="number"
                                        step="0.5"
                                        value={row.bobot_persen}
                                        onChange={(e) => {
                                            const next = [...mingguRows];
                                            next[idx] = { ...row, bobot_persen: Number(e.target.value) };
                                            setMingguRows(next);
                                        }}
                                        className="mt-1 w-full rounded border border-slate-300 bg-white px-2 py-1"
                                    />
                                </div>
                                <div className="flex items-end sm:col-span-1">
                                    <button
                                        type="button"
                                        onClick={() => setMingguRows((prev) => prev.filter((_, i) => i !== idx))}
                                        className="w-full rounded border border-red-200 bg-white py-1 text-red-600 hover:bg-red-50"
                                    >
                                        Hapus
                                    </button>
                                </div>
                            </div>
                        ))}
                    </div>
                </section>
            )}

            {tab === 'penilaian' && (
                <section className="rounded-xl border border-slate-200 bg-white p-5">
                    <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                        <div>
                            <h2 className="text-base font-semibold text-slate-900">
                                Tahap 6: Komposisi & Bobot Penilaian (
                                {evalMode === 'pjbl_komponen'
                                    ? 'Mode RPS Lama: PjBL & Kognitif'
                                    : 'Mode RPS Baru: Formatif & Sumatif'}
                                )
                            </h2>
                            <p className="text-xs text-slate-500">
                                Total bobot harus tepat 100%. Saat ini:{' '}
                                <strong
                                    className={
                                        Math.abs(totalBobotPenilaian - 100) <= 0.5 ? 'text-emerald-700' : 'text-red-600'
                                    }
                                >
                                    {totalBobotPenilaian.toFixed(1)}%
                                </strong>
                            </p>
                        </div>
                        <div className="flex gap-2">
                            <button
                                type="button"
                                onClick={addPenilaian}
                                className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                            >
                                + Tambah Komponen
                            </button>
                            <button
                                type="button"
                                onClick={savePenilaians}
                                disabled={savingPenilaian}
                                className="rounded-lg bg-blue-900 px-4 py-1.5 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                {savingPenilaian ? 'Menyimpan...' : 'Simpan Bobot Penilaian'}
                            </button>
                        </div>
                    </div>

                    <div className="space-y-2.5">
                        {penilaianRows.map((p, idx) => (
                            <div
                                key={idx}
                                className="grid gap-2 rounded-lg border border-slate-200 p-3 text-xs sm:grid-cols-12"
                            >
                                <input
                                    placeholder="Kategori"
                                    value={p.kategori}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, kategori: e.target.value };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-2"
                                />
                                <input
                                    placeholder="Bentuk"
                                    value={p.bentuk_penilaian}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, bentuk_penilaian: e.target.value };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-2"
                                />
                                <input
                                    placeholder="Komponen"
                                    value={p.komponen}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, komponen: e.target.value };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-2"
                                />
                                <select
                                    value={p.cpmk_id ?? ''}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, cpmk_id: e.target.value ? Number(e.target.value) : null };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-2"
                                >
                                    <option value="">Semua CPMK</option>
                                    {cpmks.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.kode}
                                        </option>
                                    ))}
                                </select>
                                <input
                                    type="number"
                                    step="0.5"
                                    value={p.bobot_persen}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, bobot_persen: Number(e.target.value) };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-1"
                                />
                                <input
                                    placeholder="Keterangan"
                                    value={p.keterangan ?? ''}
                                    onChange={(e) => {
                                        const next = [...penilaianRows];
                                        next[idx] = { ...p, keterangan: e.target.value };
                                        setPenilaianRows(next);
                                    }}
                                    className="rounded border border-slate-300 px-2 py-1.5 sm:col-span-2"
                                />
                                <button
                                    type="button"
                                    onClick={() => setPenilaianRows((prev) => prev.filter((_, i) => i !== idx))}
                                    className="rounded border border-red-200 px-2 py-1.5 text-red-600 hover:bg-red-50 sm:col-span-1"
                                >
                                    Hapus
                                </button>
                            </div>
                        ))}
                    </div>
                </section>
            )}

            {tab === 'rubrik' && (
                <section className="space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 bg-white p-4">
                        <div>
                            <h2 className="text-sm font-bold text-slate-900">
                                Rubrik Penilaian & Kisi-Kisi Soal ({mk.nama})
                            </h2>
                            <p className="text-xs text-slate-500">
                                Disesuaikan dengan contoh RPS OBE Politala: Penilaian Sikap (Kehadiran 50% &amp;
                                Keaktifan 50%), Kisi-kisi Tugas/UTS/UAS (Skor 100), serta Rubrik Praktikum bila ada SKS
                                praktik.
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => router.post(`/rps/${rps.id}/generate-rubrics`, {}, { preserveScroll: true })}
                            className="rounded-lg bg-emerald-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-600"
                        >
                            Generate / Sesuaikan Rubrik untuk MK Ini
                        </button>
                    </div>

                    {rubricSpecs.filter((s) => !rubrikRows.some((r) => r.tipe === s.tipe)).length > 0 && (
                        <div className="flex flex-wrap items-center gap-2 rounded-xl border border-blue-200 bg-blue-50/60 p-4 text-xs">
                            <span className="font-semibold text-blue-950">
                                Tambahkan Rubrik / Kisi-kisi Wajib dari Template:
                            </span>
                            {rubricSpecs
                                .filter((s) => !rubrikRows.some((r) => r.tipe === s.tipe))
                                .map((spec) => (
                                    <button
                                        key={spec.tipe}
                                        type="button"
                                        onClick={() => initRubrikFromSpec(spec)}
                                        className="rounded-lg bg-blue-900 px-3 py-1.5 font-semibold text-white hover:bg-blue-800"
                                    >
                                        + {spec.judul}
                                    </button>
                                ))}
                        </div>
                    )}

                    {rubrikRows.length === 0 ? (
                        <div className="rounded-xl border border-slate-200 bg-white p-6 text-sm text-slate-600">
                            Belum ada rubrik atau kisi-kisi pada RPS ini. Klik tombol{' '}
                            <strong>Generate / Sesuaikan Rubrik untuk MK Ini</strong> di atas untuk membuat Rubrik
                            Sikap, Kisi-kisi Tugas/UTS/UAS, dan Rubrik Praktikum sesuai contoh RPS OBE Politala.
                        </div>
                    ) : (
                        rubrikRows.map((rb, rbIdx) => {
                            const cols = rb.items_json.length > 0 ? Object.keys(rb.items_json[0]) : [];
                            return (
                                <div key={rb.tipe} className="rounded-xl border border-slate-200 bg-white p-5">
                                    <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                                        <div>
                                            <h3 className="text-sm font-bold text-slate-900">{rb.judul}</h3>
                                            <p className="text-xs text-slate-500">
                                                Tipe: {rb.tipe} · Teknik: {rb.teknik_penilaian ?? '-'}
                                            </p>
                                        </div>
                                        <div className="flex gap-2">
                                            {cols.length > 0 && (
                                                <button
                                                    type="button"
                                                    onClick={() => {
                                                        const emptyRow: Record<string, string | number> = {};
                                                        for (const k of cols) emptyRow[k] = '';
                                                        const next = [...rubrikRows];
                                                        next[rbIdx] = {
                                                            ...rb,
                                                            items_json: [...rb.items_json, emptyRow],
                                                        };
                                                        setRubrikRows(next);
                                                    }}
                                                    className="rounded-lg border border-slate-300 px-2.5 py-1 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                                                >
                                                    + Baris
                                                </button>
                                            )}
                                            <button
                                                type="button"
                                                onClick={() => saveRubrik(rb)}
                                                disabled={savingRubrikTipe === rb.tipe}
                                                className="rounded-lg bg-blue-900 px-3 py-1 text-xs font-semibold text-white hover:bg-blue-800"
                                            >
                                                {savingRubrikTipe === rb.tipe ? 'Menyimpan...' : 'Simpan'}
                                            </button>
                                        </div>
                                    </div>

                                    {cols.length > 0 && (
                                        <div className="overflow-x-auto">
                                            <table className="w-full text-left text-xs">
                                                <thead className="border-b border-slate-200 bg-slate-50 text-slate-600">
                                                    <tr>
                                                        {cols.map((k) => (
                                                            <th key={k} className="px-2 py-2">
                                                                {k}
                                                            </th>
                                                        ))}
                                                        <th className="w-16 px-2 py-2" />
                                                    </tr>
                                                </thead>
                                                <tbody className="divide-y divide-slate-100">
                                                    {rb.items_json.map((row, rIdx) => (
                                                        <tr key={rIdx}>
                                                            {cols.map((k) => (
                                                                <td key={k} className="p-1.5">
                                                                    <input
                                                                        value={String(row[k] ?? '')}
                                                                        onChange={(e) => {
                                                                            const next = [...rubrikRows];
                                                                            const nextItems = [...rb.items_json];
                                                                            nextItems[rIdx] = {
                                                                                ...row,
                                                                                [k]: e.target.value,
                                                                            };
                                                                            next[rbIdx] = {
                                                                                ...rb,
                                                                                items_json: nextItems,
                                                                            };
                                                                            setRubrikRows(next);
                                                                        }}
                                                                        className="w-full rounded border border-slate-200 px-2 py-1 text-xs"
                                                                    />
                                                                </td>
                                                            ))}
                                                            <td className="p-1.5 text-center">
                                                                <button
                                                                    type="button"
                                                                    onClick={() => {
                                                                        const next = [...rubrikRows];
                                                                        next[rbIdx] = {
                                                                            ...rb,
                                                                            items_json: rb.items_json.filter(
                                                                                (_, idx) => idx !== rIdx,
                                                                            ),
                                                                        };
                                                                        setRubrikRows(next);
                                                                    }}
                                                                    className="text-red-600 hover:underline"
                                                                >
                                                                    Hapus
                                                                </button>
                                                            </td>
                                                        </tr>
                                                    ))}
                                                </tbody>
                                            </table>
                                        </div>
                                    )}
                                </div>
                            );
                        })
                    )}
                </section>
            )}

            {tab === 'pratinjau' && (
                <div className="print-container space-y-5 rounded-xl border border-slate-300 bg-white p-8 text-[11px] leading-snug text-slate-900">
                    {evalMode === 'pjbl_komponen' ? (
                        <>
                            <div className="rounded-lg border border-slate-300 bg-slate-50/70 p-6 text-center">
                                <p className="text-sm font-bold uppercase text-slate-900">
                                    RENCANA PEMBELAJARAN SEMESTER (RPS)
                                </p>
                                <p className="text-base font-extrabold uppercase text-blue-950">
                                    MATA KULIAH {mk.nama.toUpperCase()}
                                </p>
                                <div className="mt-3 text-xs text-slate-700">
                                    <p className="font-semibold">Tim Penyusun RPS:</p>
                                    {(() => {
                                        const list = splitSignerNames(metaForm.data.penyusun_rps || rps.penyusun_rps);
                                        return list.length > 0 ? (
                                            list.map((name, i) => (
                                                <p key={`${name}-${i}`} className="font-semibold text-slate-900">
                                                    {name}
                                                </p>
                                            ))
                                        ) : (
                                            <p>-</p>
                                        );
                                    })()}
                                </div>
                                <p className="mt-4 text-xs font-bold uppercase text-slate-800">
                                    PROGRAM STUDI {prodi?.nama ?? 'TEKNOLOGI REKAYASA KOMPUTER JARINGAN'}
                                </p>
                                <p className="text-xs font-bold uppercase text-slate-800">
                                    {prodi?.institusi ?? 'POLITEKNIK NEGERI TANAH LAUT'}
                                </p>
                                <p className="mt-1 text-xs font-bold">{metaForm.data.tahun_cover || '2025'}</p>
                            </div>

                            <div className="bg-[#1B365D] px-4 py-3 text-center text-white">
                                <p className="text-[11px] font-semibold uppercase tracking-wide">
                                    PROGRAM STUDI {prodi?.nama ?? 'D4 TEKNOLOGI REKAYASA KOMPUTER JARINGAN'} ·{' '}
                                    {prodi?.jurusan ?? 'JURUSAN KOMPUTER & BISNIS'} ·{' '}
                                    {prodi?.institusi ?? 'POLITEKNIK NEGERI TANAH LAUT'}
                                </p>
                                <p className="text-[11px] text-blue-100">
                                    Semester {metaForm.data.semester_label || rps.semester_label}{' '}
                                    {metaForm.data.tahun_ajaran || rps.tahun_ajaran}
                                </p>
                                <h2 className="mt-0.5 text-base font-bold uppercase">
                                    RENCANA PEMBELAJARAN SEMESTER (RPS)
                                </h2>
                            </div>

                            <table className="w-full border-collapse border border-slate-700">
                                <tbody>
                                    <tr className="bg-slate-100 font-bold">
                                        <td className="border border-slate-700 p-1.5">Nama Mata Kuliah (MK)</td>
                                        <td className="border border-slate-700 p-1.5">Kode MK</td>
                                        <td className="border border-slate-700 p-1.5">Bobot (SKS)</td>
                                        <td className="border border-slate-700 p-1.5">Semester</td>
                                        <td className="border border-slate-700 p-1.5">Revisi ke-</td>
                                        <td className="border border-slate-700 p-1.5">Tgl Pengesahan</td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 p-1.5 font-semibold">{mk.nama}</td>
                                        <td className="border border-slate-700 p-1.5">{mk.kode}</td>
                                        <td className="border border-slate-700 p-1.5">
                                            Teori: {mk.sks_teori} SKS · Praktikum: {mk.sks_praktik} SKS
                                        </td>
                                        <td className="border border-slate-700 p-1.5 text-center">{mk.semester}</td>
                                        <td className="border border-slate-700 p-1.5 text-center">
                                            {metaForm.data.revisi_ke || rps.revisi_ke}
                                        </td>
                                        <td className="border border-slate-700 p-1.5">
                                            {metaForm.data.tanggal_pengesahan || rps.tanggal_pengesahan || '-'}
                                        </td>
                                    </tr>
                                    <tr className="bg-slate-100 text-center font-bold">
                                        <td className="border border-slate-700 p-1.5">Otorisasi / Pengesahan</td>
                                        <td className="border border-slate-700 p-1.5">Penyusun RPS</td>
                                        <td className="border border-slate-700 p-1.5">Koordinator MK</td>
                                        <td colSpan={2} className="border border-slate-700 p-1.5">
                                            Dosen Pengampu
                                        </td>
                                        <td className="border border-slate-700 p-1.5">Koordinator Program Studi</td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 p-1.5 text-slate-700">
                                            <p className="font-semibold">Tgl Pengesahan:</p>
                                            <p>{metaForm.data.tanggal_pengesahan || rps.tanggal_pengesahan || '-'}</p>
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-top">
                                            {(() => {
                                                const list = splitSignerNames(
                                                    metaForm.data.penyusun_rps ||
                                                        rps.penyusun_rps ||
                                                        metaForm.data.dosen_pengampu ||
                                                        rps.dosen_pengampu,
                                                );
                                                if (list.length === 0) return '-';
                                                if (list.length === 1) return <p>{list[0]}</p>;
                                                return (
                                                    <div className="space-y-0.5">
                                                        {list.map((name, i) => (
                                                            <p key={`${name}-${i}`}>
                                                                {i + 1}) {name}
                                                            </p>
                                                        ))}
                                                    </div>
                                                );
                                            })()}
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(metaForm.data.koordinator_mk || rps.koordinator_mk)}
                                        </td>
                                        <td colSpan={2} className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(
                                                metaForm.data.dosen_pengampu || rps.dosen_pengampu,
                                                metaForm.data.penyusun_rps || rps.penyusun_rps,
                                            )}
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(metaForm.data.koordinator_prodi || rps.koordinator_prodi)}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Capaian Pembelajaran
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            <p className="font-bold">CPL-PRODI yang dibebankan pada MK:</p>
                                            <ul className="mb-2 list-disc pl-4">
                                                {cpls.map((c) => (
                                                    <li key={c.id}>
                                                        <strong>{c.kode}:</strong> {c.deskripsi}
                                                    </li>
                                                ))}
                                            </ul>
                                            <p className="font-bold">Capaian Pembelajaran Mata Kuliah (CPMK):</p>
                                            <ul className="mb-2 list-disc pl-4">
                                                {cpmks.map((c) => (
                                                    <li key={c.id}>
                                                        <strong>{c.kode}:</strong> {c.deskripsi}
                                                    </li>
                                                ))}
                                            </ul>
                                            <p className="font-bold">Sub-CPMK:</p>
                                            <ul className="list-disc pl-4">
                                                {sub_cpmks.map((s) => (
                                                    <li key={s.id}>
                                                        <strong>{s.kode}:</strong> {s.uraian}
                                                    </li>
                                                ))}
                                            </ul>
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Deskripsi Singkat MK
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {rps.deskripsi_mk ?? '-'}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Dosen Pengampu / Team Teaching
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {rps.dosen_pengampu ?? '-'}
                                            {rps.team_teaching ? ` · Team: ${rps.team_teaching}` : ''}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Media Pembelajaran
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {rps.media_pembelajaran ?? '-'}
                                        </td>
                                    </tr>
                                </tbody>
                            </table>

                            <table className="w-full border-collapse border border-slate-700">
                                <tbody>
                                    <tr className="bg-slate-100 font-bold">
                                        <td className="w-40 border border-slate-700 p-1.5">Pustaka Utama</td>
                                        <td className="border border-slate-700 p-1.5 font-normal">
                                            {rps.pustaka_utama ?? '-'}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Pustaka Pendukung
                                        </td>
                                        <td className="border border-slate-700 p-1.5">
                                            {rps.pustaka_pendukung ?? '-'}
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </>
                    ) : (
                        <>
                            <div className="rounded-lg border-2 border-[#1B365D] p-6">
                                <div className="flex flex-wrap items-start justify-between gap-4">
                                    <div>
                                        <p className="text-lg font-extrabold uppercase text-[#1B365D]">
                                            RENCANA PEMBELAJARAN SEMESTER
                                        </p>
                                        <p className="text-base font-bold text-slate-700">
                                            {metaForm.data.tahun_cover || '2026'}
                                        </p>
                                        <p className="mt-3 text-[11px] text-slate-500">Mata Kuliah</p>
                                        <p className="text-sm font-bold text-slate-900">{mk.nama}</p>
                                        <p className="mt-2 text-[11px] text-slate-500">Oleh</p>
                                        {(() => {
                                            const list = splitSignerNames(
                                                metaForm.data.penyusun_rps || rps.penyusun_rps,
                                            );
                                            return list.length > 0 ? (
                                                list.map((name, i) => (
                                                    <p
                                                        key={`${name}-${i}`}
                                                        className="text-xs font-semibold text-slate-900"
                                                    >
                                                        {name}
                                                    </p>
                                                ))
                                            ) : (
                                                <p className="text-xs font-semibold text-slate-900">-</p>
                                            );
                                        })()}
                                    </div>
                                    <table className="border-collapse border border-slate-700 text-xs">
                                        <tbody>
                                            <tr>
                                                <td className="border border-slate-700 bg-slate-100 px-3 py-1.5 font-semibold">
                                                    Program Studi
                                                    <br />
                                                    <strong>
                                                        {prodi?.nama ?? 'Teknologi Rekayasa Komputer Jaringan'}
                                                    </strong>
                                                </td>
                                            </tr>
                                            <tr>
                                                <td className="border border-slate-700 px-3 py-1.5 font-semibold">
                                                    {prodi?.jurusan ?? 'Jurusan Komputer & Bisnis'}
                                                </td>
                                            </tr>
                                        </tbody>
                                    </table>
                                </div>
                            </div>

                            <div className="bg-[#1B365D] px-4 py-3 text-center text-white">
                                <p className="text-[11px] font-semibold uppercase tracking-wide">
                                    PROGRAM STUDI {prodi?.nama ?? 'D4 TEKNOLOGI REKAYASA KOMPUTER JARINGAN'}
                                </p>
                                <p className="text-sm font-extrabold uppercase tracking-wide">
                                    {mk.nama.toUpperCase()}
                                </p>
                                <p className="text-[11px] text-blue-100">
                                    {prodi?.jurusan ?? 'JURUSAN KOMPUTER DAN BISNIS'} ·{' '}
                                    {prodi?.institusi ?? 'POLITEKNIK NEGERI TANAH LAUT'}
                                </p>
                                <h2 className="mt-0.5 text-base font-bold uppercase">RENCANA PEMBELAJARAN SEMESTER</h2>
                            </div>

                            <table className="w-full border-collapse border border-slate-700">
                                <tbody>
                                    <tr className="bg-slate-100 font-bold">
                                        <td className="border border-slate-700 p-1.5">Mata Kuliah</td>
                                        <td className="border border-slate-700 p-1.5">Kode MK</td>
                                        <td className="border border-slate-700 p-1.5">Tahun Ajaran</td>
                                        <td className="border border-slate-700 p-1.5">Semester</td>
                                        <td className="border border-slate-700 p-1.5">Bobot (sks)</td>
                                        <td className="border border-slate-700 p-1.5">Revisi / Tgl</td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 p-1.5 font-semibold">{mk.nama}</td>
                                        <td className="border border-slate-700 p-1.5">{mk.kode}</td>
                                        <td className="border border-slate-700 p-1.5">{rps.tahun_ajaran}</td>
                                        <td className="border border-slate-700 p-1.5">
                                            {mk.semester} ({rps.semester_label})
                                        </td>
                                        <td className="border border-slate-700 p-1.5">
                                            {mk.sks} SKS (Teori: {mk.sks_teori}, Praktikum: {mk.sks_praktik})
                                        </td>
                                        <td className="border border-slate-700 p-1.5">
                                            Rev. {rps.revisi_ke} · {rps.tanggal_pengesahan ?? '-'}
                                        </td>
                                    </tr>
                                    <tr className="bg-slate-100 text-center font-bold">
                                        <td className="border border-slate-700 p-1.5">Pengesahan</td>
                                        <td className="border border-slate-700 p-1.5">Penyusun RPS</td>
                                        <td className="border border-slate-700 p-1.5">Koordinator MK</td>
                                        <td colSpan={2} className="border border-slate-700 p-1.5">
                                            Dosen Pengampu
                                        </td>
                                        <td className="border border-slate-700 p-1.5">Koordinator Program Studi</td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 p-1.5 text-slate-700">
                                            <p className="font-semibold">Tanggal Pengesahan:</p>
                                            <p>{metaForm.data.tanggal_pengesahan || rps.tanggal_pengesahan || '-'}</p>
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-top">
                                            {(() => {
                                                const list = splitSignerNames(
                                                    metaForm.data.penyusun_rps ||
                                                        rps.penyusun_rps ||
                                                        metaForm.data.dosen_pengampu ||
                                                        rps.dosen_pengampu,
                                                );
                                                if (list.length === 0) return '-';
                                                if (list.length === 1) return <p>{list[0]}</p>;
                                                return (
                                                    <div className="space-y-0.5">
                                                        {list.map((name, i) => (
                                                            <p key={`${name}-${i}`}>
                                                                {i + 1}) {name}
                                                            </p>
                                                        ))}
                                                    </div>
                                                );
                                            })()}
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(metaForm.data.koordinator_mk || rps.koordinator_mk)}
                                        </td>
                                        <td colSpan={2} className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(
                                                metaForm.data.dosen_pengampu || rps.dosen_pengampu,
                                                metaForm.data.penyusun_rps || rps.penyusun_rps,
                                            )}
                                        </td>
                                        <td className="border border-slate-700 p-1.5 align-bottom">
                                            {renderSignerCell(metaForm.data.koordinator_prodi || rps.koordinator_prodi)}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Deskripsi Mata Kuliah
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {rps.deskripsi_mk ?? '-'}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Tujuan Mata Kuliah
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {rps.tujuan_mk ?? '-'}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            CPL yang Dibebankan
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {cpls.map((c) => (
                                                <div key={c.id}>
                                                    <strong>{c.kode}:</strong> {c.deskripsi}
                                                </div>
                                            ))}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">CPMK</td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {cpmks.map((c) => (
                                                <div key={c.id}>
                                                    <strong>{c.kode}:</strong> {c.deskripsi}
                                                </div>
                                            ))}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Sub-CPMK
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {sub_cpmks.map((s) => (
                                                <div key={s.id}>
                                                    <strong>{s.kode}:</strong> {s.uraian}
                                                </div>
                                            ))}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Komposisi Penilaian
                                        </td>
                                        <td colSpan={5} className="border border-slate-700 p-1.5">
                                            {penilaianRows.map((p, idx) => (
                                                <span key={idx} className="mr-3 inline-block">
                                                    <strong>{p.komponen}</strong> ({p.kategori}): {p.bobot_persen}%
                                                </span>
                                            ))}
                                        </td>
                                    </tr>
                                    <tr>
                                        <td className="border border-slate-700 bg-slate-100 p-1.5 font-bold">
                                            Daftar Pustaka & Media
                                        </td>
                                        <td colSpan={5} className="whitespace-pre-line border border-slate-700 p-1.5">
                                            <p>
                                                <strong>Utama:</strong>
                                                {'\n'}
                                                {rps.pustaka_utama ?? '-'}
                                            </p>
                                            <p className="mt-1">
                                                <strong>Pendukung:</strong>
                                                {'\n'}
                                                {rps.pustaka_pendukung ?? '-'}
                                            </p>
                                            <p className="mt-1">
                                                <strong>Media:</strong> {rps.media_pembelajaran ?? '-'}
                                            </p>
                                        </td>
                                    </tr>
                                </tbody>
                            </table>
                        </>
                    )}

                    <h3 className="font-bold uppercase">Tabel Rencana Pembelajaran Mingguan</h3>
                    <table className="w-full border-collapse border border-slate-700 text-[10px]">
                        <thead>
                            <tr className="bg-slate-100 text-center">
                                <th rowSpan={2} className="border border-slate-700 p-1">
                                    Mg
                                </th>
                                <th rowSpan={2} className="border border-slate-700 p-1">
                                    Kemampuan Akhir (Sub-CPMK)
                                </th>
                                <th colSpan={2} className="border border-slate-700 p-1">
                                    Penilaian
                                </th>
                                <th colSpan={2} className="border border-slate-700 p-1">
                                    Bentuk, Metode & Pengalaman Belajar
                                </th>
                                <th rowSpan={2} className="border border-slate-700 p-1">
                                    Bahan Kajian / Materi
                                </th>
                                <th rowSpan={2} className="border border-slate-700 p-1">
                                    Bobot (%)
                                </th>
                            </tr>
                            <tr className="bg-slate-100 text-center">
                                <th className="border border-slate-700 p-1">Indikator</th>
                                <th className="border border-slate-700 p-1">Kriteria</th>
                                <th className="border border-slate-700 p-1">Bentuk / Metode / Waktu</th>
                                <th className="border border-slate-700 p-1">Pengalaman Belajar</th>
                            </tr>
                        </thead>
                        <tbody>
                            {mingguRows.map((m, idx) => {
                                if (m.is_ujian) {
                                    return (
                                        <tr key={idx} className="bg-amber-50 font-semibold">
                                            <td className="border border-slate-700 p-1 text-center">{m.minggu_ke}</td>
                                            <td colSpan={6} className="border border-slate-700 p-1 text-center">
                                                {m.kemampuan_akhir}
                                            </td>
                                            <td className="border border-slate-700 p-1 text-center">
                                                {m.bobot_persen}%
                                            </td>
                                        </tr>
                                    );
                                }

                                const prevTeaching = idx > 0 && !mingguRows[idx - 1].is_ujian;
                                let spanCount = 1;
                                if (!prevTeaching && evalMode !== 'pjbl_komponen') {
                                    while (
                                        idx + spanCount < mingguRows.length &&
                                        !mingguRows[idx + spanCount].is_ujian
                                    ) {
                                        spanCount += 1;
                                    }
                                }
                                const blockLabel =
                                    m.bobot_mingguan_json?.label ||
                                    penilaianRows
                                        .filter((p) => {
                                            const k = p.komponen.toLowerCase();
                                            return !k.includes('uts') && !k.includes('uas');
                                        })
                                        .map((p) => {
                                            const short = p.komponen.split('(')[0].trim();
                                            return `• ${short} ${Number((p.bobot_persen / 2).toFixed(1))} %`;
                                        })
                                        .join('\n') ||
                                    `${m.bobot_persen}%`;

                                return (
                                    <tr key={idx} className="align-top">
                                        <td className="border border-slate-700 p-1 text-center font-semibold">
                                            {m.minggu_ke}
                                        </td>
                                        <td className="border border-slate-700 p-1">{m.kemampuan_akhir}</td>
                                        <td className="whitespace-pre-line border border-slate-700 p-1">
                                            {m.indikator_penilaian ?? '-'}
                                        </td>
                                        <td className="whitespace-pre-line border border-slate-700 p-1">
                                            {m.kriteria_penilaian ?? '-'}
                                        </td>
                                        <td className="whitespace-pre-line border border-slate-700 p-1">
                                            {[
                                                m.bentuk_pembelajaran ? `Bentuk: ${m.bentuk_pembelajaran}` : null,
                                                m.metode_pembelajaran ? `Metode: ${m.metode_pembelajaran}` : null,
                                                m.modalitas ? `Modalitas:\n${m.modalitas}` : null,
                                                m.alokasi_waktu ? `Waktu: ${m.alokasi_waktu}` : null,
                                            ]
                                                .filter(Boolean)
                                                .join('\n') || '-'}
                                        </td>
                                        <td className="whitespace-pre-line border border-slate-700 p-1">
                                            {m.pengalaman_belajar ?? '-'}
                                        </td>
                                        <td className="whitespace-pre-line border border-slate-700 p-1">
                                            {m.bahan_kajian ?? '-'}
                                        </td>
                                        {evalMode === 'pjbl_komponen' ? (
                                            <td className="border border-slate-700 p-1 text-center">
                                                {m.bobot_persen}%
                                            </td>
                                        ) : (
                                            !prevTeaching && (
                                                <td
                                                    rowSpan={spanCount}
                                                    className="whitespace-pre-line border border-slate-700 p-1 align-middle font-semibold"
                                                >
                                                    {blockLabel}
                                                </td>
                                            )
                                        )}
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>

                    <h3 className="font-bold uppercase">
                        {evalMode === 'pjbl_komponen'
                            ? 'Tabel Komponen Penilaian PjBL & Kognitif'
                            : 'Tabel Komposisi Penilaian (Formatif & Sumatif)'}
                    </h3>
                    <table className="w-full border-collapse border border-slate-700">
                        <thead>
                            <tr className="bg-slate-100">
                                <th className="border border-slate-700 p-1.5">Kategori</th>
                                <th className="border border-slate-700 p-1.5">Bentuk Penilaian</th>
                                <th className="border border-slate-700 p-1.5">Komponen</th>
                                <th className="border border-slate-700 p-1.5">Bobot</th>
                                <th className="border border-slate-700 p-1.5">Keterangan</th>
                            </tr>
                        </thead>
                        <tbody>
                            {penilaianRows.map((p, idx) => (
                                <tr key={idx}>
                                    <td className="border border-slate-700 p-1.5">{p.kategori}</td>
                                    <td className="border border-slate-700 p-1.5">{p.bentuk_penilaian}</td>
                                    <td className="border border-slate-700 p-1.5 font-semibold">{p.komponen}</td>
                                    <td className="border border-slate-700 p-1.5 text-center">{p.bobot_persen}%</td>
                                    <td className="border border-slate-700 p-1.5">{p.keterangan ?? '-'}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>

                    {rubrikRows.length > 0 && (
                        <div className="space-y-4 pt-2">
                            <h3 className="font-bold uppercase">Lampiran Rubrik & Kisi-Kisi Penilaian</h3>
                            {rubrikRows.map((rb) => (
                                <div key={rb.id}>
                                    <p className="mb-1 font-bold">
                                        {rb.judul} {rb.teknik_penilaian ? `(${rb.teknik_penilaian})` : ''}
                                    </p>
                                    {rb.items_json.length > 0 && (
                                        <table className="w-full border-collapse border border-slate-700 text-[10px]">
                                            <thead>
                                                <tr className="bg-slate-100">
                                                    {Object.keys(rb.items_json[0]).map((k) => (
                                                        <th key={k} className="border border-slate-700 p-1 text-left">
                                                            {k}
                                                        </th>
                                                    ))}
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {rb.items_json.map((row, rIdx) => (
                                                    <tr key={rIdx}>
                                                        {Object.values(row).map((val, cIdx) => (
                                                            <td key={cIdx} className="border border-slate-700 p-1">
                                                                {String(val)}
                                                            </td>
                                                        ))}
                                                    </tr>
                                                ))}
                                            </tbody>
                                        </table>
                                    )}
                                </div>
                            ))}
                        </div>
                    )}
                </div>
            )}
        </AppLayout>
    );
}

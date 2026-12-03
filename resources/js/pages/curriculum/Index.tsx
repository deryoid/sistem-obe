import { router, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useMemo, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { SharedProps } from '../../lib/csrf';

interface ProfilLulusan {
    id: number;
    kode: string;
    profesi_skkni: string;
    deskripsi: string;
    kategori: string;
    sumber: string;
}

interface Cpl {
    id: number;
    kode: string;
    kategori: string;
    deskripsi: string;
    referensi_sndikti?: string | null;
}

interface BahanKajian {
    id: number;
    kode: string;
    nama: string;
    kelompok?: string | null;
    deskripsi?: string | null;
    referensi?: string | null;
    sifat: string;
}

interface MataKuliah {
    id: number;
    kode: string;
    nama: string;
    nama_en?: string | null;
    sks: number;
    sks_teori: number;
    sks_praktik: number;
    semester: number;
    sifat: string;
    bidang_iabee?: string | null;
}

interface Cpmk {
    id: number;
    kode: string;
    cpl_id: number;
    deskripsi: string;
}

interface SubCpmk {
    id: number;
    mata_kuliah_id: number;
    cpmk_id: number;
    kode: string;
    uraian: string;
    urutan: number;
}

interface CurriculumProps {
    pls: ProfilLulusan[];
    cpls: Cpl[];
    bks: BahanKajian[];
    mks: MataKuliah[];
    cpmks: Cpmk[];
    sub_cpmks: SubCpmk[];
    mappings: {
        pl_cpl: { profil_lulusan_id: number; cpl_id: number }[];
        cpl_bk: { cpl_id: number; bahan_kajian_id: number }[];
        bk_mk: { bahan_kajian_id: number; mata_kuliah_id: number }[];
        cpl_mk: { cpl_id: number; mata_kuliah_id: number; bobot_kontribusi: number }[];
        cpmk_mk: { cpmk_id: number; mata_kuliah_id: number; bobot_persen: number }[];
    };
}

export default function CurriculumIndex({ pls, cpls, bks, mks, cpmks, sub_cpmks, mappings }: CurriculumProps) {
    const { auth } = usePage().props as SharedProps;
    const isAdmin = auth?.user?.role === 'admin';
    const [tab, setTab] = useState<1 | 2 | 3 | 4 | 5 | 6>(1);
    const [bkFilter, setBkFilter] = useState('');
    const [selectedMkId, setSelectedMkId] = useState<number>(mks[0]?.id ?? 0);

    const plForm = useForm({
        kode: '',
        profesi_skkni: '',
        deskripsi: '',
        kategori: 'Wajib (Keterampilan Khusus)',
        sumber: 'SKKNI',
    });

    const cplForm = useForm({
        kode: '',
        kategori: 'Keterampilan Khusus',
        deskripsi: '',
        sumber_dasar: 'penciri prodi',
        referensi_sndikti: '',
    });

    const mkForm = useForm({
        kode: '',
        nama: '',
        nama_en: '',
        sks: 3,
        sks_teori: 1,
        sks_praktik: 2,
        semester: 1,
        sifat: 'Wajib',
    });

    const subForm = useForm({
        mata_kuliah_id: mks[0]?.id ?? 0,
        cpmk_id: cpmks[0]?.id ?? 0,
        kode: '',
        uraian: '',
    });

    const plCplSet = useMemo(
        () => new Set(mappings.pl_cpl.map((m) => `${m.profil_lulusan_id}-${m.cpl_id}`)),
        [mappings.pl_cpl],
    );
    const cplMkMap = useMemo(() => {
        const map = new Map<string, number>();
        for (const m of mappings.cpl_mk) {
            map.set(`${m.cpl_id}-${m.mata_kuliah_id}`, m.bobot_kontribusi);
        }
        return map;
    }, [mappings.cpl_mk]);

    const semesters = useMemo(() => {
        const groups = new Map<number, MataKuliah[]>();
        for (let s = 1; s <= 8; s++) groups.set(s, []);
        for (const mk of mks) {
            const list = groups.get(mk.semester) ?? [];
            list.push(mk);
            groups.set(mk.semester, list);
        }
        return Array.from(groups.entries());
    }, [mks]);

    const filteredBks = useMemo(() => {
        const q = bkFilter.trim().toLowerCase();
        if (!q) return bks.slice(0, 50);
        return bks.filter((b) => b.kode.toLowerCase().includes(q) || b.nama.toLowerCase().includes(q)).slice(0, 60);
    }, [bks, bkFilter]);

    const activeMkCpmks = useMemo(() => {
        const ids = new Set(mappings.cpmk_mk.filter((m) => m.mata_kuliah_id === selectedMkId).map((m) => m.cpmk_id));
        return cpmks.filter((c) => ids.has(c.id));
    }, [cpmks, mappings.cpmk_mk, selectedMkId]);

    const activeMkSubs = useMemo(
        () => sub_cpmks.filter((s) => s.mata_kuliah_id === selectedMkId),
        [sub_cpmks, selectedMkId],
    );

    const tabs: { id: 1 | 2 | 3 | 4 | 5 | 6; label: string }[] = [
        { id: 1, label: '1. Profil Lulusan' },
        { id: 2, label: '2. CPL & Matriks PL' },
        { id: 3, label: '3. Bahan Kajian & MK' },
        { id: 4, label: '4. Struktur Semester' },
        { id: 5, label: '5. CPMK & Sub-CPMK' },
        { id: 6, label: '6. Penilaian & CPL' },
    ];

    const submitPl = (e: FormEvent) => {
        e.preventDefault();
        plForm.post('/curriculum/pl', { onSuccess: () => plForm.reset() });
    };

    const submitCpl = (e: FormEvent) => {
        e.preventDefault();
        cplForm.post('/curriculum/cpl', { onSuccess: () => cplForm.reset() });
    };

    const submitMk = (e: FormEvent) => {
        e.preventDefault();
        mkForm.post('/curriculum/mk', { onSuccess: () => mkForm.reset() });
    };

    const submitSub = (e: FormEvent) => {
        e.preventDefault();
        subForm.transform((data) => ({
            ...data,
            mata_kuliah_id: selectedMkId,
        }));
        subForm.post('/curriculum/sub-cpmk', { onSuccess: () => subForm.reset('kode', 'uraian') });
    };

    return (
        <AppLayout
            title="Kurikulum OBE 6 Tahap (D4 TRKJ Politala)"
            subtitle="Alur sistematis dari Profil Lulusan, CPL, Bahan Kajian, Struktur MK, CPMK/Sub-CPMK, hingga Bobot Penilaian."
        >
            <div className="mb-6 flex flex-wrap gap-2">
                {tabs.map((t) => (
                    <button
                        key={t.id}
                        type="button"
                        onClick={() => setTab(t.id)}
                        className={`rounded-lg px-3.5 py-2 text-xs font-semibold transition ${
                            tab === t.id
                                ? 'bg-blue-900 text-white'
                                : 'border border-slate-200 bg-white text-slate-700 hover:bg-slate-100'
                        }`}
                    >
                        {t.label}
                    </button>
                ))}
            </div>

            {tab === 1 && (
                <div className="space-y-6">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-base font-semibold text-slate-900">
                            Tahap 1: Daftar Profil Lulusan (PL) & Profesi SKKNI
                        </h2>
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-slate-200 bg-slate-50 text-xs uppercase text-slate-500">
                                    <tr>
                                        <th className="px-3 py-2.5">Kode</th>
                                        <th className="px-3 py-2.5">Profesi / SKKNI</th>
                                        <th className="px-3 py-2.5">Deskripsi Profil Lulusan</th>
                                        <th className="px-3 py-2.5">Sumber</th>
                                        {isAdmin && <th className="px-3 py-2.5 text-right">Aksi</th>}
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {pls.map((pl) => (
                                        <tr key={pl.id}>
                                            <td className="px-3 py-3 font-bold text-blue-900">{pl.kode}</td>
                                            <td className="px-3 py-3 font-medium text-slate-900">{pl.profesi_skkni}</td>
                                            <td className="px-3 py-3 text-xs leading-relaxed text-slate-600">
                                                {pl.deskripsi}
                                            </td>
                                            <td className="px-3 py-3 text-xs text-slate-500">{pl.sumber}</td>
                                            {isAdmin && (
                                                <td className="px-3 py-3 text-right">
                                                    <button
                                                        type="button"
                                                        onClick={() => router.delete(`/curriculum/pl/${pl.id}`)}
                                                        className="text-xs font-medium text-red-600 hover:underline"
                                                    >
                                                        Hapus
                                                    </button>
                                                </td>
                                            )}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </section>

                    {isAdmin && (
                        <form onSubmit={submitPl} className="rounded-xl border border-slate-200 bg-white p-5">
                            <h3 className="mb-3 text-sm font-semibold text-slate-900">Tambah Profil Lulusan</h3>
                            <div className="grid gap-3 sm:grid-cols-4">
                                <input
                                    placeholder="Kode (PL-07)"
                                    value={plForm.data.kode}
                                    onChange={(e) => plForm.setData('kode', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <input
                                    placeholder="Profesi SKKNI"
                                    value={plForm.data.profesi_skkni}
                                    onChange={(e) => plForm.setData('profesi_skkni', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm sm:col-span-2"
                                    required
                                />
                                <input
                                    placeholder="Sumber (SKKNI / CC2020)"
                                    value={plForm.data.sumber}
                                    onChange={(e) => plForm.setData('sumber', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <textarea
                                    placeholder="Deskripsi peran lulusan..."
                                    value={plForm.data.deskripsi}
                                    onChange={(e) => plForm.setData('deskripsi', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm sm:col-span-4"
                                    rows={2}
                                    required
                                />
                            </div>
                            <button
                                type="submit"
                                className="mt-3 rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                Simpan PL
                            </button>
                        </form>
                    )}
                </div>
            )}

            {tab === 2 && (
                <div className="space-y-6">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-1 text-base font-semibold text-slate-900">
                            Tahap 2: CPL Prodi & Matriks Pemetaan PL ↔ CPL
                        </h2>
                        <p className="mb-4 text-xs text-slate-500">
                            {isAdmin
                                ? 'Klik sel pada matriks untuk mengaktifkan/menonaktifkan relasi PL dan CPL.'
                                : 'Tampilan relasi Capaian Pembelajaran Lulusan terhadap Profil Lulusan.'}
                        </p>
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-xs">
                                <thead className="border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
                                    <tr>
                                        <th className="px-3 py-2.5">CPL</th>
                                        <th className="px-3 py-2.5">Kategori</th>
                                        <th className="px-3 py-2.5">Deskripsi CPL</th>
                                        {pls.map((pl) => (
                                            <th key={pl.id} className="px-2 py-2.5 text-center">
                                                {pl.kode}
                                            </th>
                                        ))}
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {cpls.map((cpl) => (
                                        <tr key={cpl.id}>
                                            <td className="px-3 py-2.5 font-bold text-blue-900">{cpl.kode}</td>
                                            <td className="px-3 py-2.5 text-slate-600">{cpl.kategori}</td>
                                            <td className="max-w-md px-3 py-2.5 text-slate-700">{cpl.deskripsi}</td>
                                            {pls.map((pl) => {
                                                const active = plCplSet.has(`${pl.id}-${cpl.id}`);
                                                return (
                                                    <td key={pl.id} className="px-2 py-2.5 text-center">
                                                        <button
                                                            type="button"
                                                            disabled={!isAdmin}
                                                            onClick={() =>
                                                                router.post(
                                                                    '/curriculum/pl-cpl/toggle',
                                                                    { profil_lulusan_id: pl.id, cpl_id: cpl.id },
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                            className={`inline-flex size-7 items-center justify-center rounded font-bold transition ${
                                                                active
                                                                    ? 'bg-emerald-100 text-emerald-800 ring-1 ring-emerald-300'
                                                                    : 'bg-slate-100 text-slate-400 hover:bg-slate-200'
                                                            }`}
                                                        >
                                                            {active ? '✓' : '·'}
                                                        </button>
                                                    </td>
                                                );
                                            })}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </section>

                    {isAdmin && (
                        <form onSubmit={submitCpl} className="rounded-xl border border-slate-200 bg-white p-5">
                            <h3 className="mb-3 text-sm font-semibold text-slate-900">Tambah CPL Prodi</h3>
                            <div className="grid gap-3 sm:grid-cols-3">
                                <input
                                    placeholder="Kode (CPL11)"
                                    value={cplForm.data.kode}
                                    onChange={(e) => cplForm.setData('kode', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <select
                                    value={cplForm.data.kategori}
                                    onChange={(e) => cplForm.setData('kategori', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                >
                                    <option value="Sikap">Sikap</option>
                                    <option value="Pengetahuan">Pengetahuan</option>
                                    <option value="Keterampilan Umum">Keterampilan Umum</option>
                                    <option value="Keterampilan Khusus">Keterampilan Khusus</option>
                                </select>
                                <input
                                    placeholder="Referensi SN-DIKTI (opsional)"
                                    value={cplForm.data.referensi_sndikti}
                                    onChange={(e) => cplForm.setData('referensi_sndikti', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                />
                                <textarea
                                    placeholder="Deskripsi CPL..."
                                    value={cplForm.data.deskripsi}
                                    onChange={(e) => cplForm.setData('deskripsi', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm sm:col-span-3"
                                    rows={2}
                                    required
                                />
                            </div>
                            <button
                                type="submit"
                                className="mt-3 rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                Simpan CPL
                            </button>
                        </form>
                    )}
                </div>
            )}

            {tab === 3 && (
                <div className="space-y-6">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <h2 className="text-base font-semibold text-slate-900">
                                    Tahap 3A: Bahan Kajian / Materi Pembelajaran ({bks.length} entri)
                                </h2>
                                <p className="text-xs text-slate-500">
                                    Diimpor dari Kurikulum OBE D4 TRKJ (Core & Elective IT2017 / SKKNI).
                                </p>
                            </div>
                            <input
                                type="search"
                                placeholder="Cari kode atau nama BK..."
                                value={bkFilter}
                                onChange={(e) => setBkFilter(e.target.value)}
                                className="w-64 rounded-lg border border-slate-300 px-3 py-1.5 text-xs"
                            />
                        </div>
                        <div className="max-h-96 overflow-y-auto">
                            <table className="w-full text-left text-xs">
                                <thead className="sticky top-0 border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
                                    <tr>
                                        <th className="px-3 py-2">Kode</th>
                                        <th className="px-3 py-2">Nama Bahan Kajian</th>
                                        <th className="px-3 py-2">Kelompok</th>
                                        <th className="px-3 py-2">Sifat</th>
                                        <th className="px-3 py-2">Referensi</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {filteredBks.map((bk) => (
                                        <tr key={bk.id}>
                                            <td className="px-3 py-2 font-bold text-blue-900">{bk.kode}</td>
                                            <td className="px-3 py-2 font-medium text-slate-900">{bk.nama}</td>
                                            <td className="px-3 py-2 text-slate-500">{bk.kelompok || '-'}</td>
                                            <td className="px-3 py-2">{bk.sifat}</td>
                                            <td className="px-3 py-2 text-slate-500">{bk.referensi || '-'}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </section>

                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-1 text-base font-semibold text-slate-900">
                            Tahap 3B: Peta Kontribusi Mata Kuliah terhadap CPL (CPL ↔ MK)
                        </h2>
                        <p className="mb-4 text-xs text-slate-500">
                            {isAdmin
                                ? 'Klik sel untuk mengaitkan atau melepas Mata Kuliah terhadap CPL.'
                                : 'Menunjukkan CPL yang dibebankan pada setiap mata kuliah.'}
                        </p>
                        <div className="max-h-[460px] overflow-auto">
                            <table className="w-full text-left text-xs">
                                <thead className="sticky top-0 border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
                                    <tr>
                                        <th className="px-3 py-2">Kode</th>
                                        <th className="px-3 py-2">Mata Kuliah</th>
                                        <th className="px-2 py-2 text-center">Sem</th>
                                        {cpls.map((cpl) => (
                                            <th key={cpl.id} className="px-1.5 py-2 text-center">
                                                {cpl.kode}
                                            </th>
                                        ))}
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100">
                                    {mks.map((mk) => (
                                        <tr key={mk.id}>
                                            <td className="px-3 py-2 font-semibold text-slate-700">{mk.kode}</td>
                                            <td className="px-3 py-2 font-medium text-slate-900">{mk.nama}</td>
                                            <td className="px-2 py-2 text-center">{mk.semester}</td>
                                            {cpls.map((cpl) => {
                                                const val = cplMkMap.get(`${cpl.id}-${mk.id}`);
                                                return (
                                                    <td key={cpl.id} className="px-1.5 py-2 text-center">
                                                        <button
                                                            type="button"
                                                            disabled={!isAdmin}
                                                            onClick={() =>
                                                                router.post(
                                                                    '/curriculum/cpl-mk/toggle',
                                                                    {
                                                                        cpl_id: cpl.id,
                                                                        mata_kuliah_id: mk.id,
                                                                        bobot_kontribusi: 2,
                                                                    },
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                            className={`inline-flex size-6 items-center justify-center rounded text-[11px] font-bold ${
                                                                val
                                                                    ? 'bg-blue-100 text-blue-900 ring-1 ring-blue-300'
                                                                    : 'bg-slate-50 text-slate-300 hover:bg-slate-100'
                                                            }`}
                                                        >
                                                            {val ?? '·'}
                                                        </button>
                                                    </td>
                                                );
                                            })}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </section>
                </div>
            )}

            {tab === 4 && (
                <div className="space-y-6">
                    <section className="grid gap-4 md:grid-cols-2">
                        {semesters.map(([sem, list]) => {
                            const totalSks = list.reduce((acc, m) => acc + m.sks, 0);
                            return (
                                <div key={sem} className="rounded-xl border border-slate-200 bg-white p-4">
                                    <div className="mb-3 flex items-center justify-between border-b border-slate-100 pb-2">
                                        <h3 className="text-sm font-bold text-slate-900">Semester {sem}</h3>
                                        <span className="rounded-full bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-900">
                                            {list.length} MK · {totalSks} SKS
                                        </span>
                                    </div>
                                    <div className="space-y-2">
                                        {list.map((mk) => (
                                            <div
                                                key={mk.id}
                                                className="flex items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-2 text-xs"
                                            >
                                                <div>
                                                    <span className="font-bold text-blue-900">{mk.kode}</span>{' '}
                                                    <span className="font-medium text-slate-900">{mk.nama}</span>
                                                </div>
                                                <div className="shrink-0 text-right text-slate-600">
                                                    {mk.sks} SKS ({mk.sks_teori}T/{mk.sks_praktik}P) · {mk.sifat}
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                </div>
                            );
                        })}
                    </section>

                    {isAdmin && (
                        <form onSubmit={submitMk} className="rounded-xl border border-slate-200 bg-white p-5">
                            <h3 className="mb-3 text-sm font-semibold text-slate-900">
                                Tambah Mata Kuliah ke Struktur Kurikulum
                            </h3>
                            <div className="grid gap-3 sm:grid-cols-6">
                                <input
                                    placeholder="Kode MK"
                                    value={mkForm.data.kode}
                                    onChange={(e) => mkForm.setData('kode', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <input
                                    placeholder="Nama Mata Kuliah"
                                    value={mkForm.data.nama}
                                    onChange={(e) => mkForm.setData('nama', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm sm:col-span-2"
                                    required
                                />
                                <input
                                    type="number"
                                    min={1}
                                    max={24}
                                    placeholder="SKS"
                                    value={mkForm.data.sks}
                                    onChange={(e) => mkForm.setData('sks', Number(e.target.value))}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <input
                                    type="number"
                                    min={1}
                                    max={8}
                                    placeholder="Sem"
                                    value={mkForm.data.semester}
                                    onChange={(e) => mkForm.setData('semester', Number(e.target.value))}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                    required
                                />
                                <select
                                    value={mkForm.data.sifat}
                                    onChange={(e) => mkForm.setData('sifat', e.target.value)}
                                    className="rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                >
                                    <option value="Wajib">Wajib</option>
                                    <option value="Pilihan">Pilihan</option>
                                </select>
                            </div>
                            <button
                                type="submit"
                                className="mt-3 rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                            >
                                Simpan Mata Kuliah
                            </button>
                        </form>
                    )}
                </div>
            )}

            {tab === 5 && (
                <div className="space-y-6">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <h2 className="text-base font-semibold text-slate-900">
                                    Tahap 5: Pemetaan CPMK & Sub-CPMK per Mata Kuliah
                                </h2>
                                <p className="text-xs text-slate-500">
                                    Mengikuti aturan penomoran standar Politala (`Sub-CPMK{`{kode}`}.{`{urut}`}`).
                                </p>
                            </div>
                            <select
                                value={selectedMkId}
                                onChange={(e) => setSelectedMkId(Number(e.target.value))}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs font-medium"
                            >
                                {mks.map((m) => (
                                    <option key={m.id} value={m.id}>
                                        Sem {m.semester} · {m.kode} — {m.nama}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <div className="mb-5 grid gap-3 sm:grid-cols-2">
                            {activeMkCpmks.map((c) => (
                                <div key={c.id} className="rounded-lg border border-blue-200 bg-blue-50/50 p-3">
                                    <span className="rounded bg-blue-900 px-2 py-0.5 text-xs font-bold text-white">
                                        {c.kode}
                                    </span>
                                    <p className="mt-1.5 text-xs text-slate-800">{c.deskripsi}</p>
                                </div>
                            ))}
                        </div>

                        <h3 className="mb-2 text-sm font-semibold text-slate-900">
                            Daftar Sub-CPMK ({activeMkSubs.length})
                        </h3>
                        <div className="space-y-2">
                            {activeMkSubs.map((s) => (
                                <div
                                    key={s.id}
                                    className="flex items-center justify-between gap-3 rounded-lg border border-slate-200 px-3 py-2 text-xs"
                                >
                                    <div>
                                        <span className="font-bold text-blue-900">{s.kode}</span> —{' '}
                                        <span className="text-slate-800">{s.uraian}</span>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.delete(`/curriculum/sub-cpmk/${s.id}`, { preserveScroll: true })
                                        }
                                        className="text-red-600 hover:underline"
                                    >
                                        Hapus
                                    </button>
                                </div>
                            ))}
                        </div>

                        <form
                            onSubmit={submitSub}
                            className="mt-5 grid gap-3 border-t border-slate-200 pt-4 sm:grid-cols-4"
                        >
                            <select
                                value={subForm.data.cpmk_id}
                                onChange={(e) => subForm.setData('cpmk_id', Number(e.target.value))}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                {(activeMkCpmks.length > 0 ? activeMkCpmks : cpmks).map((c) => (
                                    <option key={c.id} value={c.id}>
                                        {c.kode}
                                    </option>
                                ))}
                            </select>
                            <input
                                placeholder="Kode (kosongkan = otomatis)"
                                value={subForm.data.kode}
                                onChange={(e) => subForm.setData('kode', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                            <input
                                placeholder="Uraian Sub-CPMK (Mahasiswa mampu...)"
                                value={subForm.data.uraian}
                                onChange={(e) => subForm.setData('uraian', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs sm:col-span-2"
                                required
                            />
                            <button
                                type="submit"
                                className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800 sm:col-span-4 sm:w-fit"
                            >
                                + Tambah Sub-CPMK
                            </button>
                        </form>
                    </section>
                </div>
            )}

            {tab === 6 && (
                <section className="rounded-xl border border-slate-200 bg-white p-6">
                    <h2 className="text-base font-semibold text-slate-900">
                        Tahap 6: Metode Penilaian, Bobot Asesmen, & Akumulasi Ketercapaian CPL
                    </h2>
                    <p className="mt-1 text-sm text-slate-600">
                        Perancangan bobot penilaian (Project Based Learning, Case Method, Kuliah Formatif/Sumatif,
                        Praktikum) dilakukan langsung per RPS pada menu <strong>Penyusunan RPS</strong>, sedangkan input
                        nilai mahasiswa dan laporan akumulasi ketercapaian CPMK → CPL tersedia di menu{' '}
                        <strong>Penilaian & Capaian CPL</strong>.
                    </p>
                    <div className="mt-4 flex flex-wrap gap-3">
                        <a
                            href="/rps"
                            className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                        >
                            Buka Penyusunan RPS & Bobot →
                        </a>
                        <a
                            href="/assessments"
                            className="rounded-lg border border-slate-300 bg-white px-4 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100"
                        >
                            Buka Penilaian & Ketercapaian CPL →
                        </a>
                    </div>
                </section>
            )}
        </AppLayout>
    );
}

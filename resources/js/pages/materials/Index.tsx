import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import { postJson } from '../../lib/csrf';

interface RpsOption {
    id: number;
    mata_kuliah_id: number;
    mk_kode: string;
    mk_nama: string;
    semester: number;
}

interface SubCpmk {
    id: number;
    mata_kuliah_id: number;
    kode: string;
    uraian: string;
}

type SearchResult = {
    title: string;
    url: string;
    snippet: string;
    source: string;
};

interface ModulAjar {
    id: number;
    rps_document_id: number;
    pertemuan_ke: number;
    judul: string;
    jenis: string;
    tujuan_pembelajaran?: string | null;
    alat_bahan?: string | null;
    dasar_teori?: string | null;
    langkah_kerja?: string | null;
    lembar_kerja?: string | null;
    rubrik_evaluasi?: string | null;
}

interface BahanAjar {
    id: number;
    rps_document_id: number;
    judul: string;
    tipe: string;
    ringkasan?: string | null;
    konten_markdown?: string | null;
    sumber_url?: string | null;
    sumber_judul?: string | null;
}

export default function MaterialsIndex({
    rps_options,
    sub_cpmks,
    moduls,
    bahans,
}: {
    rps_options: RpsOption[];
    sub_cpmks: SubCpmk[];
    moduls: ModulAjar[];
    bahans: BahanAjar[];
}) {
    const [tab, setTab] = useState<'modul' | 'bahan' | 'search'>('modul');
    const [rpsId, setRpsId] = useState<number>(rps_options[0]?.id ?? 1);
    const selectedRps = rps_options.find((r) => r.id === rpsId);
    const availableSubs = sub_cpmks.filter((s) => s.mata_kuliah_id === selectedRps?.mata_kuliah_id);

    // Search Google state
    const [searchQuery, setSearchQuery] = useState('Konfigurasi Linux Server & Shell Scripting');
    const [searchMode, setSearchMode] = useState<'materi' | 'praktek'>('praktek');
    const [searching, setSearching] = useState(false);
    const [searchResults, setSearchResults] = useState<SearchResult[]>([]);
    const [searchError, setSearchError] = useState<string | null>(null);

    // Modul generator/editor state
    const [modulForm, setModulForm] = useState({
        sub_cpmk_id: (availableSubs[0]?.id ?? null) as number | null,
        pertemuan_ke: 1,
        topik: 'Instalasi & Konfigurasi Dasar',
        jenis: 'jobsheet_praktikum',
        judul: '',
        tujuan_pembelajaran: '',
        alat_bahan: '',
        dasar_teori: '',
        langkah_kerja: '',
        lembar_kerja: '',
        rubrik_evaluasi: '',
        referensi_google_json: [] as SearchResult[],
    });
    const [generatingModul, setGeneratingModul] = useState(false);

    // Bahan generator/editor state
    const [bahanForm, setBahanForm] = useState({
        sub_cpmk_id: (availableSubs[0]?.id ?? null) as number | null,
        topik: 'Konsep & Implementasi Praktis',
        tipe: 'handout',
        judul: '',
        ringkasan: '',
        konten_markdown: '',
        sumber_url: '',
        sumber_judul: '',
        referensi_google_json: [] as SearchResult[],
    });
    const [generatingBahan, setGeneratingBahan] = useState(false);

    const handleSearch = async (e: FormEvent) => {
        e.preventDefault();
        setSearching(true);
        setSearchError(null);
        try {
            const results = await postJson<SearchResult[]>('/materials/search-google', {
                query: searchQuery,
                mode: searchMode,
            });
            setSearchResults(results);
        } catch (err) {
            setSearchError(err instanceof Error ? err.message : 'Gagal mencari referensi web.');
        } finally {
            setSearching(false);
        }
    };

    const handleGenerateModul = async () => {
        setGeneratingModul(true);
        try {
            const draft = await postJson<{
                judul: string;
                jenis: string;
                tujuan_pembelajaran: string;
                alat_bahan: string;
                dasar_teori: string;
                langkah_kerja: string;
                lembar_kerja: string;
                rubrik_evaluasi: string;
                referensi_google: SearchResult[];
            }>('/materials/generate-modul', {
                rps_document_id: rpsId,
                sub_cpmk_id: modulForm.sub_cpmk_id,
                pertemuan_ke: modulForm.pertemuan_ke,
                topik: modulForm.topik,
                jenis: modulForm.jenis,
            });
            setModulForm((prev) => ({
                ...prev,
                judul: draft.judul,
                tujuan_pembelajaran: draft.tujuan_pembelajaran,
                alat_bahan: draft.alat_bahan,
                dasar_teori: draft.dasar_teori,
                langkah_kerja: draft.langkah_kerja,
                lembar_kerja: draft.lembar_kerja,
                rubrik_evaluasi: draft.rubrik_evaluasi,
                referensi_google_json: draft.referensi_google,
            }));
        } finally {
            setGeneratingModul(false);
        }
    };

    const saveModul = (e: FormEvent) => {
        e.preventDefault();
        router.post('/materials/moduls', {
            rps_document_id: rpsId,
            ...modulForm,
        });
    };

    const handleGenerateBahan = async () => {
        setGeneratingBahan(true);
        try {
            const draft = await postJson<{
                judul: string;
                tipe: string;
                ringkasan: string;
                konten_markdown: string;
                sumber_url: string;
                sumber_judul: string;
                referensi_google: SearchResult[];
            }>('/materials/generate-bahan', {
                rps_document_id: rpsId,
                sub_cpmk_id: bahanForm.sub_cpmk_id,
                topik: bahanForm.topik,
                tipe: bahanForm.tipe,
            });
            setBahanForm((prev) => ({
                ...prev,
                judul: draft.judul,
                ringkasan: draft.ringkasan,
                konten_markdown: draft.konten_markdown,
                sumber_url: draft.sumber_url,
                sumber_judul: draft.sumber_judul,
                referensi_google_json: draft.referensi_google,
            }));
        } finally {
            setGeneratingBahan(false);
        }
    };

    const saveBahan = (e: FormEvent) => {
        e.preventDefault();
        router.post('/materials/bahans', {
            rps_document_id: rpsId,
            ...bahanForm,
        });
    };

    return (
        <AppLayout
            title="Modul Ajar, Bahan Ajar & Pencarian Google"
            subtitle="Susun Jobsheet Praktikum dan Handout Materi secara otomatis berdasarkan hasil pencarian web/Google dan Sub-CPMK."
        >
            <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-wrap gap-2">
                    {[
                        { id: 'modul', label: `Modul Ajar / Jobsheet (${moduls.length})` },
                        { id: 'bahan', label: `Bahan Ajar & Handout (${bahans.length})` },
                        { id: 'search', label: 'Pencarian Referensi Google / Web' },
                    ].map((t) => (
                        <button
                            key={t.id}
                            type="button"
                            onClick={() => setTab(t.id as typeof tab)}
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

                <select
                    value={rpsId}
                    onChange={(e) => setRpsId(Number(e.target.value))}
                    className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs font-medium"
                >
                    {rps_options.map((r) => (
                        <option key={r.id} value={r.id}>
                            RPS: {r.mk_kode} — {r.mk_nama}
                        </option>
                    ))}
                </select>
            </div>

            {tab === 'search' && (
                <div className="space-y-5">
                    <form onSubmit={handleSearch} className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-base font-semibold text-slate-900">
                            Cari Materi Kuliah & Skenario Praktek via Google / Web Search
                        </h2>
                        <div className="flex flex-wrap gap-2">
                            <input
                                value={searchQuery}
                                onChange={(e) => setSearchQuery(e.target.value)}
                                placeholder="Contoh: VLAN routing Cisco Packet Tracer, Docker Swarm, Design Brief..."
                                className="min-w-64 flex-1 rounded-lg border border-slate-300 px-3 py-2 text-sm"
                                required
                            />
                            <select
                                value={searchMode}
                                onChange={(e) => setSearchMode(e.target.value as 'materi' | 'praktek')}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs font-medium"
                            >
                                <option value="praktek">Mode Praktek / Jobsheet</option>
                                <option value="materi">Mode Materi / Teori</option>
                            </select>
                            <button
                                type="submit"
                                disabled={searching}
                                className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800 disabled:opacity-60"
                            >
                                {searching ? 'Mencari...' : 'Cari di Google / Web'}
                            </button>
                        </div>
                        {searchError && <p className="mt-2 text-xs text-red-600">{searchError}</p>}
                    </form>

                    <div className="grid gap-3 md:grid-cols-2">
                        {searchResults.map((res, idx) => (
                            <div key={idx} className="rounded-xl border border-slate-200 bg-white p-4">
                                <div className="flex items-center justify-between gap-2">
                                    <span className="rounded bg-blue-50 px-2 py-0.5 text-[10px] font-bold uppercase text-blue-900">
                                        {res.source}
                                    </span>
                                    <a
                                        href={res.url}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="text-xs font-medium text-blue-700 hover:underline"
                                    >
                                        Buka Sumber ↗
                                    </a>
                                </div>
                                <h3 className="mt-2 text-sm font-bold text-slate-900">{res.title}</h3>
                                <p className="mt-1 text-xs leading-relaxed text-slate-600">{res.snippet}</p>
                                <div className="mt-3 flex gap-2">
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setModulForm((p) => ({
                                                ...p,
                                                topik: res.title,
                                                dasar_teori: `${res.snippet}\n\nSumber: ${res.url}`,
                                            }));
                                            setTab('modul');
                                        }}
                                        className="rounded border border-blue-200 bg-blue-50 px-2.5 py-1 text-[11px] font-semibold text-blue-900 hover:bg-blue-100"
                                    >
                                        Jadikan Modul Praktek
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setBahanForm((p) => ({
                                                ...p,
                                                topik: res.title,
                                                judul: res.title,
                                                ringkasan: res.snippet,
                                                sumber_url: res.url,
                                                sumber_judul: res.title,
                                                konten_markdown: `# ${res.title}\n\n${res.snippet}\n\nSumber: [${res.title}](${res.url})`,
                                            }));
                                            setTab('bahan');
                                        }}
                                        className="rounded border border-emerald-200 bg-emerald-50 px-2.5 py-1 text-[11px] font-semibold text-emerald-900 hover:bg-emerald-100"
                                    >
                                        Jadikan Bahan Ajar
                                    </button>
                                </div>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            {tab === 'modul' && (
                <div className="grid gap-6 lg:grid-cols-2">
                    <form onSubmit={saveModul} className="space-y-3 rounded-xl border border-slate-200 bg-white p-5">
                        <div className="flex items-center justify-between gap-2">
                            <h2 className="text-base font-semibold text-slate-900">Penyusun Modul Ajar / Jobsheet</h2>
                            <button
                                type="button"
                                onClick={handleGenerateModul}
                                disabled={generatingModul}
                                className="rounded-lg bg-emerald-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-600 disabled:opacity-60"
                            >
                                {generatingModul ? 'Menyusun...' : 'Auto-Generate (Google + AI)'}
                            </button>
                        </div>

                        <div className="grid gap-2 sm:grid-cols-3">
                            <input
                                type="number"
                                min={1}
                                max={16}
                                value={modulForm.pertemuan_ke}
                                onChange={(e) => setModulForm({ ...modulForm, pertemuan_ke: Number(e.target.value) })}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                placeholder="Pertemuan"
                            />
                            <select
                                value={modulForm.jenis}
                                onChange={(e) => setModulForm({ ...modulForm, jenis: e.target.value })}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                <option value="jobsheet_praktikum">Jobsheet Praktikum</option>
                                <option value="modul_teori">Modul Teori</option>
                                <option value="studi_kasus">Case Method</option>
                                <option value="project_brief">Project Based Learning</option>
                            </select>
                            <select
                                value={modulForm.sub_cpmk_id ?? ''}
                                onChange={(e) =>
                                    setModulForm({
                                        ...modulForm,
                                        sub_cpmk_id: e.target.value ? Number(e.target.value) : null,
                                    })
                                }
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                <option value="">Pilih Sub-CPMK (opsional)</option>
                                {availableSubs.map((s) => (
                                    <option key={s.id} value={s.id}>
                                        {s.kode}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <input
                            placeholder="Topik Praktikum/Materi untuk Pencarian & Generate"
                            value={modulForm.topik}
                            onChange={(e) => setModulForm({ ...modulForm, topik: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <input
                            placeholder="Judul Modul Ajar"
                            value={modulForm.judul}
                            onChange={(e) => setModulForm({ ...modulForm, judul: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs font-medium"
                            required
                        />
                        <textarea
                            rows={2}
                            placeholder="Tujuan Pembelajaran"
                            value={modulForm.tujuan_pembelajaran}
                            onChange={(e) => setModulForm({ ...modulForm, tujuan_pembelajaran: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <textarea
                            rows={2}
                            placeholder="Alat, Bahan & Perangkat Lunak"
                            value={modulForm.alat_bahan}
                            onChange={(e) => setModulForm({ ...modulForm, alat_bahan: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <textarea
                            rows={3}
                            placeholder="Dasar Teori"
                            value={modulForm.dasar_teori}
                            onChange={(e) => setModulForm({ ...modulForm, dasar_teori: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <textarea
                            rows={4}
                            placeholder="Langkah Kerja Praktikum"
                            value={modulForm.langkah_kerja}
                            onChange={(e) => setModulForm({ ...modulForm, langkah_kerja: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <textarea
                            rows={2}
                            placeholder="Lembar Kerja & Rubrik Evaluasi"
                            value={modulForm.lembar_kerja}
                            onChange={(e) => setModulForm({ ...modulForm, lembar_kerja: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />

                        <button
                            type="submit"
                            className="w-full rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                        >
                            Simpan Modul Ajar
                        </button>
                    </form>

                    <section className="space-y-3">
                        <h2 className="text-base font-semibold text-slate-900">Daftar Modul Ajar Tersimpan</h2>
                        {moduls.map((m) => (
                            <div key={m.id} className="rounded-xl border border-slate-200 bg-white p-4">
                                <div className="flex items-center justify-between gap-2">
                                    <span className="rounded bg-blue-900 px-2 py-0.5 text-[11px] font-bold text-white">
                                        Pertemuan {m.pertemuan_ke} · {m.jenis}
                                    </span>
                                    <div className="flex gap-2 text-xs">
                                        <a
                                            href={`/materials/moduls/${m.id}/export-docx`}
                                            className="font-semibold text-blue-700 hover:underline"
                                        >
                                            Export .DOCX
                                        </a>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(`/materials/moduls/${m.id}`)}
                                            className="text-red-600 hover:underline"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </div>
                                <h3 className="mt-2 text-sm font-bold text-slate-900">{m.judul}</h3>
                                <p className="mt-1 whitespace-pre-line text-xs text-slate-600">
                                    {m.tujuan_pembelajaran}
                                </p>
                            </div>
                        ))}
                    </section>
                </div>
            )}

            {tab === 'bahan' && (
                <div className="grid gap-6 lg:grid-cols-2">
                    <form onSubmit={saveBahan} className="space-y-3 rounded-xl border border-slate-200 bg-white p-5">
                        <div className="flex items-center justify-between gap-2">
                            <h2 className="text-base font-semibold text-slate-900">Penyusun Bahan Ajar & Handout</h2>
                            <button
                                type="button"
                                onClick={handleGenerateBahan}
                                disabled={generatingBahan}
                                className="rounded-lg bg-emerald-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-600 disabled:opacity-60"
                            >
                                {generatingBahan ? 'Menyusun...' : 'Auto-Generate (Google + AI)'}
                            </button>
                        </div>

                        <div className="grid gap-2 sm:grid-cols-2">
                            <input
                                placeholder="Topik Pencarian Materi"
                                value={bahanForm.topik}
                                onChange={(e) => setBahanForm({ ...bahanForm, topik: e.target.value })}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                            <select
                                value={bahanForm.tipe}
                                onChange={(e) => setBahanForm({ ...bahanForm, tipe: e.target.value })}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                <option value="handout">Handout / Modul Bacaan</option>
                                <option value="slide">Materi Presentasi</option>
                                <option value="tutorial_praktek">Tutorial Praktek</option>
                                <option value="referensi_web">Referensi Web</option>
                            </select>
                        </div>

                        <input
                            placeholder="Judul Bahan Ajar"
                            value={bahanForm.judul}
                            onChange={(e) => setBahanForm({ ...bahanForm, judul: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs font-medium"
                            required
                        />
                        <textarea
                            rows={2}
                            placeholder="Ringkasan Materi"
                            value={bahanForm.ringkasan}
                            onChange={(e) => setBahanForm({ ...bahanForm, ringkasan: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                        <textarea
                            rows={6}
                            placeholder="Konten Bahan Ajar (Markdown / Narasi)"
                            value={bahanForm.konten_markdown}
                            onChange={(e) => setBahanForm({ ...bahanForm, konten_markdown: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
                        />
                        <input
                            placeholder="URL Sumber Referensi Utama"
                            value={bahanForm.sumber_url}
                            onChange={(e) => setBahanForm({ ...bahanForm, sumber_url: e.target.value })}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />

                        <button
                            type="submit"
                            className="w-full rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                        >
                            Simpan Bahan Ajar
                        </button>
                    </form>

                    <section className="space-y-3">
                        <h2 className="text-base font-semibold text-slate-900">Daftar Bahan Ajar Tersimpan</h2>
                        {bahans.map((b) => (
                            <div key={b.id} className="rounded-xl border border-slate-200 bg-white p-4">
                                <div className="flex items-center justify-between gap-2">
                                    <span className="rounded bg-emerald-100 px-2 py-0.5 text-[11px] font-bold uppercase text-emerald-900">
                                        {b.tipe}
                                    </span>
                                    <div className="flex gap-2 text-xs">
                                        <a
                                            href={`/materials/bahans/${b.id}/export-docx`}
                                            className="font-semibold text-blue-700 hover:underline"
                                        >
                                            Export .DOCX
                                        </a>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(`/materials/bahans/${b.id}`)}
                                            className="text-red-600 hover:underline"
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </div>
                                <h3 className="mt-2 text-sm font-bold text-slate-900">{b.judul}</h3>
                                <p className="mt-1 text-xs text-slate-600">{b.ringkasan}</p>
                            </div>
                        ))}
                    </section>
                </div>
            )}
        </AppLayout>
    );
}

import { router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { AuthUser } from '../../lib/csrf';

export default function SettingsIndex({
    users,
    api_settings,
}: {
    users: AuthUser[];
    api_settings: Record<string, string>;
}) {
    const [cacheBust, setCacheBust] = useState<number>(() => Date.now());
    const [editingId, setEditingId] = useState<number | null>(null);
    const [createTtdPreview, setCreateTtdPreview] = useState<string | null>(null);
    const [editTtdPreview, setEditTtdPreview] = useState<string | null>(null);

    const userForm = useForm<{
        name: string;
        email: string;
        password: string;
        role: string;
        nip: string;
        jabatan: string;
        ttd_file: File | null;
    }>({
        name: '',
        email: '',
        password: '',
        role: 'dosen',
        nip: '',
        jabatan: 'Dosen',
        ttd_file: null,
    });

    const editForm = useForm<{
        name: string;
        email: string;
        password: string;
        role: string;
        nip: string;
        jabatan: string;
        remove_ttd: boolean;
        ttd_file: File | null;
    }>({
        name: '',
        email: '',
        password: '',
        role: 'dosen',
        nip: '',
        jabatan: '',
        remove_ttd: false,
        ttd_file: null,
    });

    const apiForm = useForm({
        serper_api_key: api_settings.serper_api_key ?? '',
        google_search_api_key: api_settings.google_search_api_key ?? '',
        google_search_cx: api_settings.google_search_cx ?? '',
        openai_api_key: api_settings.openai_api_key ?? '',
        openai_base_url: api_settings.openai_base_url ?? 'https://api.openai.com/v1',
        openai_model: api_settings.openai_model ?? 'gpt-4o-mini',
    });

    const startEdit = (u: AuthUser) => {
        if (editTtdPreview) {
            URL.revokeObjectURL(editTtdPreview);
            setEditTtdPreview(null);
        }
        setEditingId(u.id);
        editForm.setData({
            name: u.name ?? '',
            email: u.email ?? '',
            password: '',
            role: u.role ?? 'dosen',
            nip: u.nip ?? '',
            jabatan: u.jabatan ?? '',
            remove_ttd: false,
            ttd_file: null,
        });
    };

    const cancelEdit = () => {
        if (editTtdPreview) {
            URL.revokeObjectURL(editTtdPreview);
            setEditTtdPreview(null);
        }
        setEditingId(null);
    };

    const submitUser = (e: FormEvent) => {
        e.preventDefault();
        userForm.post('/settings/users', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                userForm.reset('name', 'email', 'password', 'nip', 'ttd_file');
                if (createTtdPreview) {
                    URL.revokeObjectURL(createTtdPreview);
                    setCreateTtdPreview(null);
                }
                setCacheBust(Date.now());
            },
        });
    };

    const submitEditUser = (e: FormEvent, userId: number) => {
        e.preventDefault();
        editForm.post(`/settings/users/${userId}`, {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                if (editTtdPreview) {
                    URL.revokeObjectURL(editTtdPreview);
                    setEditTtdPreview(null);
                }
                setEditingId(null);
                setCacheBust(Date.now());
            },
        });
    };

    const submitApi = (e: FormEvent) => {
        e.preventDefault();
        apiForm.post('/settings/api');
    };

    return (
        <AppLayout
            title="Pengaturan Admin, Akun & Integrasi Google/AI"
            subtitle="Kelola akun Admin & Dosen Prodi D4 TRKJ (termasuk edit nama & TTD untuk RPS) serta API key opsional Google Search & LLM."
        >
            <div className="grid gap-6 lg:grid-cols-2">
                <div className="space-y-6">
                    <section className="rounded-xl border border-slate-200 bg-white p-5">
                        <h2 className="mb-3 text-base font-semibold text-slate-900">
                            Pengguna Terdaftar ({users.length})
                        </h2>
                        <div className="space-y-3">
                            {users.map((u) => {
                                const isEditing = editingId === u.id;
                                const existingTtd =
                                    u.ttd_path && !(isEditing && editForm.data.remove_ttd)
                                        ? `/users/${u.id}/ttd?v=${cacheBust}`
                                        : null;
                                const shownEditTtd = isEditing ? (editTtdPreview ?? existingTtd) : existingTtd;

                                return (
                                    <div
                                        key={u.id}
                                        className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs"
                                    >
                                        <div className="flex items-center justify-between gap-3">
                                            <div className="min-w-0">
                                                <p className="font-semibold text-slate-900">
                                                    {u.name}{' '}
                                                    <span className="ml-1 rounded bg-blue-100 px-1.5 py-0.5 text-[10px] font-bold uppercase text-blue-800">
                                                        {u.role}
                                                    </span>
                                                </p>
                                                <p className="text-slate-500">
                                                    {u.email}
                                                    {u.nip ? ` · NIP ${u.nip}` : ''}
                                                    {u.jabatan ? ` · ${u.jabatan}` : ''}
                                                </p>
                                            </div>
                                            <div className="flex shrink-0 items-center gap-3">
                                                <div className="flex h-9 w-20 items-center justify-center rounded border border-slate-200 bg-white px-1">
                                                    {u.ttd_path ? (
                                                        <img
                                                            src={`/users/${u.id}/ttd?v=${cacheBust}`}
                                                            alt={`TTD ${u.name}`}
                                                            className="max-h-8 max-w-18 object-contain"
                                                        />
                                                    ) : (
                                                        <span className="text-[10px] text-slate-400">No TTD</span>
                                                    )}
                                                </div>
                                                <button
                                                    type="button"
                                                    onClick={() => (isEditing ? cancelEdit() : startEdit(u))}
                                                    className="font-medium text-indigo-700 hover:underline"
                                                >
                                                    {isEditing ? 'Tutup' : 'Edit'}
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => router.delete(`/settings/users/${u.id}`)}
                                                    className="text-red-600 hover:underline"
                                                >
                                                    Hapus
                                                </button>
                                            </div>
                                        </div>

                                        {isEditing && (
                                            <form
                                                onSubmit={(e) => submitEditUser(e, u.id)}
                                                className="mt-3 space-y-2.5 border-t border-slate-200 pt-3"
                                            >
                                                <div className="grid gap-2 sm:grid-cols-2">
                                                    <input
                                                        placeholder="Nama Lengkap & Gelar"
                                                        value={editForm.data.name}
                                                        onChange={(e) => editForm.setData('name', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                        required
                                                    />
                                                    <input
                                                        type="email"
                                                        placeholder="Email"
                                                        value={editForm.data.email}
                                                        onChange={(e) => editForm.setData('email', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                        required
                                                    />
                                                </div>
                                                <div className="grid gap-2 sm:grid-cols-4">
                                                    <select
                                                        value={editForm.data.role}
                                                        onChange={(e) => editForm.setData('role', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                    >
                                                        <option value="dosen">Dosen</option>
                                                        <option value="admin">Admin</option>
                                                    </select>
                                                    <input
                                                        placeholder="NIP"
                                                        value={editForm.data.nip}
                                                        onChange={(e) => editForm.setData('nip', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                    />
                                                    <input
                                                        placeholder="Jabatan"
                                                        value={editForm.data.jabatan}
                                                        onChange={(e) => editForm.setData('jabatan', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                    />
                                                    <input
                                                        type="password"
                                                        placeholder="Password baru (opsional)"
                                                        value={editForm.data.password}
                                                        onChange={(e) => editForm.setData('password', e.target.value)}
                                                        className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs"
                                                    />
                                                </div>

                                                <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-white p-2">
                                                    <div className="flex flex-wrap items-center gap-2">
                                                        <label className="cursor-pointer rounded border border-indigo-300 bg-indigo-50 px-2.5 py-1 text-[11px] font-medium text-indigo-700 hover:bg-indigo-100">
                                                            Upload TTD (PNG/JPG)
                                                            <input
                                                                type="file"
                                                                accept="image/png,image/jpeg,image/webp"
                                                                className="hidden"
                                                                onChange={(e) => {
                                                                    const f = e.target.files?.[0] ?? null;
                                                                    if (editTtdPreview) {
                                                                        URL.revokeObjectURL(editTtdPreview);
                                                                    }
                                                                    setEditTtdPreview(
                                                                        f ? URL.createObjectURL(f) : null,
                                                                    );
                                                                    editForm.setData((prev) => ({
                                                                        ...prev,
                                                                        ttd_file: f,
                                                                        remove_ttd: false,
                                                                    }));
                                                                }}
                                                            />
                                                        </label>
                                                        {u.ttd_path && !editForm.data.remove_ttd && (
                                                            <button
                                                                type="button"
                                                                onClick={() => {
                                                                    if (editTtdPreview) {
                                                                        URL.revokeObjectURL(editTtdPreview);
                                                                        setEditTtdPreview(null);
                                                                    }
                                                                    editForm.setData((prev) => ({
                                                                        ...prev,
                                                                        ttd_file: null,
                                                                        remove_ttd: true,
                                                                    }));
                                                                }}
                                                                className="rounded border border-rose-200 px-2 py-1 text-[11px] text-rose-600 hover:bg-rose-50"
                                                            >
                                                                Hapus TTD
                                                            </button>
                                                        )}
                                                        {editForm.data.remove_ttd && (
                                                            <span className="text-[11px] text-amber-700">
                                                                TTD akan dihapus
                                                            </span>
                                                        )}
                                                    </div>
                                                    {shownEditTtd && (
                                                        <img
                                                            src={shownEditTtd}
                                                            alt="Preview TTD"
                                                            className="h-10 max-w-28 object-contain"
                                                        />
                                                    )}
                                                </div>

                                                <div className="flex justify-end gap-2">
                                                    <button
                                                        type="button"
                                                        onClick={cancelEdit}
                                                        className="rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs text-slate-600 hover:bg-slate-100"
                                                    >
                                                        Batal
                                                    </button>
                                                    <button
                                                        type="submit"
                                                        disabled={editForm.processing}
                                                        className="rounded-lg bg-indigo-700 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-800 disabled:opacity-50"
                                                    >
                                                        {editForm.processing ? 'Menyimpan...' : 'Simpan Perubahan'}
                                                    </button>
                                                </div>
                                            </form>
                                        )}
                                    </div>
                                );
                            })}
                        </div>
                    </section>

                    <form onSubmit={submitUser} className="space-y-3 rounded-xl border border-slate-200 bg-white p-5">
                        <h3 className="text-sm font-semibold text-slate-900">Tambah Akun Admin / Dosen</h3>
                        <input
                            placeholder="Nama Lengkap & Gelar"
                            value={userForm.data.name}
                            onChange={(e) => userForm.setData('name', e.target.value)}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            required
                        />
                        <div className="grid gap-2 sm:grid-cols-2">
                            <input
                                type="email"
                                placeholder="Email"
                                value={userForm.data.email}
                                onChange={(e) => userForm.setData('email', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                required
                            />
                            <input
                                type="password"
                                placeholder="Kata Sandi (min 6 karakter)"
                                value={userForm.data.password}
                                onChange={(e) => userForm.setData('password', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                                required
                            />
                        </div>
                        <div className="grid gap-2 sm:grid-cols-3">
                            <select
                                value={userForm.data.role}
                                onChange={(e) => userForm.setData('role', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            >
                                <option value="dosen">Dosen</option>
                                <option value="admin">Admin</option>
                            </select>
                            <input
                                placeholder="NIP"
                                value={userForm.data.nip}
                                onChange={(e) => userForm.setData('nip', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                            <input
                                placeholder="Jabatan"
                                value={userForm.data.jabatan}
                                onChange={(e) => userForm.setData('jabatan', e.target.value)}
                                className="rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>
                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 p-2.5">
                            <label className="cursor-pointer rounded border border-indigo-300 bg-white px-2.5 py-1 text-xs font-medium text-indigo-700 hover:bg-indigo-50">
                                Upload TTD Awal (Opsional · PNG/JPG)
                                <input
                                    type="file"
                                    accept="image/png,image/jpeg,image/webp"
                                    className="hidden"
                                    onChange={(e) => {
                                        const f = e.target.files?.[0] ?? null;
                                        if (createTtdPreview) {
                                            URL.revokeObjectURL(createTtdPreview);
                                        }
                                        setCreateTtdPreview(f ? URL.createObjectURL(f) : null);
                                        userForm.setData('ttd_file', f);
                                    }}
                                />
                            </label>
                            {createTtdPreview && (
                                <img
                                    src={createTtdPreview}
                                    alt="Preview TTD Baru"
                                    className="h-10 max-w-28 object-contain"
                                />
                            )}
                        </div>
                        <button
                            type="submit"
                            disabled={userForm.processing}
                            className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800 disabled:opacity-50"
                        >
                            + Simpan Pengguna
                        </button>
                    </form>
                </div>

                <form onSubmit={submitApi} className="space-y-3 rounded-xl border border-slate-200 bg-white p-5 h-fit">
                    <h2 className="text-base font-semibold text-slate-900">
                        Integrasi Google Search & AI LLM (Opsional)
                    </h2>
                    <p className="text-xs text-slate-500">
                        Tanpa API key, pencarian web publik dan generator OBE deterministik tetap berjalan otomatis. Isi
                        kredensial berikut jika ingin memakai Google Search API (Serper / Google CSE) atau LLM
                        (OpenAI/Gemini/Ollama).
                    </p>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-600">
                            Serper.dev API Key (Google Search)
                        </label>
                        <input
                            type="password"
                            value={apiForm.data.serper_api_key}
                            onChange={(e) => apiForm.setData('serper_api_key', e.target.value)}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                    </div>
                    <div className="grid gap-2 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">Google CSE API Key</label>
                            <input
                                type="password"
                                value={apiForm.data.google_search_api_key}
                                onChange={(e) => apiForm.setData('google_search_api_key', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">Google CSE CX ID</label>
                            <input
                                value={apiForm.data.google_search_cx}
                                onChange={(e) => apiForm.setData('google_search_cx', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>
                    </div>
                    <div>
                        <label className="mb-1 block text-xs font-medium text-slate-600">
                            OpenAI / Compatible API Key
                        </label>
                        <input
                            type="password"
                            value={apiForm.data.openai_api_key}
                            onChange={(e) => apiForm.setData('openai_api_key', e.target.value)}
                            className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                        />
                    </div>
                    <div className="grid gap-2 sm:grid-cols-2">
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">LLM Base URL</label>
                            <input
                                value={apiForm.data.openai_base_url}
                                onChange={(e) => apiForm.setData('openai_base_url', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-medium text-slate-600">Model</label>
                            <input
                                value={apiForm.data.openai_model}
                                onChange={(e) => apiForm.setData('openai_model', e.target.value)}
                                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-xs"
                            />
                        </div>
                    </div>
                    <button
                        type="submit"
                        className="rounded-lg bg-blue-900 px-4 py-2 text-xs font-semibold text-white hover:bg-blue-800"
                    >
                        Simpan Pengaturan API
                    </button>
                </form>
            </div>
        </AppLayout>
    );
}

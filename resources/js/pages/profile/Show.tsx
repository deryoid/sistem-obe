import { useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';
import AppLayout from '../../layouts/AppLayout';
import type { AuthUser } from '../../lib/csrf';

interface ProfileProps {
    profile: AuthUser;
}

export default function ProfileShow({ profile }: ProfileProps) {
    const [previewUrl, setPreviewUrl] = useState<string | null>(null);
    const [cacheBust, setCacheBust] = useState<number>(() => Date.now());

    const form = useForm<{
        name: string;
        nip: string;
        jabatan: string;
        password: string;
        remove_ttd: boolean;
        ttd_file: File | null;
    }>({
        name: profile.name ?? '',
        nip: profile.nip ?? '',
        jabatan: profile.jabatan ?? '',
        password: '',
        remove_ttd: false,
        ttd_file: null,
    });

    const handleFileChange = (file: File | null) => {
        form.setData((prev) => ({
            ...prev,
            ttd_file: file,
            remove_ttd: false,
        }));
        if (previewUrl) {
            URL.revokeObjectURL(previewUrl);
        }
        setPreviewUrl(file ? URL.createObjectURL(file) : null);
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/profile', {
            forceFormData: true,
            preserveScroll: true,
            onSuccess: () => {
                form.setData((prev) => ({
                    ...prev,
                    password: '',
                    ttd_file: null,
                    remove_ttd: false,
                }));
                if (previewUrl) {
                    URL.revokeObjectURL(previewUrl);
                    setPreviewUrl(null);
                }
                setCacheBust(Date.now());
            },
        });
    };

    const existingTtdUrl = profile.ttd_path && !form.data.remove_ttd ? `/users/${profile.id}/ttd?v=${cacheBust}` : null;
    const shownTtdUrl = previewUrl ?? existingTtdUrl;

    return (
        <AppLayout title="Profil & Tanda Tangan Digital">
            <div className="mx-auto max-w-3xl space-y-6">
                <div className="rounded-xl border border-slate-200 bg-white p-6 shadow-sm">
                    <div className="mb-5 border-b border-slate-100 pb-4">
                        <h2 className="text-lg font-semibold text-slate-900">Identitas Penyusun & Pengesah RPS</h2>
                        <p className="mt-1 text-sm text-slate-600">
                            Perbarui nama lengkap (beserta gelar), NIP, jabatan, serta gambar tanda tangan (TTD) agar
                            dapat dipilih dan disematkan otomatis pada dokumen RPS.
                        </p>
                    </div>

                    <form onSubmit={handleSubmit} className="space-y-4">
                        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                            <div className="md:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Nama Lengkap & Gelar (tampil di RPS)
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    placeholder="Contoh: Eka Wahyu Sholeha, S.Kom., M.Cs."
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                                />
                                {form.errors.name && <p className="mt-1 text-xs text-rose-600">{form.errors.name}</p>}
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Email Akun</label>
                                <input
                                    type="email"
                                    disabled
                                    value={profile.email}
                                    className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-500"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Peran</label>
                                <input
                                    type="text"
                                    disabled
                                    value={profile.role === 'admin' ? 'Admin Prodi' : 'Dosen'}
                                    className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-500"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">NIP</label>
                                <input
                                    type="text"
                                    value={form.data.nip}
                                    onChange={(e) => form.setData('nip', e.target.value)}
                                    placeholder="Contoh: 199608252022032005"
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-medium text-slate-700">Jabatan</label>
                                <input
                                    type="text"
                                    value={form.data.jabatan}
                                    onChange={(e) => form.setData('jabatan', e.target.value)}
                                    placeholder="Contoh: Koordinator Prodi TRKJ / Dosen Pengampu"
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                                />
                            </div>

                            <div className="md:col-span-2">
                                <label className="mb-1 block text-xs font-medium text-slate-700">
                                    Password Baru (opsional, kosongkan jika tidak diubah)
                                </label>
                                <input
                                    type="password"
                                    value={form.data.password}
                                    onChange={(e) => form.setData('password', e.target.value)}
                                    placeholder="Minimal 6 karakter jika ingin mengubah password"
                                    className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                                />
                                {form.errors.password && (
                                    <p className="mt-1 text-xs text-rose-600">{form.errors.password}</p>
                                )}
                            </div>
                        </div>

                        <div className="rounded-lg border border-slate-200 bg-slate-50 p-4">
                            <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                                <div>
                                    <h3 className="text-sm font-semibold text-slate-800">Gambar Tanda Tangan (TTD)</h3>
                                    <p className="mt-0.5 text-xs text-slate-600">
                                        Format PNG/JPG/WebP (disarankan PNG transparan). Digunakan pada kolom
                                        Pengesahan/Otorisasi saat pratinjau dan ekspor DOCX RPS.
                                    </p>
                                    <div className="mt-3 flex flex-wrap items-center gap-3">
                                        <label className="inline-flex cursor-pointer items-center rounded-lg border border-indigo-300 bg-white px-3 py-1.5 text-xs font-medium text-indigo-700 hover:bg-indigo-50">
                                            Pilih File TTD
                                            <input
                                                type="file"
                                                accept="image/png,image/jpeg,image/webp"
                                                className="hidden"
                                                onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                            />
                                        </label>
                                        {profile.ttd_path && !form.data.remove_ttd && (
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    handleFileChange(null);
                                                    form.setData('remove_ttd', true);
                                                }}
                                                className="rounded-lg border border-rose-200 bg-white px-3 py-1.5 text-xs font-medium text-rose-600 hover:bg-rose-50"
                                            >
                                                Hapus TTD
                                            </button>
                                        )}
                                        {form.data.remove_ttd && (
                                            <span className="text-xs font-medium text-amber-700">
                                                TTD akan dihapus saat disimpan
                                            </span>
                                        )}
                                    </div>
                                </div>

                                <div className="flex h-24 w-44 shrink-0 items-center justify-center rounded-lg border border-dashed border-slate-300 bg-white p-2">
                                    {shownTtdUrl ? (
                                        <img
                                            src={shownTtdUrl}
                                            alt={`TTD ${profile.name}`}
                                            className="max-h-20 max-w-40 object-contain"
                                        />
                                    ) : (
                                        <span className="text-center text-[11px] text-slate-400">Belum ada TTD</span>
                                    )}
                                </div>
                            </div>
                            {form.errors.ttd_file && (
                                <p className="mt-2 text-xs text-rose-600">{form.errors.ttd_file}</p>
                            )}
                        </div>

                        <div className="flex justify-end pt-2">
                            <button
                                type="submit"
                                disabled={form.processing}
                                className="rounded-lg bg-indigo-600 px-5 py-2 text-sm font-semibold text-white shadow-sm hover:bg-indigo-700 disabled:opacity-50"
                            >
                                {form.processing ? 'Menyimpan...' : 'Simpan Profil & TTD'}
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </AppLayout>
    );
}

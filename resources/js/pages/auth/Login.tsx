import { useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

export default function Login() {
    const form = useForm({
        email: 'admin@trkj.politala.ac.id',
        password: 'password',
        remember: true,
    });

    const submit = (e: FormEvent) => {
        e.preventDefault();
        form.post('/login');
    };

    const fillDemo = (email: string) => {
        form.setData({ email, password: 'password', remember: true });
    };

    return (
        <div className="flex min-h-screen items-center justify-center bg-slate-100 px-4 py-12">
            <div className="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-8 shadow-sm">
                <div className="mb-6">
                    <div className="mb-3 inline-flex items-center gap-2 rounded-lg bg-blue-900 px-3 py-1 text-xs font-semibold tracking-wide text-white">
                        POLITALA · D4 TRKJ
                    </div>
                    <h1 className="text-2xl font-bold text-slate-900">Sistem Kurikulum & RPS OBE</h1>
                    <p className="mt-1 text-sm text-slate-600">
                        Masuk sebagai Admin Prodi atau Dosen Pengampu untuk mengelola 6 tahap OBE, RPS, Modul Ajar, dan
                        Penilaian.
                    </p>
                </div>

                <form onSubmit={submit} className="space-y-4">
                    <div>
                        <label className="mb-1 block text-xs font-semibold uppercase tracking-wide text-slate-600">
                            Email Politala
                        </label>
                        <input
                            type="email"
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            className="w-full rounded-lg border border-slate-300 px-3.5 py-2 text-sm focus:border-blue-600 focus:outline-none"
                            required
                        />
                        {form.errors.email && <p className="mt-1 text-xs text-red-600">{form.errors.email}</p>}
                    </div>

                    <div>
                        <label className="mb-1 block text-xs font-semibold uppercase tracking-wide text-slate-600">
                            Kata Sandi
                        </label>
                        <input
                            type="password"
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            className="w-full rounded-lg border border-slate-300 px-3.5 py-2 text-sm focus:border-blue-600 focus:outline-none"
                            required
                        />
                        {form.errors.password && <p className="mt-1 text-xs text-red-600">{form.errors.password}</p>}
                    </div>

                    <label className="flex items-center gap-2 text-sm text-slate-600">
                        <input
                            type="checkbox"
                            checked={form.data.remember}
                            onChange={(e) => form.setData('remember', e.target.checked)}
                            className="rounded border-slate-300"
                        />
                        Ingat sesi saya
                    </label>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="w-full rounded-lg bg-blue-900 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-blue-800 disabled:opacity-60"
                    >
                        {form.processing ? 'Memproses...' : 'Masuk ke Sistem OBE'}
                    </button>
                </form>

                <div className="mt-6 border-t border-slate-200 pt-4">
                    <p className="mb-2 text-xs font-medium text-slate-500">Akun Demo Terdaftar (Password: password)</p>
                    <div className="grid grid-cols-2 gap-2">
                        <button
                            type="button"
                            onClick={() => fillDemo('admin@trkj.politala.ac.id')}
                            className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-left text-xs transition hover:border-blue-300 hover:bg-blue-50"
                        >
                            <span className="block font-semibold text-slate-900">Admin Prodi</span>
                            <span className="block truncate text-slate-500">admin@trkj.politala.ac.id</span>
                        </button>
                        <button
                            type="button"
                            onClick={() => fillDemo('dosen@trkj.politala.ac.id')}
                            className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-left text-xs transition hover:border-emerald-300 hover:bg-emerald-50"
                        >
                            <span className="block font-semibold text-slate-900">Dosen Pengampu</span>
                            <span className="block truncate text-slate-500">dosen@trkj.politala.ac.id</span>
                        </button>
                    </div>
                </div>
            </div>
        </div>
    );
}

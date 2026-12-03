import { Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import type { SharedProps } from '../lib/csrf';

interface AppLayoutProps {
    title: string;
    subtitle?: string;
    actions?: ReactNode;
    children: ReactNode;
}

interface NavItem {
    href: string;
    label: string;
    adminOnly?: boolean;
}

const NAV_ITEMS: NavItem[] = [
    { href: '/', label: 'Ringkasan Prodi' },
    { href: '/curriculum', label: 'Kurikulum OBE (6 Tahap)' },
    { href: '/templates', label: 'Template Analyzer RPS' },
    { href: '/rps', label: 'Penyusunan RPS' },
    { href: '/materials', label: 'Modul & Bahan Ajar (Google/AI)' },
    { href: '/assessments', label: 'Penilaian & Capaian CPL' },
    { href: '/profile', label: 'Profil & TTD Saya' },
    { href: '/settings', label: 'Pengaturan & Pengguna', adminOnly: true },
];

export default function AppLayout({ title, subtitle, actions, children }: AppLayoutProps) {
    const page = usePage();
    const props = page.props as SharedProps;
    const user = props.auth?.user ?? null;
    const status = props.status ?? null;
    const currentUrl = page.url;
    const [menuOpen, setMenuOpen] = useState(false);

    const handleLogout = () => {
        router.post('/logout');
    };

    const isActive = (href: string) => {
        if (href === '/') return currentUrl === '/';
        return currentUrl.startsWith(href);
    };

    const visibleNav = NAV_ITEMS.filter((item) => !item.adminOnly || user?.role === 'admin');

    return (
        <div className="min-h-screen bg-slate-50 text-slate-900">
            <div className="flex min-h-screen">
                <aside
                    className={`no-print fixed inset-y-0 left-0 z-40 w-68 border-r border-slate-200 bg-white transition-transform lg:static lg:translate-x-0 ${
                        menuOpen ? 'translate-x-0' : '-translate-x-full'
                    }`}
                >
                    <div className="flex h-full flex-col">
                        <div className="border-b border-slate-200 px-5 py-4">
                            <div className="flex items-center gap-2.5">
                                <div className="flex size-9 items-center justify-center rounded-lg bg-blue-900 text-xs font-bold tracking-wider text-white">
                                    OBE
                                </div>
                                <div>
                                    <p className="text-sm font-semibold text-slate-900">Sistem OBE Politala</p>
                                    <p className="text-xs text-slate-500">D4 TRKJ · Kurikulum 2024</p>
                                </div>
                            </div>
                        </div>

                        <nav className="flex-1 space-y-1 p-3">
                            {visibleNav.map((item) => {
                                const active = isActive(item.href);
                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        onClick={() => setMenuOpen(false)}
                                        className={`flex items-center rounded-lg px-3 py-2 text-sm font-medium transition ${
                                            active
                                                ? 'bg-blue-50 text-blue-900 ring-1 ring-blue-200'
                                                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                                        }`}
                                    >
                                        {item.label}
                                    </Link>
                                );
                            })}
                        </nav>

                        {user && (
                            <div className="border-t border-slate-200 p-4">
                                <div className="mb-3 rounded-lg bg-slate-50 p-3">
                                    <div className="flex items-center justify-between gap-2">
                                        <p className="truncate text-sm font-medium text-slate-900">{user.name}</p>
                                        <span
                                            className={`shrink-0 rounded px-1.5 py-0.5 text-[11px] font-semibold uppercase ${
                                                user.role === 'admin'
                                                    ? 'bg-blue-100 text-blue-800'
                                                    : 'bg-emerald-100 text-emerald-800'
                                            }`}
                                        >
                                            {user.role}
                                        </span>
                                    </div>
                                    <p className="mt-0.5 truncate text-xs text-slate-500">{user.email}</p>
                                </div>
                                <button
                                    type="button"
                                    onClick={handleLogout}
                                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 transition hover:bg-slate-100"
                                >
                                    Keluar
                                </button>
                            </div>
                        )}
                    </div>
                </aside>

                <div className="flex min-w-0 flex-1 flex-col">
                    <header className="no-print sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
                        <div className="mx-auto flex max-w-7xl items-center justify-between gap-4 px-4 py-3.5 sm:px-6">
                            <div className="flex items-center gap-3">
                                <button
                                    type="button"
                                    onClick={() => setMenuOpen((v) => !v)}
                                    className="rounded-lg border border-slate-300 px-2.5 py-1.5 text-xs font-medium text-slate-700 lg:hidden"
                                >
                                    Menu
                                </button>
                                <div>
                                    <h1 className="text-lg font-semibold text-slate-900">{title}</h1>
                                    {subtitle && <p className="text-xs text-slate-500">{subtitle}</p>}
                                </div>
                            </div>
                            {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
                        </div>
                    </header>

                    <main className="mx-auto w-full max-w-7xl flex-1 px-4 py-6 sm:px-6">
                        {status && (
                            <div className="no-print mb-5 rounded-lg border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-900">
                                {status}
                            </div>
                        )}
                        {children}
                    </main>
                </div>
            </div>
        </div>
    );
}

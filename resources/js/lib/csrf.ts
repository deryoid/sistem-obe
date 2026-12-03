export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: 'admin' | 'dosen';
    nip?: string | null;
    jabatan?: string | null;
    ttd_path?: string | null;
}

export interface SharedProps {
    name?: string;
    status?: string | null;
    auth?: {
        user?: AuthUser | null;
    };
}

export function getXsrfToken(): string {
    if (typeof document === 'undefined') return '';
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
}

export async function postJson<TResponse>(url: string, body: unknown): Promise<TResponse> {
    const res = await fetch(url, {
        method: 'POST',
        headers: {
            'Content-Type': 'application/json',
            Accept: 'application/json',
            'X-XSRF-TOKEN': getXsrfToken(),
        },
        credentials: 'same-origin',
        body: JSON.stringify(body),
    });

    if (!res.ok) {
        const errText = await res.text();
        throw new Error(errText || `HTTP ${res.status}`);
    }

    return (await res.json()) as TResponse;
}

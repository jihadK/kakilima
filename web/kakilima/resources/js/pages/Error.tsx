import { Link } from '@inertiajs/react';

import EmptyState from '@/components/EmptyState';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const titles: Record<number, string> = {
    403: 'Tidak boleh dibuka',
    404: 'Halaman tidak ditemukan',
    500: 'Terjadi kesalahan',
    503: 'Sedang perawatan',
};

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-w-bg px-6">
            <main className="card max-w-[640px]">
                <EmptyState
                    title={`${error.status} · ${titles[error.status] ?? 'Terjadi kesalahan'}`}
                    action={
                        <Link href="/admin" className="btn btn-ghost btn-sm">
                            Kembali ke Dashboard
                        </Link>
                    }
                >
                    {error.message}
                </EmptyState>
            </main>
        </div>
    );
}

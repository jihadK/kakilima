import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Icon from '@/components/Icon';
import type { Toast as ToastData } from '@/types';

interface Shown extends ToastData {
    key: number;
}

/** Flash toast (`inertia::flash("toast")`) and session `status`, both shown bottom-right for 5 s. */
export default function Toast() {
    const page = usePage();
    const [shown, setShown] = useState<Shown | null>(null);

    useEffect(() => {
        const initial =
            page.flash.toast ?? (page.props.status ? { kind: 'success' as const, message: page.props.status } : null);
        if (initial) setShown({ ...initial, key: Date.now() });

        return router.on('flash', (event) => {
            const toast = event.detail.flash.toast;
            if (toast) setShown({ ...toast, key: Date.now() });
        });
        // Only the first page's flash/status; later ones arrive through the `flash` event.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    useEffect(() => {
        if (!shown) return;
        const timer = window.setTimeout(() => setShown(null), 5000);
        return () => window.clearTimeout(timer);
    }, [shown]);

    if (!shown) return null;

    const error = shown.kind === 'error';
    return (
        <div
            role={error ? 'alert' : 'status'}
            className={`fixed right-6 bottom-6 z-50 flex max-w-[440px] items-start gap-3 rounded-lg px-4 py-3.5 text-sm font-semibold shadow-float ${
                error ? 'bg-danger text-white' : 'bg-ink text-white'
            }`}
        >
            <Icon name={error ? 'alert' : 'check-circle'} />
            <span className="grow">{shown.message}</span>
            <button
                type="button"
                className="text-white/80 hover:text-white"
                aria-label="Tutup"
                onClick={() => setShown(null)}
            >
                <Icon name="x" size="sm" />
            </button>
        </div>
    );
}

import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import Icon from '@/components/Icon';
import { TOAST_EVENT, type LocalToast } from '@/lib/toast';

interface Shown extends LocalToast {
    key: number;
    local: boolean;
}

/** A page toast within this window replaces (or blocks) the flash toast of the same request. */
const LOCAL_PRIORITY_MS = 1500;

/**
 * Flash toast (`inertia::flash("toast")`), session `status`, and page toasts (`showToast`), shown
 * bottom-right for 5 s. Errors use `role="alert"`, the rest `role="status"`.
 */
export default function Toast() {
    const page = usePage();
    const [shown, setShown] = useState<Shown | null>(null);
    const localAt = useRef(0);

    useEffect(() => {
        const initial =
            page.flash.toast ?? (page.props.status ? { kind: 'success' as const, message: page.props.status } : null);
        if (initial) setShown({ ...initial, key: Date.now(), local: false });

        const offFlash = router.on('flash', (event) => {
            const toast = event.detail.flash.toast;
            if (!toast) return;
            if (Date.now() - localAt.current < LOCAL_PRIORITY_MS) return;
            setShown({ ...toast, key: Date.now(), local: false });
        });
        const onLocal = (event: Event) => {
            const toast = (event as CustomEvent<LocalToast>).detail;
            localAt.current = Date.now();
            setShown({ ...toast, key: Date.now(), local: true });
        };
        window.addEventListener(TOAST_EVENT, onLocal);
        return () => {
            offFlash();
            window.removeEventListener(TOAST_EVENT, onLocal);
        };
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
            className={`fixed right-6 bottom-6 z-50 flex max-w-[520px] items-center gap-3 rounded-lg px-4 py-3.5 text-sm font-semibold shadow-float ${
                error ? 'bg-danger text-white' : 'bg-ink text-white'
            }`}
        >
            <Icon
                name={error ? 'alert' : shown.kind === 'info' ? 'info' : 'check-circle'}
                className={error ? '' : shown.kind === 'info' ? 'text-toast-info' : 'text-toast-ok'}
            />
            <span className="grow">
                {shown.title && <b>{shown.title} </b>}
                {shown.message}
            </span>
            {shown.action && (
                <button
                    type="button"
                    className="btn btn-sm bg-white text-ink"
                    onClick={() => {
                        shown.action?.run();
                        setShown(null);
                    }}
                >
                    {shown.action.label}
                </button>
            )}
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

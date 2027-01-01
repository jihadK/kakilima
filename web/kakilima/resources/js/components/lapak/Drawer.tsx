import { useEffect, useId, useRef, type ReactNode, type RefObject } from 'react';

import Icon from '@/components/Icon';

interface Props {
    open: boolean;
    title: string;
    sub?: ReactNode;
    /** Esc, backdrop, or ×. The page decides whether to ask "Buang perubahan?". */
    onClose: () => void;
    children: ReactNode;
    footer: ReactNode;
    wide?: boolean;
    /** Element focused when the panel opens (SPEC: the Nama field). */
    initialFocus?: RefObject<HTMLElement | null>;
}

/**
 * `<Drawer>` panel from the right: a modal `<dialog>` so focus stays inside and Esc works natively.
 * 540 px (W13) / 640 px (W14); full width below 900 px.
 */
export default function Drawer({ open, title, sub, onClose, children, footer, wide = false, initialFocus }: Props) {
    const ref = useRef<HTMLDialogElement>(null);
    const titleId = useId();

    useEffect(() => {
        const dialog = ref.current;
        if (!dialog) return;
        if (open && !dialog.open) {
            dialog.showModal();
            window.setTimeout(() => initialFocus?.current?.focus(), 0);
        }
        if (!open && dialog.open) dialog.close();
    }, [open, initialFocus]);

    return (
        <dialog
            ref={ref}
            aria-labelledby={titleId}
            className={`drawer ${wide ? 'wide' : ''}`}
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
            onClick={(event) => {
                if (event.target === event.currentTarget) onClose();
            }}
        >
            {open && (
                <div className="flex h-full flex-col">
                    <div className="flex items-start gap-3 border-b border-line px-6 pt-5 pb-3.5">
                        <div className="min-w-0">
                            <h2 id={titleId} className="m-0 text-h2 font-extrabold">
                                {title}
                            </h2>
                            {sub && <div className="text-sm text-muted">{sub}</div>}
                        </div>
                        <button type="button" className="btn-icon ml-auto" aria-label="Tutup" onClick={onClose}>
                            <Icon name="x" size="sm" />
                        </button>
                    </div>
                    <div className="flex min-h-0 flex-1 flex-col gap-[18px] overflow-y-auto px-6 pt-[18px] pb-6">
                        {children}
                    </div>
                    <div className="flex flex-wrap items-center gap-2.5 border-t border-line px-6 py-3.5">{footer}</div>
                </div>
            )}
        </dialog>
    );
}

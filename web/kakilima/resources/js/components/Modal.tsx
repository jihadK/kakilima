import { useEffect, useId, useRef, type ReactNode } from 'react';

import Icon from '@/components/Icon';

interface Props {
    open: boolean;
    title: string;
    onClose: () => void;
    children: ReactNode;
    footer?: ReactNode;
    wide?: boolean;
}

export default function Modal({ open, title, onClose, children, footer, wide = false }: Props) {
    const ref = useRef<HTMLDialogElement>(null);
    const titleId = useId();

    useEffect(() => {
        const dialog = ref.current;
        if (!dialog) return;
        if (open && !dialog.open) dialog.showModal();
        if (!open && dialog.open) dialog.close();
    }, [open]);

    return (
        <dialog
            ref={ref}
            aria-labelledby={titleId}
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
            className={`m-auto w-[calc(100%-32px)] rounded-xl bg-surface p-0 text-ink shadow-modal backdrop:bg-ink/45 ${wide ? 'max-w-[640px]' : 'max-w-[480px]'}`}
        >
            {open && (
                <div className="flex flex-col gap-4 p-6">
                    <div className="flex items-start justify-between gap-3">
                        <h2 id={titleId} className="m-0 text-title font-extrabold">
                            {title}
                        </h2>
                        <button
                            type="button"
                            className="text-muted hover:text-ink"
                            aria-label="Tutup"
                            onClick={onClose}
                        >
                            <Icon name="x" />
                        </button>
                    </div>
                    <div className="flex flex-col gap-4">{children}</div>
                    {footer && <div className="flex flex-wrap justify-end gap-2.5 pt-1">{footer}</div>}
                </div>
            )}
        </dialog>
    );
}

import type { ReactNode } from 'react';

import Icon, { type IconName } from '@/components/Icon';
import Modal from '@/components/Modal';

/** Yes/no dialog (Hapus, Buang perubahan?, Tinggalkan tanpa menyimpan?). */
export default function ConfirmDialog({
    open,
    title,
    children,
    confirmLabel,
    cancelLabel = 'Batal',
    icon,
    danger = true,
    busy = false,
    onConfirm,
    onClose,
}: {
    open: boolean;
    title: string;
    children?: ReactNode;
    confirmLabel: string;
    cancelLabel?: string;
    icon?: IconName;
    danger?: boolean;
    busy?: boolean;
    onConfirm: () => void;
    onClose: () => void;
}) {
    return (
        <Modal
            open={open}
            title={title}
            onClose={onClose}
            footer={
                <>
                    <button type="button" className="btn btn-ghost" onClick={onClose}>
                        {cancelLabel}
                    </button>
                    <button
                        type="button"
                        className={`btn ${danger ? 'btn-danger' : 'btn-primary'}`}
                        disabled={busy}
                        onClick={onConfirm}
                    >
                        {busy ? <span className="spin" /> : icon && <Icon name={icon} size="sm" />}
                        {confirmLabel}
                    </button>
                </>
            }
        >
            {children && <div className="text-sm text-muted">{children}</div>}
        </Modal>
    );
}

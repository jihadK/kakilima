import { router } from '@inertiajs/react';

import Icon from '@/components/Icon';

/** Opens the admin's own WhatsApp (no automatic sending, K-02); the click is audited. */
export default function WhatsAppButton({
    sellerId,
    url,
    className = 'btn btn-outline',
}: {
    sellerId: number;
    url: string;
    className?: string;
}) {
    return (
        <a
            href={url}
            target="_blank"
            rel="noopener noreferrer"
            className={className}
            onClick={() =>
                router.post(`/admin/sellers/${sellerId}/whatsapp`, {}, { preserveScroll: true, preserveState: true })
            }
        >
            <Icon name="chat" size="sm" />
            Kirim lewat WhatsApp
        </a>
    );
}

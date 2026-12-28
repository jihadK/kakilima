import When from '@/components/When';
import type { Zone } from '@/types';
import type { AuditEntry } from '@/types/seller';

const labels: Record<string, string> = {
    'seller.registered': 'Pedagang didaftarkan',
    'seller.approved': 'Verifikasi disetujui',
    'seller.rejected': 'Pendaftaran ditolak',
    'seller.deactivated': 'Pedagang dinonaktifkan',
    'seller.reactivated': 'Pedagang diaktifkan kembali',
    'seller.ktp_viewed': 'Foto KTP dibuka',
    'seller.ktp_uploaded': 'Foto KTP diunggah',
    'seller.whatsapp_link_opened': 'Tautan WhatsApp dibuka',
    'user.deactivated': 'Akun dinonaktifkan',
    'user.activated': 'Akun diaktifkan',
    'user.phone_change_requested': 'Ganti nomor HP diajukan',
    'user.phone_change_cancelled': 'Ganti nomor HP dibatalkan',
};

export default function AuditTrail({ audit, zone }: { audit: AuditEntry[]; zone: Zone }) {
    if (audit.length === 0) return <p className="m-0 text-sm text-muted">Belum ada catatan.</p>;
    return (
        <ul className="tl m-0 list-none p-0">
            {audit.map((entry, index) => (
                <li key={`${entry.created_at}-${index}`}>
                    <b>{labels[entry.action] ?? entry.action}</b>{' '}
                    {entry.actor_type === 'ADMIN' ? `oleh ${entry.actor_name ?? 'Admin'}` : 'oleh pengguna'}
                    <div className="text-cap text-muted">
                        <When at={entry.created_at} zone={zone} />
                    </div>
                </li>
            ))}
        </ul>
    );
}

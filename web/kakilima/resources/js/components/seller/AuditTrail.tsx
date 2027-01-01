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
    'seller.settings_update': 'Pengaturan lapak diubah',
    'seller.profile_update': 'Identitas lapak diubah',
    'user.deactivated': 'Akun dinonaktifkan',
    'user.activated': 'Akun diaktifkan',
    'user.phone_change_requested': 'Ganti nomor HP diajukan',
    'user.phone_change_cancelled': 'Ganti nomor HP dibatalkan',
    'product.create': 'Dagangan ditambah',
    'product.update': 'Dagangan diubah',
    'product.availability': 'Tersedia/Habis diubah',
    'product.hide': 'Dagangan disembunyikan',
    'product.unhide': 'Dagangan ditampilkan lagi',
    'product.delete': 'Dagangan dihapus',
    'product.reorder': 'Urutan dagangan diubah',
    'spot.create': 'Tempat ditambah',
    'spot.update': 'Tempat diubah',
    'spot.delete': 'Tempat dihapus',
    'schedule.replace': 'Jadwal diubah',
    'session.admin_stop': 'Sesi dihentikan',
};

const text = (value: unknown) => (typeof value === 'string' && value.trim() !== '' ? value : null);

export default function AuditTrail({ audit, zone }: { audit: AuditEntry[]; zone: Zone }) {
    if (audit.length === 0) return <p className="m-0 text-sm text-muted">Belum ada catatan.</p>;
    return (
        <ul className="tl m-0 list-none p-0">
            {audit.map((entry, index) => {
                const summary = text(entry.changes?.summary);
                const note = text(entry.changes?.note);
                return (
                    <li key={`${entry.created_at}-${index}`} className={entry.actor_type === 'ADMIN' ? 'adm' : ''}>
                        <b>{labels[entry.action] ?? entry.action}</b>{' '}
                        {entry.actor_type === 'ADMIN'
                            ? `oleh ${entry.actor_name ?? 'Admin'}`
                            : entry.actor_type === 'SISTEM'
                              ? 'oleh sistem'
                              : 'oleh pengguna'}
                        {summary && <div className="text-sm">{summary}</div>}
                        <div className="text-cap text-muted">
                            <When at={entry.created_at} zone={zone} />
                        </div>
                        {note && <div className="mt-1 rounded-sm bg-surface-2 px-2.5 py-2 text-cap">"{note}"</div>}
                    </li>
                );
            })}
        </ul>
    );
}

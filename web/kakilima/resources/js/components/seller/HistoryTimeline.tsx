import When from '@/components/When';
import type { Zone } from '@/types';
import type { HistoryEntry } from '@/types/seller';

const transitions: Record<string, string> = {
    V1: 'Didaftarkan & terverifikasi',
    V2: 'Diajukan',
    V3: 'Disetujui',
    V4: 'Ditolak',
    V5: 'Diajukan ulang',
    V6: 'Dinonaktifkan',
    V7: 'Diaktifkan kembali',
};

function tone(entry: HistoryEntry) {
    if (entry.to_status === 'TERVERIFIKASI') return 'ok';
    if (entry.to_status === 'MENUNGGU_VERIFIKASI') return 'wait';
    return 'bad';
}

function actor(entry: HistoryEntry) {
    if (entry.actor_type === 'ADMIN') return entry.actor_name ? `oleh ${entry.actor_name}` : 'oleh Admin';
    if (entry.actor_type === 'USER') return 'lewat aplikasi';
    return 'oleh sistem';
}

export default function HistoryTimeline({ history, zone }: { history: HistoryEntry[]; zone: Zone }) {
    if (history.length === 0) return <p className="m-0 text-sm text-muted">Belum ada riwayat.</p>;
    return (
        <ul className="tl m-0 list-none p-0">
            {history.map((entry, index) => (
                <li key={`${entry.created_at}-${index}`} className={tone(entry)}>
                    <b>{transitions[entry.transition_code] ?? entry.to_status}</b> {actor(entry)}
                    <div className="text-cap text-muted">
                        <When at={entry.created_at} zone={zone} />
                    </div>
                    {entry.reason_label && <div className="mt-0.5 font-semibold">{entry.reason_label}</div>}
                    {entry.note && <div className="mt-0.5 text-muted">"{entry.note}"</div>}
                </li>
            ))}
        </ul>
    );
}

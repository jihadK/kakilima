import { Link } from '@inertiajs/react';

import Icon from '@/components/Icon';
import { dateTime } from '@/lib/format';
import { whenShort } from '@/lib/lapak';
import type { Zone } from '@/types';
import type { ChangeLogEntry, NotifyState } from '@/types/lapak';

export function WhoBadge({ type }: { type: string }) {
    if (type === 'ADMIN') return <span className="who a">Admin</span>;
    if (type === 'USER' || type === 'PEDAGANG') return <span className="who p">Pedagang</span>;
    return <span className="who s">Sistem</span>;
}

/** KPT-147 banner: when the merged "Lapak Anda diperbarui Admin" went out and the earliest next one. */
export function NotifyBanner({ notification, zone }: { notification: NotifyState; zone: Zone }) {
    const at = (value: string) => `${whenShort(value, zone.iana)} ${zone.label}`;
    return (
        <div className="banner info mb-4">
            <Icon name="phone" />
            <div>
                <b>Pedagang diberi tahu</b>
                {notification.last_at ? (
                    <>
                        Notifikasi "Lapak Anda diperbarui Admin" terkirim {at(notification.last_at)}.{' '}
                        {notification.next_at
                            ? `Perubahan berikutnya digabung dan dikirim paling cepat ${at(notification.next_at)}.`
                            : 'Perubahan berikutnya langsung dikirim.'}
                    </>
                ) : (
                    `Setiap perubahan oleh Admin dikirim sebagai notifikasi "Lapak Anda diperbarui Admin", digabung paling sering 1 kali per ${notification.window_minutes} menit.`
                )}
            </div>
        </div>
    );
}

/** `<ChangeLog>`: actor badge + server sentence + time, newest first (max. 10). */
export default function ChangeLog({
    title,
    sub,
    entries,
    zone,
    notification,
    auditHref,
}: {
    title: string;
    sub?: string;
    entries: ChangeLogEntry[];
    zone: Zone;
    notification?: NotifyState;
    auditHref: string;
}) {
    return (
        <section className="card mt-4">
            <div className="mb-3.5 flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h2 className="card-title">{title}</h2>
                    {sub && <div className="card-sub">{sub}</div>}
                </div>
                <Link href={auditHref} className="btn-link no-underline hover:underline">
                    Semua jejak audit →
                </Link>
            </div>
            {notification && <NotifyBanner notification={notification} zone={zone} />}
            {entries.length === 0 ? (
                <p className="m-0 text-sm text-muted">Belum ada perubahan.</p>
            ) : (
                <ul className="tl m-0 list-none p-0 pl-1.5">
                    {entries.map((entry, index) => {
                        const note = typeof entry.changes?.note === 'string' ? entry.changes.note : null;
                        return (
                            <li
                                key={`${entry.created_at}-${index}`}
                                className={entry.actor_type === 'ADMIN' ? 'adm' : ''}
                            >
                                <WhoBadge type={entry.actor_type} />
                                <b>{entry.summary ?? entry.action}</b>
                                {entry.actor_type === 'ADMIN' && entry.actor_name && ` · oleh ${entry.actor_name}`}
                                <div className="text-cap text-muted">
                                    <time dateTime={entry.created_at} title={dateTime(entry.created_at, zone.iana)}>
                                        {whenShort(entry.created_at, zone.iana)}
                                    </time>
                                    <span className="zone">{zone.label}</span>
                                </div>
                                {note && (
                                    <div className="mt-1 rounded-sm bg-surface-2 px-2.5 py-2 text-cap">"{note}"</div>
                                )}
                            </li>
                        );
                    })}
                </ul>
            )}
        </section>
    );
}

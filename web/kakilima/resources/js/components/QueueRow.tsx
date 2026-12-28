import { Link } from '@inertiajs/react';

import Icon from '@/components/Icon';
import { channelLabels, dateTime, hoursBetween, waited, zoneLabel } from '@/lib/format';
import type { Iana, RegistrationChannel } from '@/types';

export interface QueueItem {
    id: number;
    business_name: string;
    owner_name: string | null;
    category_name: string;
    registration_channel: RegistrationChannel;
    submitted_at: string | null;
    timezone: Iana;
    resubmitted: boolean;
}

/** One pending registration — times in the merchant's zone (BR-WKT-05). */
export default function QueueRow({ item, now }: { item: QueueItem; now: string }) {
    const overdue = item.submitted_at !== null && hoursBetween(item.submitted_at, now) >= 24;

    return (
        <Link
            href={`/admin/verifications/${item.id}`}
            className="flex items-center gap-3.5 rounded-lg border border-line bg-surface px-3.5 py-3 no-underline hover:border-primary-line hover:bg-hover-row"
        >
            <span className="grid size-11 shrink-0 place-items-center rounded-md bg-primary-soft text-primary">
                <Icon name="store" />
            </span>
            <span className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="truncate font-extrabold">{item.business_name}</span>
                <span className="text-cap text-muted">
                    {item.category_name} · {channelLabels[item.registration_channel]}
                    {item.submitted_at && (
                        <>
                            {' · '}
                            {dateTime(item.submitted_at, item.timezone)} {zoneLabel(item.timezone)} · menunggu{' '}
                            {waited(item.submitted_at, now)}
                        </>
                    )}
                </span>
                <span className="flex flex-wrap gap-1.5">
                    <span className="chip kuning">Menunggu verifikasi</span>
                    {item.resubmitted && <span className="tag info">Pengajuan ulang</span>}
                    {overdue && (
                        <span className="tag warn">
                            <Icon name="clock" size="xs" />
                            Lewat 24 jam
                        </span>
                    )}
                </span>
            </span>
            <Icon name="arrow" className="text-muted" />
        </Link>
    );
}

import { dateTime } from '@/lib/format';
import type { Zone } from '@/types';

/** `17 Nov 2026 14.30 WIB` — the zone label always travels with the time (BR-WKT-05). */
export default function When({ at, zone, empty = '—' }: { at: string | null | undefined; zone: Zone; empty?: string }) {
    if (!at) return <span className="text-muted">{empty}</span>;
    return (
        <time dateTime={at} className="whitespace-nowrap">
            {dateTime(at, zone.iana)}
            <span className="zone">{zone.label}</span>
        </time>
    );
}

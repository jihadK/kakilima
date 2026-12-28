import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import EmptyState from '@/components/EmptyState';
import Icon, { type IconName } from '@/components/Icon';
import QueueRow, { type QueueItem } from '@/components/QueueRow';
import AdminLayout from '@/layouts/AdminLayout';
import { roleLabels, timeOnly } from '@/lib/format';
import type { Zone } from '@/types';

import ilustrasi from '../../../images/ilustrasi-gerobak.svg';

interface Counts {
    verified: number;
    verified_week: number;
    pending: number;
    pending_overdue: number;
    inactive: number;
    sellers: number;
    buyers: number;
    buyers_week: number;
    signups_week: number;
    signups_week_admin: number;
    signups_week_self: number;
}

interface Activity {
    action: string;
    business_name: string | null;
    admin_name: string | null;
    created_at: string;
}

interface Props {
    greeting: string;
    counts: Counts;
    queue: QueueItem[];
    activity: Activity[];
    now: string;
    zone: Zone;
    rings: { completion: number | null; active_sellers: number | null; verified_within_day: number | null };
}

const activityText: Record<string, { label: string; tone: 'hijau' | 'kuning' | 'merah' | 'biru' }> = {
    'seller.registered': { label: 'Pedagang didaftarkan', tone: 'hijau' },
    'seller.approved': { label: 'Verifikasi disetujui', tone: 'hijau' },
    'seller.rejected': { label: 'Pendaftaran ditolak', tone: 'merah' },
    'seller.deactivated': { label: 'Pedagang dinonaktifkan', tone: 'merah' },
    'seller.reactivated': { label: 'Pedagang diaktifkan lagi', tone: 'hijau' },
    'setting.updated': { label: 'Parameter diubah', tone: 'biru' },
};

const toneDot = {
    hijau: 'before:bg-st-hijau-bg',
    kuning: 'before:bg-st-kuning-dot',
    merah: 'before:bg-st-merah-dot',
    biru: 'before:bg-st-biru-dot',
};

const longDate = (value: string, zone: Zone) =>
    new Intl.DateTimeFormat('id-ID', {
        timeZone: zone.iana,
        weekday: 'long',
        day: 'numeric',
        month: 'long',
        year: 'numeric',
    }).format(new Date(value));

const number = (value: number) => value.toLocaleString('id-ID');

function Stat({
    href,
    icon,
    tone,
    label,
    value,
    children,
}: {
    href: string;
    icon: IconName;
    tone: string;
    label: string;
    value: number;
    children: ReactNode;
}) {
    return (
        <Link href={href} className="card flex flex-col gap-1.5 p-[18px] no-underline hover:shadow-float">
            <div className="flex items-center gap-2.5">
                <span className={`grid size-10 shrink-0 place-items-center rounded-input ${tone}`}>
                    <Icon name={icon} />
                </span>
                <span className="text-sm leading-[18px] font-bold text-muted">{label}</span>
            </div>
            <div className="text-stat font-extrabold tracking-[-0.5px]">{number(value)}</div>
            <span className="text-cap font-semibold text-muted">{children}</span>
        </Link>
    );
}

function Ring({ value, label }: { value: number | null; label: string }) {
    const circumference = 163.4;
    return (
        <div className="flex flex-col items-center gap-1.5">
            <div className="relative size-[66px]">
                <svg viewBox="0 0 66 66" aria-hidden="true" className="size-full -rotate-90">
                    <circle cx="33" cy="33" r="26" fill="none" className="stroke-ring-track" strokeWidth="7" />
                    {value !== null && (
                        <circle
                            cx="33"
                            cy="33"
                            r="26"
                            fill="none"
                            className="stroke-info"
                            strokeWidth="7"
                            strokeLinecap="round"
                            strokeDasharray={circumference}
                            strokeDashoffset={circumference * (1 - value / 100)}
                        />
                    )}
                </svg>
                <span
                    className={`absolute inset-0 grid place-items-center font-extrabold ${value === null ? 'text-title text-disabled' : 'text-sm'}`}
                >
                    {value === null ? '—' : `${value}%`}
                </span>
            </div>
            <span className="text-center text-xs leading-4 font-semibold text-muted">{label}</span>
        </div>
    );
}

function RightColumn({ activity, zone, now, rings }: Pick<Props, 'activity' | 'zone' | 'now' | 'rings'>) {
    const admin = usePage().props.auth.admin;
    const day = new Intl.DateTimeFormat('id-ID', {
        timeZone: zone.iana,
        weekday: 'long',
        day: 'numeric',
        month: 'long',
    }).format(new Date(now));

    return (
        <>
            {admin && (
                <Link href="/admin/profile" className="card block text-center no-underline">
                    <div className="avatar-grad mx-auto grid size-16 place-items-center rounded-full text-title font-extrabold text-white">
                        {admin.initials}
                    </div>
                    <div className="mt-2.5 text-title font-extrabold">{admin.name}</div>
                    <div className="text-sm text-muted">
                        {roleLabels[admin.role]} · {admin.zone.label}
                    </div>
                    <div className="mt-[18px] grid grid-cols-3 gap-1.5">
                        <Ring value={rings.completion} label="Penyelesaian rata-rata" />
                        <Ring value={rings.active_sellers} label="Pedagang aktif minggu ini" />
                        <Ring value={rings.verified_within_day} label="Verifikasi ≤ 24 jam" />
                    </div>
                    <div className="mt-3 text-xs text-muted">"—" = data pesanan &amp; sesi jualan belum ada</div>
                </Link>
            )}
            <div className="mx-0.5 mt-[26px] mb-2.5">
                <h2 className="m-0 text-title font-extrabold">Aktivitas hari ini</h2>
                <div className="text-sm text-muted">
                    {day} · {zone.label}
                </div>
            </div>
            {activity.length === 0 ? (
                <p className="m-0 px-0.5 text-sm text-muted">Belum ada aktivitas hari ini.</p>
            ) : (
                <ol className="m-0 flex list-none flex-col gap-2 p-0">
                    {activity.map((item, index) => {
                        const text = activityText[item.action] ?? { label: item.action, tone: 'biru' as const };
                        return (
                            <li
                                key={`${item.created_at}-${index}`}
                                className={`relative rounded-lg bg-surface py-2.5 pr-3 pl-7 text-sm before:absolute before:top-4 before:left-3 before:size-2 before:rounded-full ${toneDot[text.tone]}`}
                            >
                                <div className="font-bold">
                                    {timeOnly(item.created_at, zone.iana)} · {text.label}
                                </div>
                                <div className="text-cap text-muted">
                                    {item.business_name ?? 'Pengaturan sistem'}
                                    {item.admin_name ? ` · oleh ${item.admin_name}` : ''}
                                </div>
                            </li>
                        );
                    })}
                </ol>
            )}
        </>
    );
}

export default function Dashboard({ greeting, counts, queue, activity, now, zone, rings }: Props) {
    const admin = usePage().props.auth.admin;
    const firstName = admin?.name.split(' ')[0] ?? '';

    return (
        <AdminLayout aside={<RightColumn activity={activity} zone={zone} now={now} rings={rings} />}>
            <section className="hero-grad relative flex min-h-[176px] items-stretch gap-4 overflow-hidden rounded-2xl px-7 pt-6">
                <div className="min-w-0 flex-1 self-center pb-6">
                    <div className="text-sm font-semibold text-muted">
                        {longDate(now, zone)} · {timeOnly(now, zone.iana)} {zone.label}
                    </div>
                    <h1 className="mt-1 mb-2 text-hero font-extrabold tracking-[-0.6px]">
                        {greeting}, {firstName}
                    </h1>
                    {counts.pending > 0 ? (
                        <div className="text-muted">
                            Ada <b className="text-ink">{number(counts.pending)} pedagang</b> menunggu verifikasi
                            {counts.pending_overdue > 0
                                ? `, ${number(counts.pending_overdue)} sudah lewat 24 jam.`
                                : '.'}
                        </div>
                    ) : (
                        <div className="text-muted">Semua pendaftaran sudah diperiksa. Terima kasih!</div>
                    )}
                </div>
                <img
                    src={ilustrasi}
                    alt=""
                    className="pointer-events-none -mb-2.5 hidden w-[236px] shrink-0 self-end tablet:block"
                />
            </section>

            <section aria-label="Ringkasan" className="mt-5 grid grid-cols-2 gap-4 desk:grid-cols-5">
                <Stat
                    href="/admin/sellers?status=TERVERIFIKASI"
                    icon="check-circle"
                    tone="bg-success-soft text-success"
                    label="Pedagang terverifikasi"
                    value={counts.verified}
                >
                    +{number(counts.verified_week)} minggu ini
                </Stat>
                <Stat
                    href="/admin/verifications"
                    icon="user-check"
                    tone="bg-st-kuning-bg text-warning"
                    label="Menunggu verifikasi"
                    value={counts.pending}
                >
                    {counts.pending_overdue > 0 ? (
                        <span className="inline-flex items-center gap-1 text-warning">
                            <Icon name="clock" size="xs" />
                            {number(counts.pending_overdue)} lewat 24 jam
                        </span>
                    ) : (
                        <span className="text-primary-hover">Buka antrian</span>
                    )}
                </Stat>
                <Stat
                    href="/admin/sellers?status=NONAKTIF"
                    icon="user-x"
                    tone="bg-danger-soft text-danger"
                    label="Pedagang nonaktif"
                    value={counts.inactive}
                >
                    dari {number(counts.sellers)} lapak
                </Stat>
                <Stat
                    href="/admin/users?role=PEMBELI"
                    icon="users"
                    tone="bg-info-soft text-info"
                    label="Jumlah pembeli"
                    value={counts.buyers}
                >
                    +{number(counts.buyers_week)} minggu ini
                </Stat>
                <Stat
                    href="/admin/sellers"
                    icon="user-plus"
                    tone="bg-primary-soft text-primary"
                    label="Pendaftar 7 hari terakhir"
                    value={counts.signups_week}
                >
                    {number(counts.signups_week_admin)} Admin · {number(counts.signups_week_self)} daftar sendiri
                </Stat>
            </section>

            <section className="mt-4 grid gap-4 desk:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)]">
                <div className="card">
                    <div className="mb-3 flex items-start justify-between gap-3">
                        <div>
                            <h2 className="card-title">Perlu diverifikasi</h2>
                            {queue.length > 0 && (
                                <div className="card-sub">
                                    {queue.length} dari {number(counts.pending)} · paling lama di atas
                                </div>
                            )}
                        </div>
                        {queue.length > 0 && (
                            <Link href="/admin/verifications" className="btn-link">
                                Buka antrian
                            </Link>
                        )}
                    </div>
                    {queue.length > 0 ? (
                        <div className="flex flex-col gap-2.5">
                            {queue.map((item) => (
                                <QueueRow key={item.id} item={item} now={now} />
                            ))}
                        </div>
                    ) : (
                        <EmptyState
                            title="Semua beres!"
                            action={
                                <Link href="/admin/sellers/create" className="btn btn-primary btn-sm">
                                    <Icon name="plus" size="sm" />
                                    Daftarkan pedagang
                                </Link>
                            }
                        >
                            Tidak ada pedagang yang menunggu verifikasi.
                        </EmptyState>
                    )}
                </div>
                <div className="card">
                    <h2 className="card-title">Sebaran pedagang</h2>
                    <div className="card-sub">Peta statis · isi langsung mulai PLAN-02</div>
                    <StaticMap />
                    <div className="mt-2.5 flex gap-4 text-cap font-semibold text-muted">
                        <span className="inline-flex items-center gap-1.5">
                            <span className="size-3 rounded-full bg-primary" />
                            Keliling
                        </span>
                        <span className="inline-flex items-center gap-1.5">
                            <span className="size-3 rounded-full bg-secondary" />
                            Mangkal
                        </span>
                    </div>
                </div>
            </section>
        </AdminLayout>
    );
}

/** Illustrative map (no tiles, no key) until live positions arrive in PLAN-02. */
function StaticMap() {
    const keliling = [
        [202, 88],
        [112, 140],
        [336, 186],
    ];
    const mangkal = [
        [150, 98],
        [263, 166],
        [313, 82],
    ];
    return (
        <svg
            viewBox="0 0 400 240"
            role="img"
            aria-label="Peta contoh sebaran pedagang"
            className="mt-3 w-full rounded-lg bg-surface-2"
        >
            <path
                d="M0 150 C80 130 140 170 220 150 S340 120 400 140"
                className="stroke-line"
                strokeWidth="14"
                fill="none"
            />
            <path d="M120 0 C130 80 110 160 140 240" className="stroke-line" strokeWidth="10" fill="none" />
            <path d="M280 0 C270 60 300 150 290 240" className="stroke-line" strokeWidth="8" fill="none" />
            <rect x="20" y="20" width="70" height="50" rx="8" className="fill-success-soft" />
            <rect x="320" y="200" width="60" height="30" rx="8" className="fill-info-soft" />
            {keliling.map(([x, y]) => (
                <g key={`k${x}`}>
                    <circle cx={x} cy={y} r="16" className="fill-primary" opacity="0.18" />
                    <circle cx={x} cy={y} r="10" className="fill-primary stroke-white" strokeWidth="3" />
                </g>
            ))}
            {mangkal.map(([x, y]) => (
                <path
                    key={`m${x}`}
                    d={`M${x} ${y + 14}s-10-9-10-18a10 10 0 0 1 20 0c0 9-10 18-10 18z`}
                    className="fill-secondary stroke-white"
                    strokeWidth="2.5"
                />
            ))}
        </svg>
    );
}

import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Icon from '@/components/Icon';
import StatusChip from '@/components/StatusChip';
import { PageHeader } from '@/layouts/AdminLayout';
import type { LapakHeader } from '@/types/lapak';

export type LapakTab = 'ringkasan' | 'dagangan' | 'tempat' | 'pengaturan';

export const tabLabels: Record<LapakTab, string> = {
    ringkasan: 'Ringkasan',
    dagangan: 'Dagangan',
    tempat: 'Tempat & jadwal',
    pengaturan: 'Pengaturan lapak',
};

/** Breadcrumb `Dashboard › Pedagang › {lapak} › {tab}` shared by W05/W13/W14/W15. */
export function lapakCrumbs(seller: LapakHeader, tab: LapakTab) {
    const base = [
        { label: 'Dashboard', href: '/admin' },
        { label: 'Pedagang', href: '/admin/sellers' },
    ];
    if (tab === 'ringkasan') return [...base, { label: seller.business_name }];
    return [...base, { label: seller.business_name, href: `/admin/sellers/${seller.id}` }, { label: tabLabels[tab] }];
}

/** `<SellerTabs>`: Ringkasan · Dagangan {n} · Tempat & jadwal {n} · Pengaturan lapak. */
export function SellerTabs({
    seller,
    current,
    counts,
    settingsDirty = false,
}: {
    seller: LapakHeader;
    current: LapakTab;
    /** Live counts from the page (W13/W14 change them before the server answers). */
    counts?: { products?: number; spots?: number };
    settingsDirty?: boolean;
}) {
    const base = `/admin/sellers/${seller.id}`;
    const tabs: { key: LapakTab; href: string; n?: number }[] = [
        { key: 'ringkasan', href: base },
        { key: 'dagangan', href: `${base}/products`, n: counts?.products ?? seller.tabs.products },
        { key: 'tempat', href: `${base}/spots`, n: counts?.spots ?? seller.tabs.spots },
        { key: 'pengaturan', href: `${base}/settings` },
    ];
    return (
        <nav className="stabs" aria-label="Bagian lapak">
            {tabs.map((tab) => (
                <Link
                    key={tab.key}
                    href={tab.href}
                    className="stab"
                    aria-current={tab.key === current ? 'page' : undefined}
                >
                    {tabLabels[tab.key]}
                    {tab.n !== undefined && <span className="stab-n">{tab.n}</span>}
                    {tab.key === 'pengaturan' && settingsDirty && (
                        <span className="size-2 rounded-full bg-st-kuning-dot" title="Belum disimpan">
                            <span className="sr-only">(belum disimpan)</span>
                        </span>
                    )}
                </Link>
            ))}
        </nav>
    );
}

/** Page head (stall name + verification chip) used above the tabs. */
export function LapakTitle({ seller, sub, actions }: { seller: LapakHeader; sub?: ReactNode; actions?: ReactNode }) {
    return (
        <PageHeader
            title={seller.business_name}
            badge={<StatusChip status={seller.status} />}
            sub={sub}
            actions={actions}
        />
    );
}

/** Chip STATUS_FLOW §6 for a running session. */
export function SellingChip({
    status,
    label,
    size,
}: {
    status: 'BERJUALAN' | 'ISTIRAHAT';
    label: string;
    size?: 'sm' | 'lg';
}) {
    return <span className={`chip ${status === 'BERJUALAN' ? 'hijau' : 'kuning'} ${size ?? ''}`}>{label}</span>;
}

/** "Lapak belum tampil ke pembeli ({status})." — pages stay editable (W13 Keadaan). */
export function NotListedBanner({ seller }: { seller: LapakHeader }) {
    if (seller.status === 'TERVERIFIKASI') return null;
    return (
        <div className="banner info mb-4" role="status">
            <Icon name="info" />
            <div>
                <b>Lapak belum tampil ke pembeli ({seller.status_label}).</b>
                Admin tetap boleh menyiapkan isinya.
            </div>
        </div>
    );
}

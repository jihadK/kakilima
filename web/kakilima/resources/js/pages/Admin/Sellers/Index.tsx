import { Link, router } from '@inertiajs/react';

import EmptyState from '@/components/EmptyState';
import Icon from '@/components/Icon';
import Pagination from '@/components/Pagination';
import SearchInput from '@/components/SearchInput';
import StatusChip from '@/components/StatusChip';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { dateTime, sellerTypeLabels, statusLabels, zoneLabel } from '@/lib/format';
import { useFilters } from '@/lib/filters';
import type { CategoryOption, Iana, Paginator, RegistrationChannel, SellerType, VerificationStatus } from '@/types';

interface SellerItem {
    id: number;
    business_name: string;
    owner_name: string | null;
    phone_display: string;
    category_name: string;
    seller_type: SellerType;
    registration_channel: RegistrationChannel;
    verification_status: VerificationStatus;
    created_at: string;
    timezone: Iana;
    spot_name: string | null;
    selling_status: string;
    selling_mode: string | null;
    product_count: number;
}

interface Filters {
    q: string | null;
    status: string | null;
    category: number | null;
    seller_type: string | null;
    channel: string | null;
    selling: string | null;
    products: string | null;
}

interface Props {
    sellers: Paginator<SellerItem>;
    filters: Filters;
    categories: CategoryOption[];
    selling_count: number;
}

export default function SellersIndex({ sellers, filters, categories, selling_count }: Props) {
    const { values, set, reset, active } = useFilters('/admin/sellers', {
        q: filters.q ?? '',
        status: filters.status ?? '',
        category: filters.category ? String(filters.category) : '',
        seller_type: filters.seller_type ?? '',
        channel: filters.channel ?? '',
        selling: filters.selling ?? '',
        products: filters.products ?? '',
    });

    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Pedagang' }]}>
            <PageHeader
                title="Pedagang"
                sub={`${sellers.total.toLocaleString('id-ID')} lapak ${active ? 'cocok dengan filter' : 'terdaftar'}`}
                actions={
                    <Link href="/admin/sellers/create" className="btn btn-primary">
                        <Icon name="plus" size="sm" />
                        Daftarkan Pedagang
                    </Link>
                }
            />
            <div className="mb-3.5 flex flex-wrap items-center gap-2.5">
                <SearchInput
                    value={values.q}
                    onChange={(value) => set('q', value, true)}
                    placeholder="Cari nama usaha, pemilik, atau nomor HP"
                />
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Status"
                    value={values.status}
                    onChange={(event) => set('status', event.target.value)}
                >
                    <option value="">Semua status</option>
                    {(Object.keys(statusLabels) as VerificationStatus[]).map((status) => (
                        <option key={status} value={status}>
                            {statusLabels[status]}
                        </option>
                    ))}
                </select>
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Kategori"
                    value={values.category}
                    onChange={(event) => set('category', event.target.value)}
                >
                    <option value="">Semua kategori</option>
                    {categories.map((category) => (
                        <option key={category.id} value={category.id}>
                            {category.name}
                        </option>
                    ))}
                </select>
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Tipe"
                    value={values.seller_type}
                    onChange={(event) => set('seller_type', event.target.value)}
                >
                    <option value="">Semua tipe</option>
                    {(Object.keys(sellerTypeLabels) as SellerType[]).map((type) => (
                        <option key={type} value={type}>
                            {sellerTypeLabels[type]}
                        </option>
                    ))}
                </select>
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Jalur"
                    value={values.channel}
                    onChange={(event) => set('channel', event.target.value)}
                >
                    <option value="">Semua jalur</option>
                    <option value="ADMIN">Didaftarkan Admin</option>
                    <option value="MANDIRI">Daftar sendiri</option>
                </select>
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Jualan"
                    value={values.selling}
                    onChange={(event) => set('selling', event.target.value)}
                >
                    <option value="">Semua jualan</option>
                    <option value="aktif">Sedang berjualan</option>
                    <option value="tidak">Tidak berjualan</option>
                </select>
                {values.products === 'kosong' && (
                    <button type="button" className="tag warn cursor-pointer" onClick={() => set('products', '')}>
                        Lapak tanpa dagangan
                        <Icon name="x" size="xs" />
                        <span className="sr-only">Hapus saringan ini</span>
                    </button>
                )}
                <span className="ml-auto text-sm text-muted">
                    <b className="text-ink">{selling_count.toLocaleString('id-ID')}</b> sedang berjualan
                    {active && (
                        <>
                            {' · '}
                            <button type="button" className="btn-link min-h-0 px-0" onClick={reset}>
                                Hapus filter
                            </button>
                        </>
                    )}
                </span>
            </div>

            <div className="card">
                {sellers.data.length === 0 ? (
                    <EmptyState
                        title={active ? 'Tidak ada pedagang yang cocok' : 'Belum ada pedagang'}
                        action={
                            active ? (
                                <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
                                    Hapus filter
                                </button>
                            ) : (
                                <Link href="/admin/sellers/create" className="btn btn-primary btn-sm">
                                    <Icon name="plus" size="sm" />
                                    Daftarkan pedagang
                                </Link>
                            )
                        }
                    >
                        {active
                            ? 'Coba kata kunci lain atau hapus filter.'
                            : 'Pedagang yang didaftarkan Admin atau daftar sendiri akan muncul di sini.'}
                    </EmptyState>
                ) : (
                    <>
                        <div className="overflow-x-auto">
                            <table className="dtable">
                                <thead>
                                    <tr>
                                        <th>Nama usaha</th>
                                        <th>Pemilik</th>
                                        <th>Kategori</th>
                                        <th>Tipe</th>
                                        <th>Status</th>
                                        <th>Jualan sekarang</th>
                                        <th className="text-right">Dagangan</th>
                                        <th className="hidden wide:table-cell">Tanggal daftar</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {sellers.data.map((seller) => (
                                        <tr
                                            key={seller.id}
                                            className="cursor-pointer"
                                            onClick={() => router.visit(`/admin/sellers/${seller.id}`)}
                                        >
                                            <td>
                                                <Link
                                                    href={`/admin/sellers/${seller.id}`}
                                                    className="font-extrabold no-underline hover:underline"
                                                >
                                                    {seller.business_name}
                                                </Link>
                                                {seller.spot_name && (
                                                    <small className="block text-cap text-muted">
                                                        {seller.spot_name}
                                                    </small>
                                                )}
                                            </td>
                                            <td>
                                                {seller.owner_name ?? '—'}
                                                <small className="block text-cap whitespace-nowrap text-muted">
                                                    {seller.phone_display}
                                                </small>
                                            </td>
                                            <td>{seller.category_name}</td>
                                            <td>{sellerTypeLabels[seller.seller_type]}</td>
                                            <td>
                                                <StatusChip status={seller.verification_status} />
                                            </td>
                                            <td className="whitespace-nowrap">
                                                <SellingCell seller={seller} />
                                            </td>
                                            <td className="text-right whitespace-nowrap tabular-nums">
                                                {seller.product_count}
                                                {seller.product_count === 0 &&
                                                    seller.verification_status === 'TERVERIFIKASI' && (
                                                        <span className="tag warn ml-1.5">Kosong</span>
                                                    )}
                                            </td>
                                            <td className="hidden whitespace-nowrap wide:table-cell">
                                                {dateTime(seller.created_at, seller.timezone)}
                                                <span className="zone">{zoneLabel(seller.timezone)}</span>
                                                <small className="block text-cap text-muted">
                                                    {seller.registration_channel === 'ADMIN'
                                                        ? 'Didaftarkan Admin'
                                                        : 'Daftar sendiri'}
                                                </small>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                        <Pagination page={sellers} />
                    </>
                )}
            </div>
        </AdminLayout>
    );
}

/** STATUS_FLOW §6 chip + mode tag; "—" for stalls that cannot sell. */
function SellingCell({ seller }: { seller: SellerItem }) {
    if (seller.verification_status !== 'TERVERIFIKASI') return <span className="text-muted">—</span>;
    if (seller.selling_status === 'BERJUALAN' || seller.selling_status === 'ISTIRAHAT') {
        return (
            <span className="inline-flex items-center gap-1.5">
                <span className={`chip sm ${seller.selling_status === 'BERJUALAN' ? 'hijau' : 'kuning'}`}>
                    {seller.selling_status === 'BERJUALAN' ? 'Sedang Berjualan' : 'Istirahat'}
                </span>
                {seller.selling_mode && (
                    <span className="tag">{seller.selling_mode === 'MANGKAL' ? 'Mangkal' : 'Keliling'}</span>
                )}
            </span>
        );
    }
    return <span className="chip sm abu">Tidak Berjualan</span>;
}

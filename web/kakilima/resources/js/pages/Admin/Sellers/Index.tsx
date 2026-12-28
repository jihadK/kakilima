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
}

interface Filters {
    q: string | null;
    status: string | null;
    category: number | null;
    seller_type: string | null;
    channel: string | null;
}

interface Props {
    sellers: Paginator<SellerItem>;
    filters: Filters;
    categories: CategoryOption[];
}

export default function SellersIndex({ sellers, filters, categories }: Props) {
    const { values, set, reset, active } = useFilters('/admin/sellers', {
        q: filters.q ?? '',
        status: filters.status ?? '',
        category: filters.category ? String(filters.category) : '',
        seller_type: filters.seller_type ?? '',
        channel: filters.channel ?? '',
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
                                        <th>Nomor HP</th>
                                        <th>Kategori</th>
                                        <th>Tipe</th>
                                        <th>Status</th>
                                        <th>Jalur</th>
                                        <th>Tanggal daftar</th>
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
                                            <td>{seller.owner_name ?? '—'}</td>
                                            <td className="whitespace-nowrap">{seller.phone_display}</td>
                                            <td>{seller.category_name}</td>
                                            <td>{sellerTypeLabels[seller.seller_type]}</td>
                                            <td>
                                                <StatusChip status={seller.verification_status} />
                                            </td>
                                            <td>
                                                <span className="tag">
                                                    {seller.registration_channel === 'ADMIN'
                                                        ? 'Admin'
                                                        : 'Daftar sendiri'}
                                                </span>
                                            </td>
                                            <td className="whitespace-nowrap">
                                                {dateTime(seller.created_at, seller.timezone)}
                                                <span className="zone">{zoneLabel(seller.timezone)}</span>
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

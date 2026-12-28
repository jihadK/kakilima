import { Link, router, usePage } from '@inertiajs/react';

import EmptyState from '@/components/EmptyState';
import Icon from '@/components/Icon';
import Pagination from '@/components/Pagination';
import SearchInput from '@/components/SearchInput';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { useFilters } from '@/lib/filters';
import type { Paginator, VerificationStatus } from '@/types';

interface UserItem {
    id: number;
    name: string | null;
    phone_display: string;
    created_at: string;
    last_login_at: string | null;
    deactivated_at: string | null;
    seller_id: number | null;
    seller_status: VerificationStatus | null;
}

interface Props {
    users: Paginator<UserItem>;
    filters: { q: string | null; role: string | null; status: string | null };
}

export default function UsersIndex({ users, filters }: Props) {
    const zone = usePage().props.auth.admin!.zone;
    const { values, set, reset, active } = useFilters('/admin/users', {
        q: filters.q ?? '',
        role: filters.role ?? '',
        status: filters.status ?? '',
    });

    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Pengguna' }]}>
            <PageHeader
                title="Pengguna"
                sub={`${users.total.toLocaleString('id-ID')} akun · satu nomor HP = satu akun (pembeli dan/atau pedagang)`}
            />
            <div className="mb-3.5 flex flex-wrap items-center gap-2.5">
                <SearchInput
                    value={values.q}
                    onChange={(value) => set('q', value, true)}
                    placeholder="Cari nomor HP atau nama"
                />
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Peran"
                    value={values.role}
                    onChange={(event) => set('role', event.target.value)}
                >
                    <option value="">Semua peran</option>
                    <option value="PEMBELI">Pembeli</option>
                    <option value="PEDAGANG">Pedagang</option>
                </select>
                <select
                    className="inp w-auto min-w-[150px]"
                    aria-label="Status akun"
                    value={values.status}
                    onChange={(event) => set('status', event.target.value)}
                >
                    <option value="">Semua status</option>
                    <option value="AKTIF">Aktif</option>
                    <option value="NONAKTIF">Dinonaktifkan</option>
                </select>
            </div>
            <div className="card">
                {users.data.length === 0 ? (
                    <EmptyState
                        title={values.q ? `"${values.q}" tidak ditemukan` : 'Tidak ada pengguna'}
                        action={
                            active && (
                                <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
                                    Hapus filter
                                </button>
                            )
                        }
                    >
                        Periksa lagi nomornya. Pengguna baru muncul setelah masuk ke aplikasi atau didaftarkan Admin.
                    </EmptyState>
                ) : (
                    <>
                        <div className="overflow-x-auto">
                            <table className="dtable">
                                <thead>
                                    <tr>
                                        <th>Nama</th>
                                        <th>Nomor HP</th>
                                        <th>Peran</th>
                                        <th>Tanggal daftar</th>
                                        <th>Login terakhir</th>
                                        <th>Akun</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {users.data.map((user) => (
                                        <tr
                                            key={user.id}
                                            className="cursor-pointer"
                                            onClick={() => router.visit(`/admin/users/${user.id}`)}
                                        >
                                            <td>
                                                <Link
                                                    href={`/admin/users/${user.id}`}
                                                    className="inline-flex items-center gap-2 font-extrabold no-underline hover:underline"
                                                >
                                                    <Icon name="user" size="sm" className="text-muted" />
                                                    {user.name ?? 'Tanpa nama'}
                                                </Link>
                                            </td>
                                            <td className="whitespace-nowrap">{user.phone_display}</td>
                                            <td>
                                                {user.seller_id ? (
                                                    <span className="tag brand">Pedagang</span>
                                                ) : (
                                                    <span className="tag">Pembeli</span>
                                                )}
                                            </td>
                                            <td>
                                                <When at={user.created_at} zone={zone} />
                                            </td>
                                            <td>
                                                <When at={user.last_login_at} zone={zone} empty="Belum pernah" />
                                            </td>
                                            <td>
                                                {user.deactivated_at ? (
                                                    <span className="tag danger">Dinonaktifkan</span>
                                                ) : (
                                                    <span className="tag ok">Aktif</span>
                                                )}
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                        <Pagination page={users} />
                    </>
                )}
            </div>
        </AdminLayout>
    );
}

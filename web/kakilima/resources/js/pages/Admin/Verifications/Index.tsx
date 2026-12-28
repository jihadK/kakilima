import { Link, router } from '@inertiajs/react';

import EmptyState from '@/components/EmptyState';
import Icon from '@/components/Icon';
import type { QueueItem } from '@/components/QueueRow';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { dateTime, hoursBetween, waited, zoneLabel } from '@/lib/format';

interface Props {
    queue: QueueItem[];
    now: string;
}

export default function VerificationsIndex({ queue, now }: Props) {
    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Verifikasi' }]}>
            <PageHeader
                title="Verifikasi pedagang"
                sub={
                    queue.length > 0
                        ? `${queue.length.toLocaleString('id-ID')} menunggu · paling lama di atas · target 1×24 jam`
                        : 'Tidak ada antrian'
                }
            />
            <div className="card">
                {queue.length === 0 ? (
                    <EmptyState title="Semua beres!">
                        Tidak ada pedagang yang menunggu verifikasi. Pendaftar baru akan muncul di sini dan di badge
                        menu.
                    </EmptyState>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="dtable">
                            <thead>
                                <tr>
                                    <th>Nama usaha</th>
                                    <th>Pemilik</th>
                                    <th>Kategori</th>
                                    <th>Diajukan</th>
                                    <th>Menunggu</th>
                                    <th>
                                        <span className="sr-only">Aksi</span>
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {queue.map((item, index) => {
                                    const overdue =
                                        item.submitted_at !== null && hoursBetween(item.submitted_at, now) >= 24;
                                    return (
                                        <tr
                                            key={item.id}
                                            className="cursor-pointer"
                                            onClick={() => router.visit(`/admin/verifications/${item.id}`)}
                                        >
                                            <td>
                                                <b>{item.business_name}</b>
                                                {item.resubmitted && (
                                                    <div className="mt-1">
                                                        <span className="tag info">Pengajuan ulang</span>
                                                    </div>
                                                )}
                                            </td>
                                            <td>{item.owner_name ?? '—'}</td>
                                            <td>{item.category_name}</td>
                                            <td className="whitespace-nowrap">
                                                {item.submitted_at ? (
                                                    <>
                                                        {dateTime(item.submitted_at, item.timezone)}
                                                        <span className="zone">{zoneLabel(item.timezone)}</span>
                                                    </>
                                                ) : (
                                                    '—'
                                                )}
                                            </td>
                                            <td>
                                                {item.submitted_at && (
                                                    <span className={`tag ${overdue ? 'warn' : ''}`}>
                                                        {overdue && <Icon name="clock" size="xs" />}
                                                        {waited(item.submitted_at, now)}
                                                    </span>
                                                )}
                                                {overdue && <span className="sr-only"> · Lewat 24 jam</span>}
                                            </td>
                                            <td className="text-right">
                                                <Link
                                                    href={`/admin/verifications/${item.id}`}
                                                    className={`btn btn-sm ${index === 0 ? 'btn-primary' : 'btn-ghost'}`}
                                                >
                                                    Tinjau
                                                </Link>
                                            </td>
                                        </tr>
                                    );
                                })}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </AdminLayout>
    );
}

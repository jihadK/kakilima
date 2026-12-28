import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import ReasonDialog from '@/components/ReasonDialog';
import StatusChip from '@/components/StatusChip';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import type { Reason, VerificationStatus } from '@/types';

interface Account {
    id: number;
    name: string | null;
    phone_display: string;
    created_at: string;
    last_login_at: string | null;
    deactivated_at: string | null;
    deactivated_reason_label: string | null;
    deactivated_note: string | null;
    pending_phone: { phone_display: string; expires_at: string } | null;
}

interface Device {
    app: 'PEMBELI' | 'PEDAGANG';
    device_name: string | null;
    platform: string;
    last_seen_at: string | null;
}

interface Props {
    account: Account;
    seller: { id: number; business_name: string; status: VerificationStatus } | null;
    devices: Device[];
    reasons: Reason[];
}

export default function UsersShow({ account, seller, devices, reasons }: Props) {
    const zone = usePage().props.auth.admin!.zone;
    const [deactivating, setDeactivating] = useState(false);
    const [activating, setActivating] = useState(false);
    const [changingPhone, setChangingPhone] = useState(false);
    const name = account.name ?? 'Tanpa nama';
    const inactive = account.deactivated_at !== null;

    return (
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Pengguna', href: '/admin/users' },
                { label: 'Detail' },
            ]}
        >
            <PageHeader
                title={name}
                badge={seller ? <span className="tag brand">Pedagang</span> : <span className="tag">Pembeli</span>}
                sub={`${account.phone_display} · ${inactive ? 'akun dinonaktifkan' : 'akun aktif'}`}
                actions={
                    <>
                        {!inactive && !account.pending_phone && (
                            <button type="button" className="btn btn-ghost" onClick={() => setChangingPhone(true)}>
                                <Icon name="phone" size="sm" />
                                Ganti nomor HP
                            </button>
                        )}
                        {inactive ? (
                            <button type="button" className="btn btn-success" onClick={() => setActivating(true)}>
                                <Icon name="check" size="sm" />
                                Aktifkan akun
                            </button>
                        ) : (
                            <button
                                type="button"
                                className="btn btn-danger-outline"
                                onClick={() => setDeactivating(true)}
                            >
                                Nonaktifkan akun
                            </button>
                        )}
                    </>
                }
            />

            {inactive && (
                <div className="banner danger mb-4" role="status">
                    <Icon name="alert" />
                    <div>
                        <b>
                            Dinonaktifkan
                            {account.deactivated_reason_label ? `: ${account.deactivated_reason_label}` : ''}
                        </b>
                        <When at={account.deactivated_at} zone={zone} />
                        {account.deactivated_note && <> · "{account.deactivated_note}"</>}
                    </div>
                </div>
            )}

            {account.pending_phone && (
                <div className="banner warn mb-4" role="status">
                    <Icon name="clock" />
                    <div className="grow">
                        <b>Menunggu masuk dengan nomor baru {account.pending_phone.phone_display}</b>
                        Berlaku sampai <When at={account.pending_phone.expires_at} zone={zone} />. Minta pengguna masuk
                        di aplikasi dengan nomor baru. Admin tidak melihat kode OTP.
                    </div>
                    <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        onClick={() => router.delete(`/admin/users/${account.id}/phone`, { preserveScroll: true })}
                    >
                        Batalkan
                    </button>
                </div>
            )}

            <div className="grid items-start gap-4 desk:grid-cols-2">
                <section className="card">
                    <h2 className="card-title mb-3.5">Data akun</h2>
                    <dl className="dl">
                        <dt>Nama</dt>
                        <dd>{name}</dd>
                        <dt>Nomor HP</dt>
                        <dd>{account.phone_display}</dd>
                        <dt>Tanggal daftar</dt>
                        <dd>
                            <When at={account.created_at} zone={zone} />
                        </dd>
                        <dt>Login terakhir</dt>
                        <dd>
                            <When at={account.last_login_at} zone={zone} empty="Belum pernah" />
                        </dd>
                        <dt>Profil pedagang</dt>
                        <dd className="flex flex-wrap items-center gap-1.5">
                            {seller ? (
                                <>
                                    <Link href={`/admin/sellers/${seller.id}`} className="text-primary-hover">
                                        {seller.business_name}
                                    </Link>
                                    <StatusChip status={seller.status} />
                                </>
                            ) : (
                                <span className="font-semibold text-muted">Tidak ada</span>
                            )}
                        </dd>
                    </dl>
                </section>
                <section className="card">
                    <h2 className="card-title">HP terdaftar notifikasi</h2>
                    {devices.length === 0 ? (
                        <p className="mt-2.5 mb-0 text-sm text-muted">Belum ada HP yang terdaftar.</p>
                    ) : (
                        <table className="dtable mt-2.5">
                            <thead>
                                <tr>
                                    <th>App</th>
                                    <th>HP</th>
                                    <th>Terakhir aktif</th>
                                </tr>
                            </thead>
                            <tbody>
                                {devices.map((device, index) => (
                                    <tr key={index}>
                                        <td>
                                            {device.app === 'PEDAGANG' ? (
                                                <span className="tag brand">Pedagang</span>
                                            ) : (
                                                <span className="tag">Pembeli</span>
                                            )}
                                        </td>
                                        <td>{device.device_name ?? device.platform}</td>
                                        <td>
                                            <When at={device.last_seen_at} zone={zone} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}
                </section>
            </div>

            <ReasonDialog
                open={deactivating}
                onClose={() => setDeactivating(false)}
                title={`Nonaktifkan akun ${name}?`}
                intro="Akun tidak bisa masuk di App Pembeli maupun App Pedagang. Ini berbeda dengan menonaktifkan lapak."
                action={`/admin/users/${account.id}/deactivate`}
                reasons={reasons}
                noteLabel="Catatan (opsional, hanya terlihat oleh Admin)"
                submitLabel="Nonaktifkan Akun"
            />

            <Modal
                open={activating}
                title={`Aktifkan akun ${name}?`}
                onClose={() => setActivating(false)}
                footer={
                    <>
                        <button type="button" className="btn btn-ghost" onClick={() => setActivating(false)}>
                            Batal
                        </button>
                        <button
                            type="button"
                            className="btn btn-success"
                            onClick={() =>
                                router.post(
                                    `/admin/users/${account.id}/activate`,
                                    {},
                                    { preserveScroll: true, onFinish: () => setActivating(false) },
                                )
                            }
                        >
                            Aktifkan
                        </button>
                    </>
                }
            >
                <p className="m-0 text-sm text-muted">Pengguna bisa masuk lagi dengan nomor HP-nya.</p>
            </Modal>

            <Modal open={changingPhone} title="Ganti nomor HP" onClose={() => setChangingPhone(false)}>
                <Form
                    action={`/admin/users/${account.id}/phone`}
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setChangingPhone(false)}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <p className="m-0 text-sm text-muted">
                                Nomor baru harus belum dipakai akun lain. Berlaku 24 jam: pengguna harus masuk dengan
                                nomor baru di aplikasi.
                            </p>
                            <div>
                                <label className="field-label" htmlFor="new-phone">
                                    Nomor HP baru
                                </label>
                                <input
                                    id="new-phone"
                                    name="phone"
                                    type="tel"
                                    inputMode="tel"
                                    maxLength={20}
                                    className={`inp ${errors.phone ? 'err' : ''}`}
                                />
                                <FieldError message={errors.phone} />
                            </div>
                            <div className="flex justify-end gap-2.5">
                                <button type="button" className="btn btn-ghost" onClick={() => setChangingPhone(false)}>
                                    Batal
                                </button>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    {processing && <span className="spin" />}
                                    Simpan
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Modal>
        </AdminLayout>
    );
}

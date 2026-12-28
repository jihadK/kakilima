import { Form, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { roleLabels } from '@/lib/format';
import type { AdminRole, FlashData, Zone } from '@/types';

interface AdminRow {
    id: number;
    name: string;
    email: string;
    role: AdminRole;
    is_active: boolean;
    must_change_password: boolean;
    last_login_at: string | null;
    is_me: boolean;
    is_last_super: boolean;
}

type Confirm = { kind: 'reset' | 'deactivate' | 'activate'; admin: AdminRow };

const roles: { value: AdminRole; hint: string }[] = [
    { value: 'ADMIN', hint: 'Verifikasi, kelola pedagang & kategori. Pengaturan hanya lihat.' },
    { value: 'SUPER_ADMIN', hint: 'Semua akses, termasuk Pengaturan Sistem & Akun Admin.' },
];

export default function AdminsIndex({ admins, zone }: { admins: AdminRow[]; zone: Zone }) {
    const page = usePage();
    const [adding, setAdding] = useState(false);
    const [role, setRole] = useState<AdminRole>('ADMIN');
    const [confirm, setConfirm] = useState<Confirm | null>(null);
    const [secret, setSecret] = useState<FlashData['temporary_password'] | null>(page.flash.temporary_password ?? null);
    const [copied, setCopied] = useState(false);
    const supers = admins.filter((admin) => admin.role === 'SUPER_ADMIN' && admin.is_active).length;

    // The temporary password arrives once as flash data and is kept only in this component's state.
    useEffect(
        () =>
            router.on('flash', (event) => {
                if (event.detail.flash.temporary_password) {
                    setCopied(false);
                    setSecret(event.detail.flash.temporary_password);
                }
            }),
        [],
    );

    const run = () => {
        if (!confirm) return;
        const paths = { reset: 'password', deactivate: 'deactivate', activate: 'activate' } as const;
        router.post(
            `/admin/admins/${confirm.admin.id}/${paths[confirm.kind]}`,
            {},
            { preserveScroll: true, onFinish: () => setConfirm(null) },
        );
    };

    const deactivateBlock = (admin: AdminRow) =>
        admin.is_me
            ? 'Tidak bisa menonaktifkan diri sendiri'
            : admin.is_last_super
              ? 'Tidak bisa menonaktifkan Super Admin terakhir'
              : null;

    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Akun Admin' }]}>
            <PageHeader
                title="Akun Admin"
                sub={`${admins.length} akun · ${supers} Super Admin`}
                actions={
                    <button type="button" className="btn btn-primary" onClick={() => setAdding(true)}>
                        <Icon name="plus" size="sm" />
                        Tambah Admin
                    </button>
                }
            />
            <div className="card overflow-x-auto">
                <table className="dtable">
                    <thead>
                        <tr>
                            <th>Nama</th>
                            <th>Email</th>
                            <th>Peran</th>
                            <th>Status</th>
                            <th>Login terakhir</th>
                            <th>
                                <span className="sr-only">Aksi</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {admins.map((admin) => {
                            const blocked = deactivateBlock(admin);
                            return (
                                <tr key={admin.id}>
                                    <td>
                                        <div className="flex items-center gap-2.5">
                                            <Icon name="user" size="sm" className="text-muted" />
                                            <div>
                                                <b>{admin.name}</b>
                                                {admin.is_me && (
                                                    <small className="block text-cap text-muted">Anda</small>
                                                )}
                                                {admin.must_change_password && !admin.is_me && (
                                                    <small className="block text-cap text-warning">
                                                        Belum ganti sandi sementara
                                                    </small>
                                                )}
                                            </div>
                                        </div>
                                    </td>
                                    <td>{admin.email}</td>
                                    <td>
                                        <span className={`tag ${admin.role === 'SUPER_ADMIN' ? 'brand' : ''}`}>
                                            {roleLabels[admin.role]}
                                        </span>
                                    </td>
                                    <td>
                                        {admin.is_active ? (
                                            <span className="tag ok">Aktif</span>
                                        ) : (
                                            <span className="tag danger">Nonaktif</span>
                                        )}
                                    </td>
                                    <td>
                                        <When at={admin.last_login_at} zone={zone} empty="Belum pernah" />
                                    </td>
                                    <td className="text-right whitespace-nowrap">
                                        {admin.is_active ? (
                                            <>
                                                <button
                                                    type="button"
                                                    className="btn-link"
                                                    disabled={admin.is_me}
                                                    title={
                                                        admin.is_me
                                                            ? 'Ganti sandi sendiri lewat Profil saya'
                                                            : undefined
                                                    }
                                                    onClick={() => setConfirm({ kind: 'reset', admin })}
                                                >
                                                    Reset sandi
                                                </button>{' '}
                                                <button
                                                    type="button"
                                                    className="btn-link danger"
                                                    disabled={blocked !== null}
                                                    title={blocked ?? undefined}
                                                    onClick={() => setConfirm({ kind: 'deactivate', admin })}
                                                >
                                                    Nonaktifkan
                                                </button>
                                            </>
                                        ) : (
                                            <button
                                                type="button"
                                                className="btn-link"
                                                onClick={() => setConfirm({ kind: 'activate', admin })}
                                            >
                                                Aktifkan
                                            </button>
                                        )}
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>

            <Modal open={adding} title="Tambah Admin" onClose={() => setAdding(false)}>
                <Form
                    action="/admin/admins"
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setAdding(false)}
                    resetOnSuccess
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label className="field-label" htmlFor="admin-name">
                                    Nama
                                </label>
                                <input
                                    id="admin-name"
                                    name="name"
                                    maxLength={60}
                                    required
                                    className={`inp ${errors.name ? 'err' : ''}`}
                                />
                                <FieldError message={errors.name} />
                            </div>
                            <div>
                                <label className="field-label" htmlFor="admin-email">
                                    Email
                                </label>
                                <input
                                    id="admin-email"
                                    name="email"
                                    type="email"
                                    maxLength={120}
                                    required
                                    className={`inp ${errors.email ? 'err' : ''}`}
                                />
                                <FieldError message={errors.email} />
                            </div>
                            <fieldset className="m-0 flex flex-col gap-2 border-0 p-0">
                                <legend className="field-label">Peran</legend>
                                {roles.map((option) => (
                                    <label
                                        key={option.value}
                                        className={`flex cursor-pointer items-start gap-3 rounded-md border-[1.5px] px-3.5 py-2.5 text-sm font-bold ${
                                            role === option.value ? 'border-primary bg-primary-soft' : 'border-line'
                                        }`}
                                    >
                                        <input
                                            type="radio"
                                            name="role"
                                            value={option.value}
                                            checked={role === option.value}
                                            onChange={() => setRole(option.value)}
                                            className="mt-0.5 size-[18px] accent-primary"
                                        />
                                        <span>
                                            {roleLabels[option.value]}
                                            <small className="block font-medium text-muted">{option.hint}</small>
                                        </span>
                                    </label>
                                ))}
                                <FieldError message={errors.role} />
                            </fieldset>
                            <div className="flex justify-end gap-2.5">
                                <button type="button" className="btn btn-ghost" onClick={() => setAdding(false)}>
                                    Batal
                                </button>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
                                    {processing && <span className="spin" />}
                                    Buat Akun
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </Modal>

            <Modal
                open={confirm !== null}
                title={
                    confirm?.kind === 'reset'
                        ? `Reset sandi ${confirm.admin.name}?`
                        : confirm?.kind === 'deactivate'
                          ? `Nonaktifkan ${confirm.admin.name}?`
                          : `Aktifkan ${confirm?.admin.name ?? ''}?`
                }
                onClose={() => setConfirm(null)}
                footer={
                    <>
                        <button type="button" className="btn btn-ghost" onClick={() => setConfirm(null)}>
                            Batal
                        </button>
                        <button
                            type="button"
                            className={`btn ${confirm?.kind === 'deactivate' ? 'btn-danger' : 'btn-primary'}`}
                            onClick={run}
                        >
                            {confirm?.kind === 'reset'
                                ? 'Reset sandi'
                                : confirm?.kind === 'deactivate'
                                  ? 'Nonaktifkan'
                                  : 'Aktifkan'}
                        </button>
                    </>
                }
            >
                <p className="m-0 text-sm text-muted">
                    {confirm?.kind === 'reset' &&
                        'Sandi sementara baru dibuat dan semua sesi akun ini langsung keluar. Pemilik akun wajib menggantinya saat masuk.'}
                    {confirm?.kind === 'deactivate' && 'Akun tidak bisa masuk ke Portal Admin sampai diaktifkan lagi.'}
                    {confirm?.kind === 'activate' && 'Akun bisa masuk lagi dengan sandi yang ada.'}
                </p>
            </Modal>

            <Modal
                open={secret !== null && secret !== undefined}
                title={secret?.title ?? ''}
                onClose={() => setSecret(null)}
                footer={
                    <button type="button" className="btn btn-primary" onClick={() => setSecret(null)}>
                        Sudah Saya Catat
                    </button>
                }
            >
                <p className="m-0 text-sm text-muted">
                    Berikan sandi sementara ini secara langsung. <b className="text-ink">Hanya ditampilkan sekali.</b>{' '}
                    {secret?.name} wajib menggantinya saat pertama masuk.
                </p>
                <div className="flex items-center justify-between gap-3 rounded-lg bg-surface-2 px-4 py-3">
                    <code className="font-mono text-title font-extrabold tracking-[1px] select-all">
                        {secret?.password}
                    </code>
                    <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        onClick={() => {
                            if (secret)
                                void navigator.clipboard?.writeText(secret.password).then(() => setCopied(true));
                        }}
                    >
                        <Icon name={copied ? 'check' : 'copy'} size="sm" />
                        {copied ? 'Tersalin' : 'Salin'}
                    </button>
                </div>
                <div className="banner warn">
                    <Icon name="alert" />
                    <div>
                        Jangan kirim sandi lewat grup chat. Setelah ditutup, sandi tidak bisa dilihat lagi (gunakan
                        Reset sandi).
                    </div>
                </div>
            </Modal>
        </AdminLayout>
    );
}

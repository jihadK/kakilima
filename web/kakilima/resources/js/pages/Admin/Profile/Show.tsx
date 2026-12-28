import { Form } from '@inertiajs/react';

import FieldError from '@/components/FieldError';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { roleLabels, zoneOptions } from '@/lib/format';
import type { AdminRole, Iana } from '@/types';

interface Props {
    profile: { name: string; email: string; role: AdminRole; timezone: Iana };
}

export default function ProfileShow({ profile }: Props) {
    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Profil saya' }]}>
            <PageHeader title="Profil saya" sub={`${profile.email} · ${roleLabels[profile.role]}`} />
            <div className="grid items-start gap-4 desk:grid-cols-2">
                <section className="card">
                    <h2 className="card-title">Data diri</h2>
                    <Form
                        action="/admin/profile"
                        method="put"
                        options={{ preserveScroll: true }}
                        className="mt-3.5 flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div>
                                    <label className="field-label" htmlFor="profile-name">
                                        Nama
                                    </label>
                                    <input
                                        id="profile-name"
                                        name="name"
                                        defaultValue={profile.name}
                                        maxLength={60}
                                        required
                                        className={`inp ${errors.name ? 'err' : ''}`}
                                    />
                                    <FieldError message={errors.name} />
                                </div>
                                <div>
                                    <label className="field-label" htmlFor="profile-email">
                                        Email
                                    </label>
                                    <input id="profile-email" className="inp" value={profile.email} readOnly />
                                    <div className="hint">Email diubah oleh Super Admin lain.</div>
                                </div>
                                <div>
                                    <label className="field-label" htmlFor="profile-zone">
                                        Zona waktu saya
                                    </label>
                                    <select
                                        id="profile-zone"
                                        name="timezone"
                                        defaultValue={profile.timezone}
                                        className={`inp ${errors.timezone ? 'err' : ''}`}
                                    >
                                        {zoneOptions.map((zone) => (
                                            <option key={zone.value} value={zone.value}>
                                                {zone.label} · {zone.value}
                                            </option>
                                        ))}
                                    </select>
                                    <div className="hint">
                                        Dipakai untuk sapaan, riwayat, dan daftar yang bukan milik lapak.
                                    </div>
                                    <FieldError message={errors.timezone} />
                                </div>
                                <div>
                                    <button type="submit" className="btn btn-primary" disabled={processing}>
                                        {processing && <span className="spin" />}
                                        Simpan
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>
                <section className="card">
                    <h2 className="card-title">Ganti kata sandi</h2>
                    <Form
                        action="/admin/profile/password"
                        method="put"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        resetOnError
                        className="mt-3.5 flex flex-col gap-3.5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div>
                                    <label className="field-label" htmlFor="current_password">
                                        Kata sandi sekarang
                                    </label>
                                    <input
                                        id="current_password"
                                        name="current_password"
                                        type="password"
                                        autoComplete="current-password"
                                        required
                                        className={`inp ${errors.current_password ? 'err' : ''}`}
                                    />
                                    <FieldError message={errors.current_password} />
                                </div>
                                <div>
                                    <label className="field-label" htmlFor="new_password">
                                        Kata sandi baru
                                    </label>
                                    <input
                                        id="new_password"
                                        name="password"
                                        type="password"
                                        autoComplete="new-password"
                                        minLength={10}
                                        required
                                        className={`inp ${errors.password ? 'err' : ''}`}
                                    />
                                    {errors.password ? (
                                        <FieldError message={errors.password} />
                                    ) : (
                                        <div className="hint">Minimal 10 karakter.</div>
                                    )}
                                </div>
                                <div>
                                    <label className="field-label" htmlFor="new_password_confirmation">
                                        Ulangi kata sandi baru
                                    </label>
                                    <input
                                        id="new_password_confirmation"
                                        name="password_confirmation"
                                        type="password"
                                        autoComplete="new-password"
                                        required
                                        className={`inp ${errors.password_confirmation ? 'err' : ''}`}
                                    />
                                    <FieldError message={errors.password_confirmation} />
                                </div>
                                <p className="m-0 text-cap text-muted">
                                    Setelah diganti, perangkat lain yang masuk dengan akun ini otomatis keluar.
                                </p>
                                <div>
                                    <button type="submit" className="btn btn-primary" disabled={processing}>
                                        {processing && <span className="spin" />}
                                        Ganti Kata Sandi
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </AdminLayout>
    );
}

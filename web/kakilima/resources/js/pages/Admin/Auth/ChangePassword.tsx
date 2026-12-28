import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import AuthLayout from '@/layouts/AuthLayout';

export default function ChangePassword() {
    const [password, setPassword] = useState('');
    const [confirmation, setConfirmation] = useState('');
    const longEnough = password.length >= 10;
    const same = confirmation !== '' && confirmation === password;

    return (
        <AuthLayout>
            <div>
                <h1 className="m-0 text-h1 font-extrabold">Buat kata sandi baru</h1>
                <div className="text-sm text-muted">
                    Akun Anda memakai sandi sementara. Ganti dulu sebelum melanjutkan.
                </div>
            </div>
            <Form action="/admin/password" method="post" resetOnError className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label className="field-label" htmlFor="password">
                                Kata sandi baru
                            </label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                                minLength={10}
                                value={password}
                                onChange={(event) => setPassword(event.target.value)}
                                className={`inp ${errors.password ? 'err' : ''}`}
                            />
                            <ul className="m-0 mt-2 flex list-none flex-col gap-1 p-0 text-cap">
                                <li
                                    className={`flex items-center gap-1.5 ${longEnough ? 'text-success' : 'text-muted'}`}
                                >
                                    <Icon name="check" size="xs" />
                                    Minimal 10 karakter
                                </li>
                                <li className="flex items-center gap-1.5 text-muted">
                                    <Icon name="check" size="xs" />
                                    Beda dengan sandi sementara
                                </li>
                            </ul>
                            <FieldError message={errors.password} />
                        </div>
                        <div>
                            <label className="field-label" htmlFor="password_confirmation">
                                Ulangi kata sandi
                            </label>
                            <input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                value={confirmation}
                                onChange={(event) => setConfirmation(event.target.value)}
                                className={`inp ${same ? 'ok' : ''} ${errors.password_confirmation ? 'err' : ''}`}
                            />
                            {same && (
                                <div className="msg ok">
                                    <Icon name="check-circle" size="xs" />
                                    Sama
                                </div>
                            )}
                            <FieldError message={errors.password_confirmation} />
                        </div>
                        <button type="submit" className="btn btn-primary w-full" disabled={processing}>
                            {processing && <span className="spin" />}
                            Simpan &amp; Masuk
                        </button>
                        <Link href="/admin/logout" method="post" as="button" className="btn-link self-center">
                            Keluar
                        </Link>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}

import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    const { status } = usePage().props;
    const [remember, setRemember] = useState(false);

    return (
        <AuthLayout>
            <div>
                <h1 className="m-0 text-h1 font-extrabold">Masuk</h1>
                <div className="text-sm text-muted">Pakai email dan kata sandi Admin.</div>
            </div>
            {status && (
                <div className="banner info" role="status">
                    <Icon name="info" />
                    <div>{status}</div>
                </div>
            )}
            <Form action="/admin/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => {
                    const locked = errors.email?.startsWith('Terlalu banyak') ?? false;
                    return (
                        <>
                            {locked && (
                                <div className="banner danger" role="alert">
                                    <Icon name="lock" />
                                    <div>
                                        <b>Terlalu banyak percobaan</b>
                                        {errors.email}
                                    </div>
                                </div>
                            )}
                            <div>
                                <label className="field-label" htmlFor="email">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    required
                                    autoFocus
                                    className={`inp ${errors.email && !locked ? 'err' : ''}`}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                />
                            </div>
                            <div>
                                <label className="field-label" htmlFor="password">
                                    Kata sandi
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    className={`inp ${(errors.email && !locked) || errors.password ? 'err' : ''}`}
                                />
                                {!locked && <FieldError id="email-error" message={errors.email ?? errors.password} />}
                            </div>
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <label className="inline-flex cursor-pointer items-center gap-2 text-sm font-semibold">
                                    <input
                                        type="checkbox"
                                        name="remember"
                                        checked={remember}
                                        onChange={(event) => setRemember(event.target.checked)}
                                        className="size-[18px] accent-primary"
                                    />
                                    Ingat saya
                                </label>
                                <span className="text-cap text-muted">Lupa sandi? Hubungi Super Admin</span>
                            </div>
                            <button type="submit" className="btn btn-primary w-full" disabled={processing}>
                                {processing ? (
                                    <>
                                        <span className="spin" />
                                        Memeriksa…
                                    </>
                                ) : (
                                    'Masuk'
                                )}
                            </button>
                        </>
                    );
                }}
            </Form>
        </AuthLayout>
    );
}

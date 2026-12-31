import { Link, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';

import FieldError from '@/components/FieldError';
import Icon, { type IconName } from '@/components/Icon';
import Modal from '@/components/Modal';
import PhotoInput from '@/components/PhotoInput';
import Switch from '@/components/Switch';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { zoneOptions } from '@/lib/format';
import type { CategoryOption, Iana, SellerType, Zone } from '@/types';

interface Props {
    categories: CategoryOption[];
    radius_default: number | string;
}

interface PhoneCheck {
    valid: boolean;
    display?: string;
    level?: 'ok' | 'info' | 'error';
    message: string;
    seller_url?: string | null;
    owner?: { kind: string; business_name?: string };
    registrable?: boolean;
}

interface FormData {
    phone: string;
    owner_name: string;
    business_name: string;
    category_id: string;
    seller_type: SellerType;
    stall_photo: File | null;
    ktp_photo: File | null;
    spot_name: string;
    spot_lat: string;
    spot_lng: string;
    delivery_enabled: boolean;
    delivery_fee: string;
    delivery_radius_km: string;
    timezone: Iana;
    timezone_manual: boolean;
    show_contact: boolean;
}

const types: { value: SellerType; label: string; icon: IconName }[] = [
    { value: 'KELILING', label: 'Keliling', icon: 'gerobak' },
    { value: 'MANGKAL', label: 'Mangkal', icon: 'pin-lapak' },
    { value: 'KEDUANYA', label: 'Keliling & Mangkal', icon: 'keduanya' },
];

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="card">
            <h2 className="card-title">{title}</h2>
            <div className="mt-3.5 grid gap-4 tablet:grid-cols-2">{children}</div>
        </section>
    );
}

function Required() {
    return <span className="text-danger">*</span>;
}

/** Only filled values are sent; booleans as checkbox-style `on` so the server reads them as `true`. */
function payload(data: FormData): Record<string, string | File> {
    const out: Record<string, string | File> = {};
    for (const [key, value] of Object.entries(data)) {
        if (value === null || value === '' || value === false) continue;
        out[key] = value === true ? 'on' : value;
    }
    if (!data.delivery_enabled) {
        delete out.delivery_fee;
        delete out.delivery_radius_km;
    }
    if (typeof out.delivery_radius_km === 'string') out.delivery_radius_km = out.delivery_radius_km.replace(',', '.');
    return out;
}

export default function SellersCreate({ categories, radius_default }: Props) {
    const form = useForm<FormData>({
        phone: '',
        owner_name: '',
        business_name: '',
        category_id: '',
        seller_type: 'KELILING',
        stall_photo: null,
        ktp_photo: null,
        spot_name: '',
        spot_lat: '',
        spot_lng: '',
        delivery_enabled: false,
        delivery_fee: '',
        delivery_radius_km: '',
        timezone: 'Asia/Jakarta',
        timezone_manual: false,
        show_contact: true,
    });
    const { data, setData, errors, processing } = form;

    const [check, setCheck] = useState<PhoneCheck | null>(null);
    const [checking, setChecking] = useState(false);
    const [confirming, setConfirming] = useState(false);
    const [autoZone, setAutoZone] = useState<Zone | null>(null);
    const checkTimer = useRef<number | undefined>(undefined);

    const runCheck = (phone: string) => {
        window.clearTimeout(checkTimer.current);
        if (phone.replace(/\D/g, '').length < 9) {
            setCheck(null);
            return;
        }
        checkTimer.current = window.setTimeout(async () => {
            setChecking(true);
            try {
                const response = await fetch(`/admin/sellers/phone-check?phone=${encodeURIComponent(phone)}`, {
                    headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' },
                    credentials: 'same-origin',
                });
                if (response.ok) setCheck((await response.json()) as PhoneCheck);
            } finally {
                setChecking(false);
            }
        }, 400);
    };

    useEffect(() => () => window.clearTimeout(checkTimer.current), []);

    // Zone guess from the spot (AT-15); a manual choice wins and is recorded as ADMIN.
    useEffect(() => {
        const lat = Number(data.spot_lat.replace(',', '.'));
        const lng = Number(data.spot_lng.replace(',', '.'));
        if (data.spot_lat === '' || data.spot_lng === '' || Number.isNaN(lat) || Number.isNaN(lng)) {
            setAutoZone(null);
            return;
        }
        const controller = new AbortController();
        const timer = window.setTimeout(async () => {
            try {
                const response = await fetch(`/admin/sellers/timezone?lat=${lat}&lng=${lng}`, {
                    headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' },
                    credentials: 'same-origin',
                    signal: controller.signal,
                });
                if (!response.ok) return;
                const body = (await response.json()) as { timezone: Zone | null };
                setAutoZone(body.timezone);
                if (body.timezone && !data.timezone_manual) setData('timezone', body.timezone.iana);
            } catch {
                // aborted or offline: keep the current choice
            }
        }, 400);
        return () => {
            controller.abort();
            window.clearTimeout(timer);
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [data.spot_lat, data.spot_lng]);

    const blocked = check?.valid === true && check.registrable === false;
    const phoneDisplay = check?.valid ? check.display : data.phone;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        if (blocked) return;
        setConfirming(true);
    };

    const send = () => {
        form.transform(payload);
        form.post('/admin/sellers', {
            forceFormData: true,
            onFinish: () => setConfirming(false),
        });
    };

    const useMyLocation = () => {
        navigator.geolocation?.getCurrentPosition((position) => {
            setData((current) => ({
                ...current,
                spot_lat: position.coords.latitude.toFixed(7),
                spot_lng: position.coords.longitude.toFixed(7),
            }));
        });
    };

    return (
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Pedagang', href: '/admin/sellers' },
                { label: 'Daftarkan' },
            ]}
        >
            <PageHeader
                title="Daftarkan Pedagang"
                sub="Akun langsung terverifikasi. Pedagang cukup masuk dengan nomor HP-nya."
            />
            <form onSubmit={submit} className="flex flex-col gap-4" noValidate>
                <Section title="1. Pemilik">
                    <div>
                        <label className="field-label" htmlFor="phone">
                            Nomor HP <Required />
                        </label>
                        <input
                            id="phone"
                            type="tel"
                            inputMode="tel"
                            autoComplete="off"
                            maxLength={20}
                            placeholder="0812 3456 7890"
                            className={`inp ${errors.phone || check?.level === 'error' || check?.valid === false ? 'err' : check?.level === 'ok' ? 'ok' : ''}`}
                            value={data.phone}
                            onChange={(event) => {
                                setData('phone', event.target.value);
                                runCheck(event.target.value);
                            }}
                            onBlur={() => runCheck(data.phone)}
                            aria-describedby="phone-check"
                        />
                        <div id="phone-check" aria-live="polite">
                            {checking && <div className="hint">Memeriksa nomor…</div>}
                            {!checking && check && (
                                <div
                                    className={`msg ${check.valid ? (check.level === 'error' ? 'err' : check.level) : 'err'}`}
                                >
                                    <Icon
                                        name={
                                            check.level === 'ok'
                                                ? 'check-circle'
                                                : check.level === 'info'
                                                  ? 'info'
                                                  : 'alert'
                                        }
                                        size="xs"
                                    />
                                    <span>
                                        {check.message}
                                        {check.seller_url && (
                                            <>
                                                {' '}
                                                <Link href={check.seller_url} className="font-extrabold">
                                                    {check.owner?.business_name ?? 'Lihat pedagang'}
                                                </Link>
                                            </>
                                        )}
                                    </span>
                                </div>
                            )}
                        </div>
                        <FieldError message={errors.phone} />
                    </div>
                    <div>
                        <label className="field-label" htmlFor="owner_name">
                            Nama pemilik <Required />
                        </label>
                        <input
                            id="owner_name"
                            className={`inp ${errors.owner_name ? 'err' : ''}`}
                            maxLength={60}
                            value={data.owner_name}
                            onChange={(event) => setData('owner_name', event.target.value)}
                        />
                        <FieldError message={errors.owner_name} />
                    </div>
                </Section>

                <Section title="2. Lapak">
                    <div>
                        <label className="field-label" htmlFor="business_name">
                            Nama usaha <Required />
                        </label>
                        <input
                            id="business_name"
                            className={`inp ${errors.business_name ? 'err' : ''}`}
                            maxLength={60}
                            value={data.business_name}
                            onChange={(event) => setData('business_name', event.target.value)}
                        />
                        <div className="hint">Nama yang dilihat pembeli di peta. 2–60 karakter.</div>
                        <FieldError message={errors.business_name} />
                    </div>
                    <div>
                        <label className="field-label" htmlFor="category_id">
                            Kategori <Required />
                        </label>
                        <select
                            id="category_id"
                            className={`inp ${errors.category_id ? 'err' : ''}`}
                            value={data.category_id}
                            onChange={(event) => setData('category_id', event.target.value)}
                        >
                            <option value="">Pilih kategori</option>
                            {categories.map((category) => (
                                <option key={category.id} value={category.id}>
                                    {category.name}
                                </option>
                            ))}
                        </select>
                        <FieldError message={errors.category_id} />
                    </div>
                    <fieldset className="m-0 border-0 p-0 tablet:col-span-2">
                        <legend className="field-label">
                            Tipe <Required />
                        </legend>
                        <div className="grid grid-cols-3 gap-2.5">
                            {types.map((type) => (
                                <button
                                    key={type.value}
                                    type="button"
                                    aria-pressed={data.seller_type === type.value}
                                    onClick={() => setData('seller_type', type.value)}
                                    className={`flex min-h-[72px] cursor-pointer flex-col items-center justify-center gap-1.5 rounded-md border-[1.5px] px-2 text-sm font-bold ${
                                        data.seller_type === type.value
                                            ? 'border-primary bg-primary-soft text-primary-hover'
                                            : 'border-line bg-white text-ink'
                                    }`}
                                >
                                    <Icon name={type.icon} />
                                    {type.label}
                                </button>
                            ))}
                        </div>
                        <FieldError message={errors.seller_type} />
                    </fieldset>
                    <div className="tablet:col-span-2">
                        <PhotoInput
                            label="Foto lapak"
                            value={data.stall_photo}
                            onChange={(file) => setData('stall_photo', file)}
                            error={errors.stall_photo}
                            hint="JPG/PNG maksimal 5 MB. Dikecilkan otomatis sebelum diunggah."
                        />
                    </div>
                    <div className="tablet:col-span-2">
                        <PhotoInput
                            label="Foto KTP"
                            optional
                            value={data.ktp_photo}
                            onChange={(file) => setData('ktp_photo', file)}
                            error={errors.ktp_photo}
                            hint="Boleh dikosongkan bila Admin sudah bertemu pedagang."
                        />
                        <div className="hint flex items-center gap-1.5">
                            <Icon name="lock" size="xs" />
                            Data pribadi: disimpan privat, hanya Admin yang bisa membuka, dan setiap akses dicatat.
                        </div>
                    </div>
                </Section>

                <Section title="3. Lokasi & waktu">
                    <fieldset className="m-0 border-0 p-0 tablet:col-span-2">
                        <legend className="field-label">
                            Titik mangkal utama <span className="font-semibold text-muted">(opsional)</span>
                        </legend>
                        <div className="grid gap-3 tablet:grid-cols-[1fr_1fr_auto]">
                            <div>
                                <label className="sr-only" htmlFor="spot_lat">
                                    Lintang
                                </label>
                                <input
                                    id="spot_lat"
                                    inputMode="decimal"
                                    placeholder="Lintang, mis. -7.7556"
                                    className={`inp ${errors.spot_lat ? 'err' : ''}`}
                                    value={data.spot_lat}
                                    onChange={(event) => setData('spot_lat', event.target.value)}
                                />
                            </div>
                            <div>
                                <label className="sr-only" htmlFor="spot_lng">
                                    Bujur
                                </label>
                                <input
                                    id="spot_lng"
                                    inputMode="decimal"
                                    placeholder="Bujur, mis. 110.3776"
                                    className={`inp ${errors.spot_lat ? 'err' : ''}`}
                                    value={data.spot_lng}
                                    onChange={(event) => setData('spot_lng', event.target.value)}
                                />
                            </div>
                            <button type="button" className="btn btn-ghost" onClick={useMyLocation}>
                                <Icon name="pin" size="sm" />
                                Pakai lokasi saya
                            </button>
                        </div>
                        <div className="hint">
                            Kosongkan bila pedagang keliling; pedagang ditanya "Jualan di sini?" saat mulai jualan.
                        </div>
                        <FieldError message={errors.spot_lat} />
                    </fieldset>
                    <div>
                        <label className="field-label" htmlFor="spot_name">
                            Nama tempat <span className="font-semibold text-muted">(opsional)</span>
                        </label>
                        <input
                            id="spot_name"
                            className={`inp ${errors.spot_name ? 'err' : ''}`}
                            maxLength={60}
                            placeholder="Depan SD Pogung"
                            value={data.spot_name}
                            onChange={(event) => setData('spot_name', event.target.value)}
                        />
                        <FieldError message={errors.spot_name} />
                    </div>
                    <fieldset className="m-0 border-0 p-0">
                        <legend className="field-label">
                            Zona waktu lapak <Required />
                        </legend>
                        <div className="inline-flex overflow-hidden rounded-md border-[1.5px] border-line-strong">
                            {zoneOptions.map((zone) => (
                                <button
                                    key={zone.value}
                                    type="button"
                                    aria-pressed={data.timezone === zone.value}
                                    title={zone.hint}
                                    onClick={() =>
                                        setData((current) => ({
                                            ...current,
                                            timezone: zone.value,
                                            timezone_manual: autoZone === null || autoZone.iana !== zone.value,
                                        }))
                                    }
                                    className={`h-11 min-w-[72px] cursor-pointer border-0 px-4 text-base font-extrabold ${
                                        data.timezone === zone.value ? 'bg-primary text-white' : 'bg-white text-ink'
                                    }`}
                                >
                                    {zone.label}
                                </button>
                            ))}
                        </div>
                        <div className="hint">
                            {data.timezone_manual
                                ? 'Diatur manual — tercatat "diatur Admin".'
                                : autoZone
                                  ? `Terisi otomatis dari titik mangkal (${autoZone.label}).`
                                  : 'Terisi otomatis dari titik mangkal. Tanpa titik, bawaan WIB.'}
                        </div>
                        <FieldError message={errors.timezone} />
                    </fieldset>
                </Section>

                <Section title="4. Layanan">
                    <div>
                        <Switch
                            checked={data.delivery_enabled}
                            onChange={(value) => setData('delivery_enabled', value)}
                            label="Melayani antar"
                            showLabel
                        />
                        {data.delivery_enabled && (
                            <div className="mt-2.5 grid grid-cols-2 gap-3">
                                <div>
                                    <label className="field-label" htmlFor="delivery_fee">
                                        Ongkir
                                    </label>
                                    <div className={`affix ${errors.delivery_fee ? 'err' : ''}`}>
                                        <span>Rp</span>
                                        <input
                                            id="delivery_fee"
                                            inputMode="numeric"
                                            className="inp"
                                            placeholder="0"
                                            value={data.delivery_fee}
                                            onChange={(event) =>
                                                setData('delivery_fee', event.target.value.replace(/\D/g, ''))
                                            }
                                        />
                                    </div>
                                    <FieldError message={errors.delivery_fee} />
                                </div>
                                <div>
                                    <label className="field-label" htmlFor="delivery_radius_km">
                                        Radius antar
                                    </label>
                                    <div className={`affix ${errors.delivery_radius_km ? 'err' : ''}`}>
                                        <input
                                            id="delivery_radius_km"
                                            inputMode="decimal"
                                            className="inp"
                                            placeholder={String(radius_default).replace('.', ',')}
                                            value={data.delivery_radius_km}
                                            onChange={(event) => setData('delivery_radius_km', event.target.value)}
                                        />
                                        <span>km</span>
                                    </div>
                                    <div className="hint">
                                        Kosongkan untuk ikut parameter (sekarang{' '}
                                        {String(radius_default).replace('.', ',')} km).
                                    </div>
                                    <FieldError message={errors.delivery_radius_km} />
                                </div>
                            </div>
                        )}
                    </div>
                    <div>
                        <Switch
                            checked={data.show_contact}
                            onChange={(value) => setData('show_contact', value)}
                            label="Tampilkan tombol telepon/WA di Detail Lapak"
                            showLabel
                        />
                        <div className="hint">
                            Pembeli bisa menghubungi pedagang langsung. Bisa dimatikan pedagang nanti.
                        </div>
                    </div>
                </Section>

                <div className="sticky bottom-0 z-10 -mx-1 flex flex-wrap items-center justify-end gap-2.5 rounded-xl bg-surface px-5 py-3.5 shadow-foot">
                    <span className="mr-auto text-sm text-muted">
                        <Required /> wajib diisi
                    </span>
                    <Link href="/admin/sellers" className="btn btn-ghost">
                        Batal
                    </Link>
                    <button type="submit" className="btn btn-primary" disabled={blocked || processing}>
                        {processing ? <span className="spin" /> : <Icon name="check" size="sm" />}
                        {processing ? 'Menyimpan…' : 'Simpan & Daftarkan'}
                    </button>
                </div>
            </form>

            <Modal
                open={confirming}
                title="Periksa nomor HP sekali lagi"
                onClose={() => !processing && setConfirming(false)}
                footer={
                    <>
                        <button
                            type="button"
                            className="btn btn-ghost"
                            disabled={processing}
                            onClick={() => setConfirming(false)}
                        >
                            Periksa Lagi
                        </button>
                        <button type="button" className="btn btn-primary" disabled={processing} onClick={send}>
                            {processing ? <span className="spin" /> : <Icon name="check" size="sm" />}
                            Ya, Daftarkan
                        </button>
                    </>
                }
            >
                <p className="m-0 text-sm text-muted">
                    Pedagang masuk ke aplikasi dengan nomor ini. Nomor yang salah membuat kode masuk terkirim ke orang
                    lain.
                </p>
                <div className="rounded-lg bg-surface-2 px-5 py-[18px] text-center">
                    <div className="text-sm font-bold text-muted">Nomor HP pedagang</div>
                    <div className="mt-1.5 text-hero font-extrabold tracking-[1.5px] tabular-nums">
                        {phoneDisplay || '—'}
                    </div>
                </div>
                <dl className="dl">
                    <dt>Pemilik</dt>
                    <dd>{data.owner_name || '—'}</dd>
                    <dt>Nama usaha</dt>
                    <dd>{data.business_name || '—'}</dd>
                    <dt>Foto KTP</dt>
                    <dd>{data.ktp_photo ? 'Diunggah' : 'Tidak diunggah (opsional)'}</dd>
                </dl>
            </Modal>
        </AdminLayout>
    );
}

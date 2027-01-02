import { router, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

import FieldError from '@/components/FieldError';
import Icon, { type IconName } from '@/components/Icon';
import ChangeLog from '@/components/lapak/ChangeLog';
import ConfirmDialog from '@/components/lapak/ConfirmDialog';
import { LapakTitle, lapakCrumbs, NotListedBanner, SellerTabs } from '@/components/lapak/LapakHead';
import { CONFLICT_MESSAGE } from '@/components/lapak/ProductPanel';
import Switch from '@/components/Switch';
import AdminLayout from '@/layouts/AdminLayout';
import { dateTime, rupiah, zoneOptions } from '@/lib/format';
import { compressPhoto } from '@/lib/image';
import { photoProblem, priceInput, priceValue } from '@/lib/lapak';
import { showToast } from '@/lib/toast';
import type { CategoryOption, Iana, SellerType } from '@/types';
import type { ChangeLogEntry, LapakHeader, NotifyState, StallSettings } from '@/types/lapak';

interface Props {
    seller: LapakHeader;
    settings: StallSettings;
    categories: CategoryOption[];
    change_log: ChangeLogEntry[];
    notification: NotifyState;
}

interface Fields {
    business_name: string;
    owner_name: string;
    category_id: string;
    seller_type: SellerType;
    delivery_enabled: boolean;
    delivery_fee: string;
    delivery_radius_km: string;
    show_contact: boolean;
    timezone: Iana;
    timezone_source: 'OTOMATIS' | 'ADMIN';
}

const types: { value: SellerType; label: string; icon: IconName }[] = [
    { value: 'KELILING', label: 'Keliling', icon: 'gerobak' },
    { value: 'MANGKAL', label: 'Mangkal', icon: 'pin-lapak' },
    { value: 'KEDUANYA', label: 'Keliling & Mangkal', icon: 'keduanya' },
];

const decimal = (value: number) => String(value).replace('.', ',');

function fieldsOf(settings: StallSettings): Fields {
    return {
        business_name: settings.business_name,
        owner_name: settings.owner_name ?? '',
        category_id: String(settings.category.id),
        seller_type: settings.seller_type,
        delivery_enabled: settings.delivery_enabled,
        delivery_fee: priceInput(String(settings.delivery_fee)),
        delivery_radius_km: settings.delivery_radius_km === null ? '' : decimal(settings.delivery_radius_km),
        show_contact: settings.show_contact,
        timezone: settings.timezone,
        timezone_source: settings.timezone_source,
    };
}

export default function SellersSettings({ seller, settings, categories, change_log, notification }: Props) {
    const base = `/admin/sellers/${seller.id}`;
    const zone = seller.zone;
    const form = useForm<Fields>(fieldsOf(settings));
    const { data, setData, processing } = form;
    const errors = form.errors as Record<string, string | undefined>;

    const [photo, setPhoto] = useState<File | null>(null);
    const [preview, setPreview] = useState<string | null>(null);
    const [photoError, setPhotoError] = useState<string | null>(null);
    const [photoBroken, setPhotoBroken] = useState(false);
    const [leaving, setLeaving] = useState<string | null>(null);
    const photoRef = useRef<HTMLInputElement>(null);
    const bypass = useRef(false);

    // Fresh props after a save or "Muat data terbaru" become the new baseline. Set data explicitly:
    // `reset()` would read the defaults of this render (the pre-save values) and undo the save (BUG-010).
    useEffect(() => {
        const fresh = fieldsOf(settings);
        form.setDefaults(fresh);
        form.setData(fresh);
        setPhoto(null);
        setPreview(null);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [settings.updated_at]);

    useEffect(
        () => () => {
            if (preview) URL.revokeObjectURL(preview);
        },
        [preview],
    );

    const changed = (Object.keys(data) as (keyof Fields)[]).filter((key) => data[key] !== fieldsOf(settings)[key]);
    const changeCount = changed.length + (photo ? 1 : 0);
    const dirty = changeCount > 0;
    const conflict = Boolean(errors.updated_at);
    const invalid = Object.keys(errors).filter((key) => key !== 'updated_at');

    // "Tinggalkan tanpa menyimpan?" for Inertia visits and for closing the tab.
    useEffect(() => {
        if (!dirty) return;
        const offBefore = router.on('before', (event) => {
            const visit = event.detail.visit;
            if (bypass.current || visit.method !== 'get') return;
            if (visit.url.pathname === window.location.pathname) return;
            event.preventDefault();
            setLeaving(visit.url.href);
            return false;
        });
        const onUnload = (event: BeforeUnloadEvent) => {
            event.preventDefault();
        };
        window.addEventListener('beforeunload', onUnload);
        return () => {
            offBefore();
            window.removeEventListener('beforeunload', onUnload);
        };
    }, [dirty]);

    const categoryInactive = !settings.category.is_active && data.category_id === String(settings.category.id);
    const radiusDefault = decimal(settings.delivery_radius_default_km);

    const choosePhoto = async (file: File | undefined) => {
        if (!file) return;
        const problem = photoProblem(file);
        if (problem) {
            setPhotoError(problem);
            return;
        }
        setPhotoError(null);
        const small = await compressPhoto(file);
        setPhoto(small);
        setPreview(URL.createObjectURL(small));
    };

    const submit = (event?: FormEvent) => {
        event?.preventDefault();
        if (!dirty || conflict) return;
        form.transform((fields) => {
            const out: Record<string, unknown> = {
                _method: 'patch',
                ...fields,
                delivery_fee: String(priceValue(fields.delivery_fee) ?? 0),
                updated_at: settings.updated_at,
            };
            if (fields.delivery_radius_km.trim() === '') {
                delete out.delivery_radius_km;
            } else {
                out.delivery_radius_km = fields.delivery_radius_km.replace(',', '.');
            }
            if (photo) out.stall_photo = photo;
            return out as unknown as Fields;
        });
        form.post(`${base}/settings`, {
            forceFormData: true,
            preserveScroll: true,
            preserveState: true,
            onError: (bag) => {
                const first = [
                    'business_name',
                    'owner_name',
                    'category_id',
                    'seller_type',
                    'delivery_fee',
                    'delivery_radius_km',
                ].find((key) => bag[key]);
                if (first) document.getElementById(`set-${first}`)?.focus();
                else window.scrollTo({ top: 0, behavior: 'smooth' });
            },
            onNetworkError: () =>
                showToast({ kind: 'error', message: 'Belum tersimpan. Periksa koneksi lalu coba lagi.' }),
        });
    };

    const cancelChanges = () => {
        form.reset();
        form.clearErrors();
        setPhoto(null);
        setPreview(null);
        setPhotoError(null);
    };

    const reloadLatest = () => {
        router.reload({
            only: ['settings', 'seller', 'change_log', 'notification'],
            onSuccess: () => {
                form.clearErrors();
                setPhoto(null);
                setPreview(null);
            },
        });
    };

    const aria = (key: string) =>
        errors[key] ? { 'aria-invalid': true as const, 'aria-describedby': `set-${key}-err` } : {};

    const photoSource = settings.stall_photo.changed
        ? `Diganti ${settings.stall_photo.changed.by ?? 'Admin'} · ${dateTime(settings.stall_photo.changed.at, zone.iana)} ${zone.label}`
        : 'Foto dari pendaftaran atau dari HP pedagang';

    return (
        <AdminLayout crumbs={lapakCrumbs(seller, 'pengaturan')}>
            <LapakTitle seller={seller} sub={settings.owner_name ? `Pemilik: ${settings.owner_name}` : undefined} />
            <SellerTabs seller={seller} current="pengaturan" settingsDirty={dirty} />
            <NotListedBanner seller={seller} />

            {conflict && (
                <div className="banner danger mb-4" role="alert">
                    <Icon name="alert" />
                    <div className="min-w-0 flex-1">
                        <b>{CONFLICT_MESSAGE}</b>
                        Pengaturan lapak baru saja diubah pedagang atau Admin lain. Perubahan Anda belum disimpan.
                    </div>
                    <button type="button" className="btn btn-ghost btn-sm self-center" onClick={reloadLatest}>
                        <Icon name="refresh" size="sm" />
                        Muat data terbaru
                    </button>
                </div>
            )}
            {invalid.length > 0 && !conflict && (
                <div className="banner danger mb-4" role="alert">
                    <Icon name="alert" />
                    <div>
                        <b>Periksa {invalid.length} isian yang ditandai merah</b>
                        Perubahan belum disimpan.
                    </div>
                </div>
            )}
            {seller.selling && (
                <div className="banner info mb-4" role="status">
                    <Icon name="gerobak" />
                    <div>
                        <b>Pedagang sedang berjualan ({seller.selling.mode_label})</b>
                        Mematikan "Melayani antar" langsung mematikan "Bisa antar sekarang" di HP pedagang. Perubahan
                        lain berlaku seketika.
                    </div>
                </div>
            )}

            <form onSubmit={submit} className="flex flex-col gap-4" noValidate>
                <section className="card">
                    <div className="mb-3.5 flex flex-wrap items-start justify-between gap-3">
                        <div>
                            <h2 className="card-title">Identitas lapak</h2>
                            <div className="card-sub">
                                Hanya bisa diubah Admin. Pedagang meminta lewat tombol "Minta ubah lewat Admin" di HP.
                            </div>
                        </div>
                        <span className="tag">
                            <Icon name="lock" size="xs" />
                            Hanya Admin
                        </span>
                    </div>
                    <div className="grid gap-x-5 gap-y-[18px] tablet:grid-cols-2">
                        <div>
                            <label className="field-label" htmlFor="set-business_name">
                                Nama usaha <span className="text-danger">*</span>
                                <span className="cnt">{data.business_name.trim().length}/60</span>
                            </label>
                            <input
                                id="set-business_name"
                                className={`inp ${errors.business_name ? 'err' : ''}`}
                                value={data.business_name}
                                maxLength={60}
                                {...aria('business_name')}
                                onChange={(event) => setData('business_name', event.target.value)}
                            />
                            <FieldError id="set-business_name-err" message={errors.business_name} />
                            {!errors.business_name && <div className="hint">Nama yang dilihat pembeli di peta.</div>}
                        </div>
                        <div>
                            <label className="field-label" htmlFor="set-owner_name">
                                Nama pemilik
                            </label>
                            <input
                                id="set-owner_name"
                                className={`inp ${errors.owner_name ? 'err' : ''}`}
                                value={data.owner_name}
                                maxLength={60}
                                {...aria('owner_name')}
                                onChange={(event) => setData('owner_name', event.target.value)}
                            />
                            <FieldError id="set-owner_name-err" message={errors.owner_name} />
                            {!errors.owner_name && (
                                <div className="hint">Hanya terlihat Admin. Nomor HP diubah di halaman Pengguna.</div>
                            )}
                        </div>
                        <div>
                            <label className="field-label" htmlFor="set-category_id">
                                Kategori <span className="text-danger">*</span>
                            </label>
                            <select
                                id="set-category_id"
                                className={`inp ${errors.category_id || categoryInactive ? 'err' : ''}`}
                                value={data.category_id}
                                {...aria('category_id')}
                                onChange={(event) => setData('category_id', event.target.value)}
                            >
                                {!settings.category.is_active && (
                                    <option value={settings.category.id} disabled>
                                        {settings.category.name} (nonaktif)
                                    </option>
                                )}
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                    </option>
                                ))}
                            </select>
                            <FieldError
                                id="set-category_id-err"
                                message={
                                    errors.category_id ??
                                    (categoryInactive
                                        ? 'Kategori ini sudah tidak aktif. Pilih kategori lain.'
                                        : undefined)
                                }
                            />
                        </div>
                        <div className="tablet:col-span-2">
                            <span className="field-label" id="set-type-label">
                                Tipe <span className="text-danger">*</span>
                            </span>
                            <div
                                className="grid gap-2.5 tablet:grid-cols-3"
                                role="group"
                                aria-labelledby="set-type-label"
                            >
                                {types.map((type) => (
                                    <button
                                        key={type.value}
                                        type="button"
                                        className="rcard"
                                        aria-pressed={data.seller_type === type.value}
                                        onClick={() => setData('seller_type', type.value)}
                                    >
                                        <span className="ic">
                                            <Icon name={type.icon} size="sm" />
                                        </span>
                                        {type.label}
                                    </button>
                                ))}
                            </div>
                            <FieldError message={errors.seller_type} />
                            <div className="hint">
                                Tipe hanya menentukan cara jualan awal. Pedagang tetap bisa berganti Keliling/Mangkal
                                saat berjualan.
                            </div>
                        </div>
                    </div>
                </section>

                <section className="card">
                    <h2 className="card-title">Foto lapak</h2>
                    <div className="card-sub mb-3.5">Boleh diganti pedagang sendiri. Wajib selalu ada.</div>
                    <div className="flex flex-wrap items-center gap-3.5 rounded-md border-[1.5px] border-dashed border-line-strong bg-surface-2 p-3.5">
                        <a
                            href={settings.stall_photo.original_url}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="block h-[72px] w-24 shrink-0 overflow-hidden rounded-sm bg-white"
                            title="Buka foto asli (hanya Admin)"
                        >
                            {photoBroken && !preview ? (
                                <span
                                    className="grid size-full place-items-center text-muted"
                                    title="Foto belum bisa dimuat"
                                >
                                    <Icon name="camera" />
                                    <span className="sr-only">Foto lapak belum bisa dimuat</span>
                                </span>
                            ) : (
                                <img
                                    src={preview ?? settings.stall_photo.thumb_url ?? settings.stall_photo.original_url}
                                    alt="Foto lapak saat ini"
                                    className="size-full object-cover"
                                    onError={() => setPhotoBroken(true)}
                                />
                            )}
                        </a>
                        <div className="min-w-40 flex-1 text-sm">
                            <b className="block">{photo ? 'Foto baru (belum disimpan)' : 'Foto saat ini'}</b>
                            {photo ? photo.name : photoSource}
                        </div>
                        <div className="flex flex-col items-end gap-1">
                            <button
                                type="button"
                                className="btn btn-ghost btn-sm"
                                onClick={() => photoRef.current?.click()}
                            >
                                <Icon name="upload" size="sm" />
                                Ganti Foto
                            </button>
                            {photo && (
                                <button
                                    type="button"
                                    className="btn-link"
                                    onClick={() => {
                                        setPhoto(null);
                                        setPreview(null);
                                    }}
                                >
                                    Pakai foto lama
                                </button>
                            )}
                        </div>
                        <input
                            ref={photoRef}
                            type="file"
                            accept="image/jpeg,image/png,image/webp"
                            className="sr-only"
                            tabIndex={-1}
                            aria-hidden="true"
                            onChange={(event) => {
                                void choosePhoto(event.target.files?.[0]);
                                event.target.value = '';
                            }}
                        />
                    </div>
                    <FieldError message={photoError ?? errors.stall_photo} />
                    <div className="hint flex items-start gap-1.5">
                        <Icon name="eye" size="xs" className="mt-0.5" />
                        <span>
                            Pembeli melihat <b>salinan yang diperkecil</b> dari foto ini di peta dan Detail Lapak. Foto
                            KTP disimpan terpisah dan tidak pernah tampil ke pembeli. Jangan unggah foto KTP atau foto
                            wajah orang lain di sini.
                        </span>
                    </div>
                </section>

                <section className="card">
                    <h2 className="card-title">Antar</h2>
                    <div className="card-sub mb-3">Boleh diubah pedagang sendiri.</div>
                    <Switch
                        checked={data.delivery_enabled}
                        onChange={(value) => setData('delivery_enabled', value)}
                        label="Melayani antar"
                        showLabel
                    />
                    {data.delivery_enabled && (
                        <div className="mt-3 grid gap-x-5 gap-y-[18px] tablet:grid-cols-2">
                            <div>
                                <label className="field-label" htmlFor="set-delivery_fee">
                                    Ongkir per pesanan
                                </label>
                                <div className={`affix ${errors.delivery_fee ? 'err' : ''}`}>
                                    <span>Rp</span>
                                    <input
                                        id="set-delivery_fee"
                                        className="inp"
                                        inputMode="numeric"
                                        value={data.delivery_fee}
                                        placeholder="0"
                                        {...aria('delivery_fee')}
                                        onChange={(event) => setData('delivery_fee', priceInput(event.target.value))}
                                    />
                                </div>
                                <FieldError id="set-delivery_fee-err" message={errors.delivery_fee} />
                                {!errors.delivery_fee && (
                                    <div className="hint">
                                        {rupiah(0)} = gratis ongkir. Tarif tetap, tidak tergantung jarak.
                                    </div>
                                )}
                            </div>
                            <div>
                                <label className="field-label" htmlFor="set-delivery_radius_km">
                                    Radius antar
                                </label>
                                <div className={`affix ${errors.delivery_radius_km ? 'err' : ''}`}>
                                    <input
                                        id="set-delivery_radius_km"
                                        className="inp"
                                        inputMode="decimal"
                                        value={data.delivery_radius_km}
                                        placeholder={radiusDefault}
                                        {...aria('delivery_radius_km')}
                                        onChange={(event) =>
                                            setData(
                                                'delivery_radius_km',
                                                event.target.value.replace(/[^\d.,]/g, '').slice(0, 4),
                                            )
                                        }
                                    />
                                    <span>km</span>
                                </div>
                                <FieldError id="set-delivery_radius_km-err" message={errors.delivery_radius_km} />
                                {!errors.delivery_radius_km && (
                                    <div className="hint">Kosong = bawaan sistem ({radiusDefault} km).</div>
                                )}
                            </div>
                        </div>
                    )}
                </section>

                <section className="card">
                    <h2 className="card-title">Kontak</h2>
                    <div className="card-sub mb-3">Boleh diubah pedagang sendiri.</div>
                    <Switch
                        checked={data.show_contact}
                        onChange={(value) => setData('show_contact', value)}
                        label="Tampilkan tombol telepon & WhatsApp di halaman lapak"
                        showLabel
                    />
                    <div className="hint">
                        Pembeli yang sudah masuk bisa menelepon / WA pedagang dari halaman lapak. Nomor tidak pernah
                        ditampilkan sebagai teks.
                    </div>
                </section>

                <section className="card">
                    <div className="mb-3.5 flex flex-wrap items-start justify-between gap-3">
                        <div>
                            <h2 className="card-title" id="set-zone-label">
                                Zona waktu
                            </h2>
                            <div className="card-sub">Jadwal tempat dibaca dalam zona ini.</div>
                        </div>
                        <span className="tag">
                            {data.timezone_source === 'ADMIN' ? 'Diatur Admin' : 'Otomatis dari posisi'}
                        </span>
                    </div>
                    <div className="seg2" role="group" aria-labelledby="set-zone-label">
                        {zoneOptions.map((option) => (
                            <button
                                key={option.value}
                                type="button"
                                title={option.hint}
                                aria-pressed={data.timezone === option.value}
                                onClick={() => {
                                    setData((current) => ({
                                        ...current,
                                        timezone: option.value,
                                        timezone_source: 'ADMIN',
                                    }));
                                }}
                            >
                                {option.label}
                            </button>
                        ))}
                    </div>
                    <FieldError message={errors.timezone ?? errors.timezone_source} />
                    <div className="hint">
                        {data.timezone_source === 'ADMIN'
                            ? 'Memilih manual mengunci zona ("diatur Admin"): tidak berubah otomatis walau pedagang berjualan di provinsi lain. '
                            : 'Zona dihitung otomatis dari posisi saat pedagang Mulai Jualan. Memilih manual akan menguncinya. '}
                        {data.timezone_source === 'ADMIN' && (
                            <button
                                type="button"
                                className="btn-link min-h-0 px-0"
                                onClick={() => setData('timezone_source', 'OTOMATIS')}
                            >
                                Kembalikan ke otomatis
                            </button>
                        )}
                    </div>
                </section>

                <div className="sticky bottom-0 z-10 flex flex-wrap items-center justify-end gap-2.5 rounded-xl bg-surface px-5 py-3.5 shadow-foot">
                    <span className="mr-auto text-sm text-muted" role="status">
                        {invalid.length > 0 ? (
                            <b className="text-warning">{invalid.length} isian perlu diperbaiki</b>
                        ) : dirty ? (
                            <b className="text-warning">{changeCount} perubahan belum disimpan</b>
                        ) : (
                            'Semua perubahan tersimpan.'
                        )}
                    </span>
                    {dirty && (
                        <button type="button" className="btn btn-ghost" onClick={cancelChanges}>
                            Batalkan Perubahan
                        </button>
                    )}
                    <button type="submit" className="btn btn-primary" disabled={!dirty || processing || conflict}>
                        {processing ? <span className="spin" /> : <Icon name="check" size="sm" />}
                        Simpan Perubahan
                    </button>
                </div>
            </form>

            <ChangeLog
                title="Riwayat perubahan pengaturan"
                entries={change_log}
                zone={zone}
                notification={notification}
                auditHref={`${base}#jejak-audit`}
            />

            <ConfirmDialog
                open={leaving !== null}
                title="Tinggalkan tanpa menyimpan?"
                confirmLabel="Tinggalkan"
                cancelLabel="Tetap di sini"
                onClose={() => setLeaving(null)}
                onConfirm={() => {
                    const url = leaving;
                    setLeaving(null);
                    if (!url) return;
                    bypass.current = true;
                    router.visit(url, { onFinish: () => (bypass.current = false) });
                }}
            >
                {changeCount} perubahan di Pengaturan lapak belum disimpan dan akan hilang.
            </ConfirmDialog>
        </AdminLayout>
    );
}

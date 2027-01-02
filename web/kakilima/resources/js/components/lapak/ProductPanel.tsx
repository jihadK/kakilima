import { useForm } from '@inertiajs/react';
import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import ConfirmDialog from '@/components/lapak/ConfirmDialog';
import Drawer from '@/components/lapak/Drawer';
import Switch from '@/components/Switch';
import { dateTime } from '@/lib/format';
import { compressPhoto } from '@/lib/image';
import { photoProblem, priceInput, priceSuggestion, UNIT_SUGGESTIONS } from '@/lib/lapak';
import { showToast } from '@/lib/toast';
import type { Zone } from '@/types';
import type { LapakHeader, Product, ProductPhoto } from '@/types/lapak';

export const CONFLICT_MESSAGE = 'Data sudah diubah orang lain, muat ulang';

interface NewPhoto {
    key: string;
    file: File | null;
    preview: string | null;
    error: string | null;
}

interface Fields {
    _method?: 'patch';
    name: string;
    price: string;
    is_available: boolean;
    unit: string;
    description: string;
    track_stock: boolean;
    stock_qty: string;
    updated_at?: string;
}

interface Props {
    open: boolean;
    seller: LapakHeader;
    product: Product | null;
    prefill?: { name: string; price: string };
    total: number;
    maxProducts: number;
    maxPhotos: number;
    names: string[];
    zone: Zone;
    onClose: () => void;
    onDelete: (product: Product) => void;
    onReload: () => void;
    onSavedNew: (created: { id: number; name: string } | undefined, total: number) => void;
}

const FIELD_ORDER = ['name', 'price', 'unit', 'description', 'stock_qty'] as const;

const sameOrder = (a: number[], b: number[]) => a.join(',') === b.join(',');

/** Panel Tambah / Ubah dagangan (isian = H23). */
export default function ProductPanel({
    open,
    seller,
    product,
    prefill,
    total,
    maxProducts,
    maxPhotos,
    names,
    zone,
    onClose,
    onDelete,
    onReload,
    onSavedNew,
}: Props) {
    const nameRef = useRef<HTMLInputElement>(null);
    const fileRef = useRef<HTMLInputElement>(null);
    const uid = useId();
    const initial: Fields = product
        ? {
              _method: 'patch',
              name: product.name,
              price: priceInput(String(product.price)),
              is_available: product.is_available,
              unit: product.unit ?? '',
              description: product.description ?? '',
              track_stock: product.track_stock,
              stock_qty: product.stock_qty === null ? '' : String(product.stock_qty),
              updated_at: product.updated_at,
          }
        : {
              name: prefill?.name ?? '',
              price: prefill?.price ?? '',
              is_available: true,
              unit: '',
              description: '',
              track_stock: false,
              stock_qty: '',
          };
    const form = useForm<Fields>(initial);
    const { data, setData, errors, processing } = form;
    const fieldError = (key: string) => (errors as Record<string, string | undefined>)[key];

    const [kept, setKept] = useState<ProductPhoto[]>(product?.photos ?? []);
    const [added, setAdded] = useState<NewPhoto[]>([]);
    const [dragPhoto, setDragPhoto] = useState<number | null>(null);
    const [confirmDiscard, setConfirmDiscard] = useState(false);
    const [moreOpen, setMoreOpen] = useState(
        product !== null && Boolean(product.unit || product.description || product.track_stock),
    );
    const previews = useRef<string[]>([]);

    useEffect(
        () => () => {
            for (const url of previews.current) URL.revokeObjectURL(url);
        },
        [],
    );

    const removedIds = useMemo(
        () => (product?.photos ?? []).filter((photo) => !kept.some((k) => k.id === photo.id)).map((p) => p.id),
        [product, kept],
    );
    const orderChanged =
        product !== null &&
        !sameOrder(
            kept.map((p) => p.id),
            product.photos.filter((p) => kept.some((k) => k.id === p.id)).map((p) => p.id),
        );
    const goodNew = added.filter((photo) => photo.file && !photo.error);
    const photoCount = kept.length + goodNew.length;
    const dirty = form.isDirty || removedIds.length > 0 || goodNew.length > 0 || orderChanged;
    const conflict = Boolean(fieldError('updated_at'));

    const typed = data.name.trim().toLowerCase();
    const duplicate =
        typed.length >= 2 && names.includes(typed) && (!product || product.name.trim().toLowerCase() !== typed);
    const suggestion = priceSuggestion(data.price);
    const fieldErrors = Object.keys(errors).filter((key) => key !== 'updated_at');
    const photoError = fieldError('photos') ?? Object.entries(errors).find(([key]) => key.startsWith('photos.'))?.[1];

    const requestClose = () => {
        if (dirty && !processing) {
            setConfirmDiscard(true);
        } else {
            onClose();
        }
    };

    const addFiles = async (files: FileList | File[]) => {
        const room = maxPhotos - photoCount;
        const next: NewPhoto[] = [];
        for (const [index, file] of Array.from(files).entries()) {
            const key = `${Date.now()}-${index}-${file.name}`;
            if (index >= room) {
                next.push({ key, file: null, preview: null, error: `Foto paling banyak ${maxPhotos}.` });
                continue;
            }
            const problem = photoProblem(file);
            if (problem) {
                next.push({ key, file: null, preview: null, error: problem });
                continue;
            }
            const small = await compressPhoto(file);
            const preview = URL.createObjectURL(small);
            previews.current.push(preview);
            next.push({ key, file: small, preview, error: null });
        }
        setAdded((current) => [...current.filter((photo) => !photo.error), ...next]);
    };

    const moveKept = (from: number, to: number) => {
        if (to < 0 || to >= kept.length || from === to) return;
        const next = [...kept];
        const [item] = next.splice(from, 1);
        if (item) next.splice(to, 0, item);
        setKept(next);
    };

    const startOver = () => {
        form.setDefaults(initial);
        form.reset();
        form.clearErrors();
        setAdded([]);
        setKept([]);
        window.setTimeout(() => nameRef.current?.focus(), 0);
    };

    const submit = (again: boolean) => {
        if (conflict) return;
        const url = product
            ? `/admin/sellers/${seller.id}/products/${product.id}`
            : `/admin/sellers/${seller.id}/products`;
        form.transform((fields) => {
            const out: Record<string, unknown> = { ...fields, photos: goodNew.map((photo) => photo.file as File) };
            if (!fields.track_stock) delete out.stock_qty;
            if (product) {
                out.remove_photo_ids = removedIds;
                if (orderChanged) out.photo_order = kept.map((photo) => photo.id);
            }
            return out as unknown as Fields;
        });
        form.post(url, {
            forceFormData: true,
            preserveScroll: true,
            preserveState: true,
            onSuccess: (page) => {
                if (page.flash.problem) return;
                if (product) {
                    onClose();
                    return;
                }
                const summary = page.props.summary as { total?: number } | undefined;
                onSavedNew(page.flash.created, summary?.total ?? total + 1);
                if (again) {
                    startOver();
                } else {
                    onClose();
                }
            },
            onError: (bag) => {
                const first = FIELD_ORDER.find((key) => bag[key]);
                if (first === 'unit' || first === 'description' || first === 'stock_qty') setMoreOpen(true);
                if (first) window.setTimeout(() => document.getElementById(`${uid}-${first}`)?.focus(), 0);
            },
            onNetworkError: () => {
                showToast({ kind: 'error', message: 'Belum tersimpan. Periksa koneksi lalu coba lagi.' });
            },
        });
    };

    const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
        if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
            event.preventDefault();
            submit(product === null);
        }
    };

    const aria = (key: string) =>
        fieldError(key) ? { 'aria-invalid': true as const, 'aria-describedby': `${uid}-${key}-err` } : {};

    return (
        <>
            <Drawer
                open={open}
                title={product ? 'Ubah dagangan' : 'Tambah dagangan'}
                sub={
                    product
                        ? `${product.name}${product.updated_by_admin ? ` · terakhir diubah ${product.updated_by_admin.by ?? 'Admin'} ${dateTime(product.updated_by_admin.at, zone.iana)} ${zone.label}` : ''}`
                        : `${seller.business_name} · ${total} dari ${maxProducts}`
                }
                onClose={requestClose}
                initialFocus={nameRef}
                footer={
                    product ? (
                        <>
                            <button type="button" className="btn-link danger mr-auto" onClick={() => onDelete(product)}>
                                Hapus dagangan
                            </button>
                            <button type="button" className="btn btn-ghost" onClick={requestClose}>
                                Batal
                            </button>
                            <button
                                type="button"
                                className="btn btn-primary"
                                disabled={processing || conflict}
                                onClick={() => submit(false)}
                            >
                                {processing ? <span className="spin" /> : <Icon name="check" size="sm" />}
                                Simpan
                            </button>
                        </>
                    ) : (
                        <>
                            <span className="mr-auto text-cap text-muted">
                                <span className="kbd">Ctrl</span> + <span className="kbd">Enter</span> = Simpan &amp;
                                tambah lagi
                            </span>
                            <button type="button" className="btn btn-ghost" onClick={requestClose}>
                                Batal
                            </button>
                            <button
                                type="button"
                                className="btn btn-outline"
                                disabled={processing}
                                onClick={() => submit(false)}
                            >
                                Simpan
                            </button>
                            <button
                                type="button"
                                className="btn btn-primary"
                                disabled={processing}
                                onClick={() => submit(true)}
                            >
                                {processing ? <span className="spin" /> : <Icon name="plus" size="sm" />}
                                Simpan &amp; Tambah Lagi
                            </button>
                        </>
                    )
                }
            >
                <div className="flex flex-col gap-[18px]" onKeyDown={onKeyDown}>
                    {conflict && (
                        <div className="banner danger" role="alert">
                            <Icon name="alert" />
                            <div className="min-w-0 flex-1">
                                <b>{CONFLICT_MESSAGE}</b>
                                Pedagang atau Admin lain baru saja mengubah dagangan ini. Isian Anda belum disimpan.
                            </div>
                            <button type="button" className="btn btn-ghost btn-sm self-center" onClick={onReload}>
                                <Icon name="refresh" size="sm" />
                                Muat data terbaru
                            </button>
                        </div>
                    )}
                    {fieldErrors.length > 0 && !conflict && (
                        <div className="banner danger" role="alert">
                            <Icon name="alert" />
                            <div>
                                <b>
                                    {fieldError('limit') ?? `Periksa ${fieldErrors.length} isian yang ditandai merah`}
                                </b>
                                Dagangan belum disimpan.
                            </div>
                        </div>
                    )}

                    <div>
                        <span className="field-label">
                            Foto <span className="font-medium text-muted">(boleh menyusul · maks. {maxPhotos})</span>
                            <span className="cnt">
                                {photoCount}/{maxPhotos}
                            </span>
                        </span>
                        <div
                            className="grid grid-cols-5 gap-2"
                            onDragOver={(event) => {
                                if (event.dataTransfer.types.includes('Files')) event.preventDefault();
                            }}
                            onDrop={(event) => {
                                if (event.dataTransfer.files.length === 0) return;
                                event.preventDefault();
                                void addFiles(event.dataTransfer.files);
                            }}
                        >
                            {kept.map((photo, index) => (
                                <div
                                    key={photo.id}
                                    className="relative aspect-square overflow-hidden rounded-input bg-surface-2"
                                    draggable
                                    tabIndex={0}
                                    role="group"
                                    aria-label={`Foto ${index + 1}${index === 0 ? ' (utama)' : ''}. Panah kiri/kanan untuk memindah.`}
                                    onDragStart={() => setDragPhoto(index)}
                                    onDragOver={(event) => {
                                        if (dragPhoto !== null) event.preventDefault();
                                    }}
                                    onDrop={(event) => {
                                        if (dragPhoto === null) return;
                                        event.preventDefault();
                                        event.stopPropagation();
                                        moveKept(dragPhoto, index);
                                        setDragPhoto(null);
                                    }}
                                    onKeyDown={(event) => {
                                        if (event.key === 'ArrowLeft') moveKept(index, index - 1);
                                        if (event.key === 'ArrowRight') moveKept(index, index + 1);
                                    }}
                                >
                                    {photo.thumb_url && (
                                        <img src={photo.thumb_url} alt="" className="size-full object-cover" />
                                    )}
                                    {index === 0 && <PhotoMain />}
                                    <RemoveButton
                                        label={`Hapus foto ${index + 1}`}
                                        onClick={() => setKept(kept.filter((k) => k.id !== photo.id))}
                                    />
                                </div>
                            ))}
                            {added.map((photo, index) => (
                                <div
                                    key={photo.key}
                                    className={`relative grid aspect-square place-items-center overflow-hidden rounded-input ${photo.error ? 'border-[1.5px] border-dashed border-danger bg-danger-wash text-danger' : 'bg-surface-2'}`}
                                >
                                    {photo.preview ? (
                                        <img src={photo.preview} alt="" className="size-full object-cover" />
                                    ) : (
                                        <span className="flex flex-col items-center gap-1 text-xs font-extrabold">
                                            <Icon name="alert" />
                                            Gagal
                                        </span>
                                    )}
                                    {kept.length === 0 && index === 0 && !photo.error && <PhotoMain />}
                                    <RemoveButton
                                        label="Buang foto ini"
                                        onClick={() => setAdded(added.filter((a) => a.key !== photo.key))}
                                    />
                                </div>
                            ))}
                            {photoCount < maxPhotos && (
                                <button
                                    type="button"
                                    className="grid aspect-square cursor-pointer place-items-center rounded-input border-[1.5px] border-dashed border-line-strong bg-surface-2 text-xs font-extrabold text-muted hover:border-primary hover:text-primary-hover"
                                    onClick={() => fileRef.current?.click()}
                                >
                                    <span className="flex flex-col items-center gap-1">
                                        <Icon name="upload" />
                                        Tambah
                                    </span>
                                </button>
                            )}
                        </div>
                        <input
                            ref={fileRef}
                            type="file"
                            multiple
                            accept="image/jpeg,image/png,image/webp"
                            className="sr-only"
                            tabIndex={-1}
                            aria-hidden="true"
                            onChange={(event) => {
                                if (event.target.files) void addFiles(event.target.files);
                                event.target.value = '';
                            }}
                        />
                        {added
                            .filter((photo) => photo.error)
                            .map((photo) => (
                                <FieldError key={photo.key} message={photo.error ?? undefined} />
                            ))}
                        <FieldError message={photoError} />
                        <div className="hint">
                            Seret beberapa foto sekaligus ke sini. Geser untuk mengurutkan; foto pertama tampil di
                            daftar. JPG/PNG/WEBP ≤ 5 MB.
                        </div>
                    </div>

                    <div>
                        <label className="field-label" htmlFor={`${uid}-name`}>
                            Nama dagangan <span className="text-danger">*</span>
                            <span className="cnt">{data.name.trim().length}/60</span>
                        </label>
                        <input
                            ref={nameRef}
                            id={`${uid}-name`}
                            className={`inp ${fieldError('name') ? 'err' : duplicate ? 'warnb' : ''}`}
                            value={data.name}
                            maxLength={60}
                            {...aria('name')}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                        <FieldError id={`${uid}-name-err`} message={fieldError('name')} />
                        {duplicate && !fieldError('name') && (
                            <div className="msg warn">
                                <Icon name="info" size="xs" />
                                Nama ini sudah ada. Tetap boleh disimpan (mis. ukuran berbeda).
                            </div>
                        )}
                    </div>

                    <div>
                        <label className="field-label" htmlFor={`${uid}-price`}>
                            Harga <span className="text-danger">*</span>
                        </label>
                        <div className={`affix ${fieldError('price') ? 'err' : ''}`}>
                            <span>Rp</span>
                            <input
                                id={`${uid}-price`}
                                className="inp"
                                inputMode="numeric"
                                placeholder="15.000"
                                value={data.price}
                                {...aria('price')}
                                onChange={(event) => {
                                    setData('price', priceInput(event.target.value));
                                    form.clearErrors('price');
                                }}
                            />
                        </div>
                        <FieldError id={`${uid}-price-err`} message={fieldError('price')} />
                        {suggestion !== null && (
                            <button
                                type="button"
                                className="sugg"
                                onClick={() => {
                                    setData('price', priceInput(String(suggestion)));
                                    form.clearErrors('price');
                                    document.getElementById(`${uid}-price`)?.focus();
                                }}
                            >
                                Maksud Anda Rp{priceInput(String(suggestion))}?
                            </button>
                        )}
                        {product && <div className="hint">Harga baru hanya berlaku untuk pesanan berikutnya.</div>}
                    </div>

                    <div>
                        <Switch
                            checked={data.is_available}
                            onChange={(value) => setData('is_available', value)}
                            label={data.is_available ? 'Tersedia' : 'Habis'}
                            showLabel
                        />
                    </div>

                    <details
                        className="rounded-md border-[1.5px] border-line"
                        open={moreOpen}
                        onToggle={(event) => setMoreOpen(event.currentTarget.open)}
                    >
                        <summary className="flex min-h-12 cursor-pointer list-none items-center gap-2 px-3.5 text-sm font-extrabold [&::-webkit-details-marker]:hidden">
                            <Icon
                                name="chev-right"
                                size="sm"
                                className={`text-muted transition-transform ${moreOpen ? 'rotate-90' : ''}`}
                            />
                            Isian lain
                            <small className="font-semibold text-muted">
                                {product
                                    ? '(boleh dikosongkan)'
                                    : '(satuan, keterangan, hitung stok — boleh dikosongkan)'}
                            </small>
                        </summary>
                        <div className="flex flex-col gap-4 px-3.5 pt-1 pb-4">
                            <div>
                                <label className="field-label" htmlFor={`${uid}-unit`}>
                                    Satuan
                                </label>
                                <input
                                    id={`${uid}-unit`}
                                    className={`inp ${fieldError('unit') ? 'err' : ''}`}
                                    value={data.unit}
                                    maxLength={20}
                                    {...aria('unit')}
                                    onChange={(event) => setData('unit', event.target.value)}
                                />
                                <div className="mt-2 flex flex-wrap gap-1.5">
                                    {UNIT_SUGGESTIONS.map((unit) => (
                                        <button
                                            key={unit}
                                            type="button"
                                            className="uchip"
                                            aria-pressed={data.unit === unit}
                                            onClick={() => setData('unit', data.unit === unit ? '' : unit)}
                                        >
                                            {unit}
                                        </button>
                                    ))}
                                </div>
                                <FieldError id={`${uid}-unit-err`} message={fieldError('unit')} />
                            </div>
                            <div>
                                <label className="field-label" htmlFor={`${uid}-description`}>
                                    Keterangan <span className="cnt">{data.description.length}/300</span>
                                </label>
                                <textarea
                                    id={`${uid}-description`}
                                    className={`inp ${fieldError('description') ? 'err' : ''}`}
                                    value={data.description}
                                    maxLength={300}
                                    {...aria('description')}
                                    onChange={(event) => setData('description', event.target.value)}
                                />
                                <FieldError id={`${uid}-description-err`} message={fieldError('description')} />
                            </div>
                            <div>
                                <Switch
                                    checked={data.track_stock}
                                    onChange={(value) => setData('track_stock', value)}
                                    label="Hitung stok"
                                    showLabel
                                />
                                <div className="hint">
                                    Mati = cukup geser Tersedia/Habis. Bila nyala, stok 0 membuat dagangan otomatis
                                    Habis. Angka stok tidak terlihat pembeli.
                                </div>
                                {data.track_stock && (
                                    <div className="mt-3 max-w-[200px]">
                                        <label className="field-label" htmlFor={`${uid}-stock_qty`}>
                                            Jumlah stok <span className="text-danger">*</span>
                                        </label>
                                        <input
                                            id={`${uid}-stock_qty`}
                                            className={`inp ${fieldError('stock_qty') ? 'err' : ''}`}
                                            inputMode="numeric"
                                            value={data.stock_qty}
                                            {...aria('stock_qty')}
                                            onChange={(event) =>
                                                setData('stock_qty', event.target.value.replace(/\D/g, '').slice(0, 4))
                                            }
                                        />
                                    </div>
                                )}
                                <FieldError id={`${uid}-stock_qty-err`} message={fieldError('stock_qty')} />
                            </div>
                        </div>
                    </details>
                </div>
            </Drawer>
            <ConfirmDialog
                open={confirmDiscard}
                title="Buang perubahan?"
                confirmLabel="Buang"
                cancelLabel="Lanjut mengisi"
                onClose={() => setConfirmDiscard(false)}
                onConfirm={() => {
                    setConfirmDiscard(false);
                    onClose();
                }}
            >
                Isian yang belum disimpan akan hilang.
            </ConfirmDialog>
        </>
    );
}

function PhotoMain() {
    return (
        <span className="absolute top-1 left-1 rounded-[6px] bg-white px-1.5 py-[3px] text-[10.5px] leading-none font-extrabold">
            Utama
        </span>
    );
}

function RemoveButton({ label, onClick }: { label: string; onClick: () => void }) {
    return (
        <button
            type="button"
            className="absolute top-1 right-1 grid size-6 cursor-pointer place-items-center rounded-full border-0 bg-ink/70 p-0 text-white"
            aria-label={label}
            onClick={onClick}
        >
            <Icon name="x" size="xs" />
        </button>
    );
}

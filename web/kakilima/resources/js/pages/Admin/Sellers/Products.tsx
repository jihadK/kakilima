import { router, useForm } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState, type DragEvent, type FormEvent, type KeyboardEvent } from 'react';

import EmptyState from '@/components/EmptyState';
import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import ChangeLog from '@/components/lapak/ChangeLog';
import ConfirmDialog from '@/components/lapak/ConfirmDialog';
import { LapakTitle, lapakCrumbs, NotListedBanner, SellerTabs, SellingChip } from '@/components/lapak/LapakHead';
import ProductPanel from '@/components/lapak/ProductPanel';
import Modal from '@/components/Modal';
import SearchInput from '@/components/SearchInput';
import Switch from '@/components/Switch';
import AdminLayout from '@/layouts/AdminLayout';
import { dateTime, rupiah } from '@/lib/format';
import { compressPhoto } from '@/lib/image';
import { photoProblem, priceInput, priceSuggestion } from '@/lib/lapak';
import { showToast } from '@/lib/toast';
import type { Reason } from '@/types';
import type { ChangeLogEntry, LapakHeader, NotifyState, Product, ProductSummary } from '@/types/lapak';

interface Props {
    seller: LapakHeader;
    products: Product[];
    summary: ProductSummary;
    limits: { max_products: number; max_photos: number };
    hide_reasons: Reason[];
    change_log: ChangeLogEntry[];
    notification: NotifyState;
}

type Filter = 'semua' | 'tersedia' | 'habis' | 'sembunyi' | 'tanpa_foto';

const NEW_ROW_MS = 4000;

export default function SellersProducts({
    seller,
    products,
    summary,
    limits,
    hide_reasons,
    change_log,
    notification,
}: Props) {
    const base = `/admin/sellers/${seller.id}`;
    const zone = seller.zone;
    const atLimit = products.length >= limits.max_products;

    /* ---------- Local state ---------- */
    const [filter, setFilter] = useState<Filter>('semua');
    const [q, setQ] = useState('');
    const [order, setOrder] = useState<number[]>(() => products.map((p) => p.id));
    const [availability, setAvailability] = useState<Record<number, boolean>>({});
    const [newId, setNewId] = useState<number | null>(null);
    const [panel, setPanel] = useState<{
        product: Product | null;
        prefill?: { name: string; price: string };
        seq: number;
    } | null>(null);
    const [hiding, setHiding] = useState<Product | null>(null);
    const [deleting, setDeleting] = useState<Product | null>(null);
    const [busyDelete, setBusyDelete] = useState(false);
    const [uploading, setUploading] = useState<number | null>(null);
    const [dropRow, setDropRow] = useState<number | null>(null);
    const [dragId, setDragId] = useState<number | null>(null);
    const [pendingOrder, setPendingOrder] = useState(false);
    const [live, setLive] = useState('');
    const fileInputs = useRef<Record<number, HTMLInputElement | null>>({});
    const seq = useRef(0);

    useEffect(() => {
        setOrder(products.map((p) => p.id));
        setPendingOrder(false);
        setAvailability({});
    }, [products]);

    useEffect(() => {
        if (newId === null) return;
        const timer = window.setTimeout(() => setNewId(null), NEW_ROW_MS);
        return () => window.clearTimeout(timer);
    }, [newId]);

    const byId = useMemo(() => new Map(products.map((p) => [p.id, p])), [products]);
    const ordered = order.map((id) => byId.get(id)).filter((p): p is Product => p !== undefined);
    const available = (p: Product) => availability[p.id] ?? p.is_available;
    const names = useMemo(() => products.map((p) => p.name.trim().toLowerCase()), [products]);

    const counts = {
        semua: products.length,
        tersedia: products.filter((p) => !p.hidden_by_admin && available(p)).length,
        habis: products.filter((p) => !p.hidden_by_admin && !available(p)).length,
        sembunyi: products.filter((p) => p.hidden_by_admin).length,
        tanpa_foto: products.filter((p) => p.photos.length === 0).length,
    };
    const matches = (p: Product) => {
        if (q.trim() && !p.name.toLowerCase().includes(q.trim().toLowerCase())) return false;
        if (filter === 'tersedia') return !p.hidden_by_admin && available(p);
        if (filter === 'habis') return !p.hidden_by_admin && !available(p);
        if (filter === 'sembunyi') return p.hidden_by_admin !== null;
        if (filter === 'tanpa_foto') return p.photos.length === 0;
        return true;
    };
    const rows = ordered.filter(matches);
    const canReorder = filter === 'semua' && q.trim() === '';

    /* ---------- Tambah cepat ---------- */
    const quick = useForm({ name: '', price: '', unit: '' });
    const quickName = useRef<HTMLInputElement>(null);
    const quickDuplicate = quick.data.name.trim().length >= 2 && names.includes(quick.data.name.trim().toLowerCase());
    const quickSuggestion = priceSuggestion(quick.data.price);

    useEffect(() => {
        const wantsFocus = new URLSearchParams(window.location.search).get('fokus') === 'tambah';
        if ((wantsFocus || products.length === 0) && !atLimit) quickName.current?.focus();
        // Only on arrival (W04 "Isi dagangan").
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const undoCreate = (id: number) => {
        router.delete(`${base}/products/${id}`, { preserveScroll: true, preserveState: true });
    };

    const announceCreated = (created: { id: number; name: string } | undefined, total: number) => {
        if (!created) return;
        setNewId(created.id);
        setFilter('semua');
        setQ('');
        showToast({
            kind: 'success',
            title: `${created.name} ditambahkan.`,
            message: `${total} dari ${limits.max_products}. Ketik dagangan berikutnya.`,
            action: { label: 'Batalkan', run: () => undoCreate(created.id) },
        });
    };

    const submitQuick = (event: FormEvent) => {
        event.preventDefault();
        if (atLimit || quick.processing) return;
        quick.post(`${base}/products`, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: (page) => {
                if (page.flash.problem) return;
                const total = (page.props.summary as ProductSummary | undefined)?.total ?? products.length + 1;
                quick.reset();
                quick.clearErrors();
                announceCreated(page.flash.created, total);
                window.setTimeout(() => quickName.current?.focus(), 0);
            },
            onError: (errors) => {
                const target = errors.name
                    ? 'quick-name'
                    : errors.price
                      ? 'quick-price'
                      : errors.unit
                        ? 'quick-unit'
                        : null;
                if (target) document.getElementById(target)?.focus();
            },
            onNetworkError: () => {
                showToast({ kind: 'error', message: 'Belum tersimpan. Periksa koneksi lalu coba lagi.' });
            },
        });
    };

    const openPanel = (product: Product | null, prefill?: { name: string; price: string }) => {
        seq.current += 1;
        setPanel({ product, prefill, seq: seq.current });
    };

    /* ---------- Tersedia / Habis (optimistik) ---------- */
    const toggleAvailability = (product: Product, next: boolean) => {
        setAvailability((current) => ({ ...current, [product.id]: next }));
        const revert = () => {
            setAvailability((current) => {
                const copy = { ...current };
                delete copy[product.id];
                return copy;
            });
        };
        router.patch(
            `${base}/products/${product.id}/availability`,
            { is_available: next },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: (page) => {
                    const problem = page.flash.problem;
                    if (!problem) return;
                    revert();
                    // The server usually flashes its own toast with the problem; only fill the gap.
                    if (!page.flash.toast) showToast({ kind: 'error', message: problem.message });
                },
                onError: (errors) => {
                    revert();
                    // A refusal the admin must act on (e.g. "Stok masih 0. Isi jumlah stok dulu.").
                    const message = errors.is_available ?? Object.values(errors).find(Boolean);
                    showToast({ kind: 'error', message: message ?? 'Belum tersimpan. Coba lagi.' });
                },
                onNetworkError: () => {
                    revert();
                    showToast({ kind: 'error', message: 'Belum tersimpan. Periksa koneksi lalu coba lagi.' });
                },
            },
        );
    };

    /* ---------- + Foto dari baris ---------- */
    const uploadPhotos = async (product: Product, files: FileList | File[]) => {
        const list = Array.from(files).slice(0, limits.max_photos);
        const problems = list.map(photoProblem).filter((p): p is string => p !== null);
        if (problems.length > 0) {
            showToast({ kind: 'error', message: problems[0] ?? '' });
            return;
        }
        if (list.length === 0) return;
        setUploading(product.id);
        const photos = await Promise.all(list.map((file) => compressPhoto(file)));
        router.post(
            `${base}/products/${product.id}/photos`,
            { photos },
            {
                forceFormData: true,
                preserveScroll: true,
                preserveState: true,
                onError: (errors) => {
                    const message = errors.photos ?? Object.values(errors)[0] ?? 'Foto belum tersimpan. Coba lagi.';
                    showToast({ kind: 'error', message });
                },
                onNetworkError: () => showToast({ kind: 'error', message: 'Foto belum tersimpan. Coba lagi.' }),
                onFinish: () => setUploading(null),
            },
        );
    };

    /* ---------- Urutan ---------- */
    const move = (id: number, to: number) => {
        setOrder((current) => {
            const from = current.indexOf(id);
            if (from < 0 || to < 0 || to >= current.length || from === to) return current;
            const next = [...current];
            next.splice(from, 1);
            next.splice(to, 0, id);
            return next;
        });
        setPendingOrder(true);
    };

    const saveOrder = () => {
        if (!pendingOrder) return;
        setPendingOrder(false);
        router.put(`${base}/products/order`, { ids: order }, { preserveScroll: true, preserveState: true });
    };

    const handleKeys = (event: KeyboardEvent<HTMLButtonElement>, product: Product) => {
        const index = order.indexOf(product.id);
        if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
            event.preventDefault();
            const to = event.key === 'ArrowUp' ? index - 1 : index + 1;
            if (to < 0 || to >= order.length) return;
            move(product.id, to);
            setLive(`${product.name} dipindah ke urutan ${to + 1} dari ${order.length}.`);
        } else if (event.key === ' ' || event.key === 'Enter') {
            event.preventDefault();
            if (pendingOrder) {
                setLive(`Urutan disimpan. ${product.name} di urutan ${index + 1}.`);
                saveOrder();
            } else {
                setLive(`${product.name} dipilih. Tekan panah atas atau bawah untuk memindah, Spasi untuk melepas.`);
            }
        } else if (event.key === 'Escape' && pendingOrder) {
            setOrder(products.map((p) => p.id));
            setPendingOrder(false);
            setLive('Urutan dibatalkan.');
        }
    };

    const rowDragOver = (event: DragEvent<HTMLTableRowElement>, product: Product) => {
        if (event.dataTransfer.types.includes('Files')) {
            if (product.photos.length === 0) {
                event.preventDefault();
                setDropRow(product.id);
            }
            return;
        }
        if (dragId === null || dragId === product.id) return;
        event.preventDefault();
        move(dragId, order.indexOf(product.id));
    };

    /* ---------- Sembunyikan / tampilkan / hapus ---------- */
    const unhide = (product: Product) => {
        const previous = product.hidden_by_admin;
        router.delete(`${base}/products/${product.id}/visibility`, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: (page) => {
                if (page.flash.problem || !previous) return;
                showToast({
                    kind: 'success',
                    message: `${product.name} tampil lagi ke pembeli.`,
                    action: {
                        label: 'Batalkan',
                        run: () =>
                            router.put(
                                `${base}/products/${product.id}/visibility`,
                                { reason_code: previous.reason_code, note: previous.note ?? '' },
                                { preserveScroll: true, preserveState: true },
                            ),
                    },
                });
            },
        });
    };

    const confirmDelete = () => {
        if (!deleting) return;
        router.delete(`${base}/products/${deleting.id}`, {
            preserveScroll: true,
            preserveState: true,
            onStart: () => setBusyDelete(true),
            onFinish: () => setBusyDelete(false),
            onSuccess: () => {
                setDeleting(null);
                setPanel(null);
            },
        });
    };

    const reloadProducts = () => {
        router.reload({
            only: ['products', 'summary', 'change_log', 'seller'],
            onSuccess: (page) => {
                const fresh = (page.props.products as Product[]).find((p) => p.id === panel?.product?.id) ?? null;
                if (fresh) {
                    seq.current += 1;
                    setPanel({ product: fresh, seq: seq.current });
                } else {
                    setPanel(null);
                    showToast({ kind: 'error', message: 'Dagangan ini sudah dihapus. Daftar dimuat ulang.' });
                }
            },
        });
    };

    const filters: { key: Filter; label: string }[] = [
        { key: 'semua', label: 'Semua' },
        { key: 'tersedia', label: 'Tersedia' },
        { key: 'habis', label: 'Habis' },
        { key: 'sembunyi', label: 'Disembunyikan' },
        { key: 'tanpa_foto', label: 'Belum ada foto' },
    ];

    return (
        <AdminLayout crumbs={lapakCrumbs(seller, 'dagangan')}>
            <LapakTitle
                seller={seller}
                sub={
                    seller.selling ? (
                        <span className="flex flex-wrap items-center gap-2">
                            <SellingChip status={seller.selling.status} label={seller.selling.status_label} size="sm" />
                            Perubahan langsung terlihat pembeli (≤ 15 detik).
                        </span>
                    ) : undefined
                }
            />
            <SellerTabs seller={seller} current="dagangan" counts={{ products: products.length }} />
            <NotListedBanner seller={seller} />

            {atLimit && (
                <div className="banner warn mb-4" role="status">
                    <Icon name="alert" />
                    <div className="min-w-0 flex-1">
                        <b>Dagangan sudah {limits.max_products} (batas)</b>
                        Hapus dagangan yang tidak dijual lagi sebelum menambah yang baru.
                    </div>
                    <button
                        type="button"
                        className="btn btn-ghost btn-sm self-center"
                        onClick={() => setFilter('habis')}
                    >
                        Tampilkan yang Habis
                    </button>
                </div>
            )}

            {/* Tambah cepat */}
            <section className="card mb-4 border-2 border-primary-soft px-[18px] py-4" aria-labelledby="quick-title">
                <div className="mb-3 flex flex-wrap items-center gap-2.5">
                    <h2 id="quick-title" className="card-title">
                        Tambah dagangan
                    </h2>
                    <span className="text-sm text-muted">Cukup nama &amp; harga. Foto boleh menyusul.</span>
                    <button
                        type="button"
                        className="btn-link ml-auto"
                        disabled={atLimit}
                        onClick={() => openPanel(null, { name: quick.data.name, price: quick.data.price })}
                    >
                        Isi lengkap (foto, keterangan, stok)
                    </button>
                </div>
                <form
                    onSubmit={submitQuick}
                    className="grid grid-cols-2 items-start gap-2.5 desk:grid-cols-[minmax(0,2.2fr)_minmax(0,1.2fr)_minmax(0,1fr)_auto]"
                >
                    <div>
                        <label className="mb-1 block text-cap font-bold" htmlFor="quick-name">
                            Nama dagangan <span className="text-danger">*</span>
                        </label>
                        <input
                            ref={quickName}
                            id="quick-name"
                            className={`inp ${quick.errors.name ? 'err' : quickDuplicate ? 'warnb' : ''}`}
                            placeholder={atLimit ? `Batas ${limits.max_products} tercapai` : 'mis. Bakso urat'}
                            value={quick.data.name}
                            maxLength={60}
                            disabled={atLimit}
                            aria-invalid={quick.errors.name ? true : undefined}
                            aria-describedby={quick.errors.name ? 'quick-name-err' : undefined}
                            onChange={(event) => quick.setData('name', event.target.value)}
                        />
                        <FieldError id="quick-name-err" message={quick.errors.name} />
                        {quickDuplicate && !quick.errors.name && (
                            <div className="msg warn">
                                <Icon name="info" size="xs" />
                                Nama ini sudah ada. Tetap boleh disimpan (mis. ukuran berbeda).
                            </div>
                        )}
                    </div>
                    <div>
                        <label className="mb-1 block text-cap font-bold" htmlFor="quick-price">
                            Harga <span className="text-danger">*</span>
                        </label>
                        <div className={`affix ${quick.errors.price ? 'err' : ''} ${atLimit ? 'bg-surface-2' : ''}`}>
                            <span>Rp</span>
                            <input
                                id="quick-price"
                                className="inp"
                                inputMode="numeric"
                                placeholder="15.000"
                                value={quick.data.price}
                                disabled={atLimit}
                                aria-invalid={quick.errors.price ? true : undefined}
                                aria-describedby={quick.errors.price ? 'quick-price-err' : undefined}
                                onChange={(event) => {
                                    quick.setData('price', priceInput(event.target.value));
                                    quick.clearErrors('price');
                                }}
                            />
                        </div>
                        <FieldError id="quick-price-err" message={quick.errors.price} />
                        {quickSuggestion !== null && (
                            <button
                                type="button"
                                className="sugg"
                                onClick={() => {
                                    quick.setData('price', priceInput(String(quickSuggestion)));
                                    quick.clearErrors('price');
                                    document.getElementById('quick-price')?.focus();
                                }}
                            >
                                Maksud Anda Rp{priceInput(String(quickSuggestion))}?
                            </button>
                        )}
                    </div>
                    <div>
                        <label className="mb-1 block text-cap font-bold" htmlFor="quick-unit">
                            Satuan <span className="font-medium text-muted">(boleh kosong)</span>
                        </label>
                        <input
                            id="quick-unit"
                            className={`inp ${quick.errors.unit ? 'err' : ''}`}
                            placeholder="porsi, gelas, biji…"
                            list="satuan-dagangan"
                            value={quick.data.unit}
                            maxLength={20}
                            disabled={atLimit}
                            onChange={(event) => quick.setData('unit', event.target.value)}
                        />
                        <datalist id="satuan-dagangan">
                            {['porsi', 'mangkuk', 'gelas', 'biji', 'bungkus', 'tusuk', 'ikat', 'kg'].map((unit) => (
                                <option key={unit} value={unit} />
                            ))}
                        </datalist>
                        <FieldError message={quick.errors.unit} />
                    </div>
                    <div className="col-span-2 desk:col-span-1 desk:pt-[23px]">
                        <button type="submit" className="btn btn-primary" disabled={atLimit || quick.processing}>
                            {quick.processing ? <span className="spin" /> : <Icon name="plus" size="sm" />}
                            Tambah
                        </button>
                    </div>
                </form>
                {(quick.errors as Record<string, string | undefined>).limit && (
                    <FieldError message={(quick.errors as Record<string, string | undefined>).limit} />
                )}
                <div className="hint">
                    Tekan <span className="kbd">Enter</span> untuk menyimpan, lalu langsung ketik dagangan berikutnya.
                    Dagangan baru masuk paling atas dan langsung <b>Tersedia</b>. {products.length} dari{' '}
                    {limits.max_products}.
                </div>
            </section>

            {products.length === 0 ? (
                <section className="card">
                    <EmptyState
                        title="Belum ada dagangan"
                        action={
                            <button type="button" className="btn btn-ghost btn-sm" onClick={() => openPanel(null)}>
                                Isi lengkap dengan foto
                            </button>
                        }
                    >
                        Ketik nama dan harga di kotak "Tambah dagangan" di atas, lalu tekan Enter. Ulangi untuk dagangan
                        berikutnya. Foto bisa ditambahkan nanti.
                    </EmptyState>
                </section>
            ) : (
                <>
                    <div className="mb-3.5 flex flex-wrap items-center gap-2.5">
                        <SearchInput value={q} onChange={setQ} placeholder="Cari dagangan" />
                        <div className="seg2" role="group" aria-label="Saring dagangan">
                            {filters.map((item) => (
                                <button
                                    key={item.key}
                                    type="button"
                                    aria-pressed={filter === item.key}
                                    onClick={() => setFilter(item.key)}
                                >
                                    {item.label} <span className="n">{counts[item.key]}</span>
                                </button>
                            ))}
                        </div>
                    </div>

                    {rows.length === 0 ? (
                        <section className="card">
                            <EmptyState
                                title={
                                    q.trim() ? `Tidak ada dagangan "${q.trim()}"` : 'Tidak ada dagangan di saringan ini'
                                }
                                action={
                                    <button
                                        type="button"
                                        className="btn btn-ghost btn-sm"
                                        onClick={() => {
                                            setQ('');
                                            setFilter('semua');
                                        }}
                                    >
                                        {q.trim() ? 'Hapus pencarian' : 'Tampilkan semua'}
                                    </button>
                                }
                            >
                                Coba kata lain, atau tambahkan sebagai dagangan baru di atas.
                            </EmptyState>
                        </section>
                    ) : (
                        <section className="card px-2 pt-2 pb-1">
                            <div className="overflow-x-auto">
                                <table className="dtable">
                                    <thead>
                                        <tr>
                                            <th className="w-9 px-2">
                                                <span className="sr-only">Urutan</span>
                                            </th>
                                            <th className="w-[72px] px-2">Foto</th>
                                            <th>Dagangan</th>
                                            <th className="text-right">Harga</th>
                                            <th>Tersedia</th>
                                            <th className="px-2 text-right">Stok</th>
                                            <th className="hidden desk:table-cell">Keterangan</th>
                                            <th className="px-2">
                                                <span className="sr-only">Aksi</span>
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rows.map((product, index) => {
                                            const on = available(product);
                                            const hidden = product.hidden_by_admin;
                                            const autoOut = product.track_stock && product.stock_qty === 0 && !on;
                                            const rowClass = [
                                                !on ? 'row-off' : '',
                                                hidden ? 'row-hidden' : '',
                                                newId === product.id ? 'row-new' : '',
                                                dropRow === product.id ? 'row-drop' : '',
                                            ].join(' ');
                                            const detail = [product.unit, product.description]
                                                .filter(Boolean)
                                                .join(' · ');
                                            const tags = (
                                                <div className="flex flex-wrap gap-1">
                                                    {newId === product.id && (
                                                        <span className="tag ok">
                                                            <Icon name="check" size="xs" />
                                                            Baru ditambah
                                                        </span>
                                                    )}
                                                    {hidden && (
                                                        <span
                                                            className="tag danger wrap"
                                                            title={`Oleh ${hidden.by ?? 'Admin'} · ${dateTime(hidden.at, zone.iana)} ${zone.label}${hidden.note ? ` · catatan: ${hidden.note}` : ''}`}
                                                        >
                                                            <Icon name="eye-off" size="xs" />
                                                            Disembunyikan Admin: {hidden.reason_label}
                                                        </span>
                                                    )}
                                                    {product.photos.length === 0 && (
                                                        <span className="tag warn">Belum ada foto</span>
                                                    )}
                                                    {autoOut && <span className="tag">Habis otomatis: stok 0</span>}
                                                    {product.updated_by_admin && (
                                                        <span
                                                            className="tag info"
                                                            title={`Diubah ${product.updated_by_admin.by ?? 'Admin'} · ${dateTime(product.updated_by_admin.at, zone.iana)} ${zone.label}`}
                                                        >
                                                            Diubah Admin
                                                        </span>
                                                    )}
                                                </div>
                                            );
                                            return (
                                                <tr
                                                    key={product.id}
                                                    className={rowClass}
                                                    onDragOver={(event) => rowDragOver(event, product)}
                                                    onDragLeave={() =>
                                                        setDropRow((id) => (id === product.id ? null : id))
                                                    }
                                                    onDrop={(event) => {
                                                        if (event.dataTransfer.files.length > 0) {
                                                            event.preventDefault();
                                                            setDropRow(null);
                                                            void uploadPhotos(product, event.dataTransfer.files);
                                                        }
                                                    }}
                                                >
                                                    <td className="px-2">
                                                        <button
                                                            type="button"
                                                            className={`grid h-9 w-7 place-items-center rounded-sm border-0 bg-transparent p-0 text-disabled ${canReorder ? 'cursor-grab hover:text-muted' : 'cursor-not-allowed opacity-35'}`}
                                                            draggable={canReorder}
                                                            disabled={!canReorder}
                                                            title={
                                                                canReorder
                                                                    ? 'Geser, atau tekan panah atas/bawah lalu Spasi'
                                                                    : 'Urutan hanya bisa diubah saat saringan "Semua" tanpa kata kunci'
                                                            }
                                                            aria-label={`Urutan ${product.name}: ${index + 1} dari ${rows.length}`}
                                                            onKeyDown={(event) => handleKeys(event, product)}
                                                            onBlur={saveOrder}
                                                            onDragStart={(event) => {
                                                                event.dataTransfer.effectAllowed = 'move';
                                                                event.dataTransfer.setData(
                                                                    'text/plain',
                                                                    String(product.id),
                                                                );
                                                                setDragId(product.id);
                                                            }}
                                                            onDragEnd={() => {
                                                                setDragId(null);
                                                                saveOrder();
                                                            }}
                                                        >
                                                            <Icon name="grip" size="sm" />
                                                        </button>
                                                    </td>
                                                    <td className="px-2">
                                                        <Thumb
                                                            product={product}
                                                            off={!on || hidden !== null}
                                                            uploading={uploading === product.id}
                                                            onPick={() => fileInputs.current[product.id]?.click()}
                                                        />
                                                        <input
                                                            ref={(element) => {
                                                                fileInputs.current[product.id] = element;
                                                            }}
                                                            type="file"
                                                            multiple
                                                            accept="image/jpeg,image/png,image/webp"
                                                            className="sr-only"
                                                            tabIndex={-1}
                                                            aria-hidden="true"
                                                            onChange={(event) => {
                                                                if (event.target.files)
                                                                    void uploadPhotos(product, event.target.files);
                                                                event.target.value = '';
                                                            }}
                                                        />
                                                    </td>
                                                    <td className="min-w-[160px]">
                                                        <span className="pn block leading-[19px] font-extrabold">
                                                            {product.name}
                                                        </span>
                                                        {detail && (
                                                            <span
                                                                className="block max-w-[240px] truncate text-[12.5px] leading-[17px] text-muted"
                                                                title={detail}
                                                            >
                                                                {detail}
                                                            </span>
                                                        )}
                                                        <div className="mt-1 desk:hidden">{tags}</div>
                                                    </td>
                                                    <td className="pr text-right whitespace-nowrap tabular-nums">
                                                        <b>{rupiah(product.price)}</b>
                                                    </td>
                                                    <td className="whitespace-nowrap">
                                                        <span className="inline-block min-w-[104px]">
                                                            <Switch
                                                                checked={on}
                                                                onChange={(next) => toggleAvailability(product, next)}
                                                                label={on ? 'Tersedia' : 'Habis'}
                                                                ariaLabel={`${product.name}: ${on ? 'Tersedia' : 'Habis'}`}
                                                                showLabel
                                                            />
                                                        </span>
                                                    </td>
                                                    <td className="px-2 text-right tabular-nums">
                                                        {product.track_stock ? (
                                                            <b className={product.stock_qty === 0 ? 'text-danger' : ''}>
                                                                {product.stock_qty ?? 0}
                                                            </b>
                                                        ) : (
                                                            <span className="text-muted">—</span>
                                                        )}
                                                    </td>
                                                    <td className="hidden min-w-[150px] desk:table-cell">{tags}</td>
                                                    <td className="px-2">
                                                        <div className="flex flex-col items-end desk:flex-row desk:flex-wrap desk:justify-end desk:gap-x-0.5">
                                                            <button
                                                                type="button"
                                                                className="btn-link"
                                                                onClick={() => openPanel(product)}
                                                            >
                                                                Ubah
                                                            </button>
                                                            {hidden ? (
                                                                <button
                                                                    type="button"
                                                                    className="btn-link"
                                                                    onClick={() => unhide(product)}
                                                                >
                                                                    Tampilkan lagi
                                                                </button>
                                                            ) : (
                                                                <button
                                                                    type="button"
                                                                    className="btn-link text-muted"
                                                                    onClick={() => setHiding(product)}
                                                                >
                                                                    Sembunyikan
                                                                </button>
                                                            )}
                                                            <button
                                                                type="button"
                                                                className="btn-link danger"
                                                                onClick={() => setDeleting(product)}
                                                            >
                                                                Hapus
                                                            </button>
                                                        </div>
                                                    </td>
                                                </tr>
                                            );
                                        })}
                                    </tbody>
                                </table>
                            </div>
                            <div className="hint px-3 pt-1.5 pb-2.5">
                                Geser pegangan <Icon name="grip" size="xs" className="inline align-[-3px]" /> untuk
                                mengubah urutan (atau fokus pegangan lalu tombol panah, Spasi untuk melepas). Pembeli
                                melihat yang Tersedia dulu, lalu urutan ini. Urutan hanya bisa digeser saat saringan
                                "Semua" tanpa kata kunci.
                            </div>
                        </section>
                    )}
                </>
            )}

            <div className="sr-only" aria-live="polite">
                {live}
            </div>

            <ChangeLog
                title="Riwayat perubahan dagangan"
                sub={'Pedagang melihat penanda "Diubah Admin" pada dagangan yang Anda ubah'}
                entries={change_log}
                zone={zone}
                notification={notification}
                auditHref={`${base}#jejak-audit`}
            />

            {panel && (
                <ProductPanel
                    key={`${panel.product?.id ?? 'baru'}-${panel.seq}`}
                    open
                    seller={seller}
                    product={panel.product}
                    prefill={panel.prefill}
                    total={summary.total}
                    maxProducts={limits.max_products}
                    maxPhotos={limits.max_photos}
                    names={names}
                    zone={zone}
                    onClose={() => setPanel(null)}
                    onDelete={(product) => setDeleting(product)}
                    onReload={reloadProducts}
                    onSavedNew={(created, total) => {
                        if (panel.prefill) quick.reset();
                        announceCreated(created, total);
                    }}
                />
            )}

            <HideDialog product={hiding} reasons={hide_reasons} base={base} onClose={() => setHiding(null)} />

            <ConfirmDialog
                open={deleting !== null}
                title={`Hapus "${deleting?.name ?? ''}"?`}
                confirmLabel="Hapus"
                icon="trash"
                busy={busyDelete}
                onClose={() => setDeleting(null)}
                onConfirm={confirmDelete}
            >
                Dagangan hilang dari app pedagang dan pembeli. Riwayat pesanan lama tidak berubah. Pedagang diberi tahu
                lewat notifikasi ringkas.
            </ConfirmDialog>
        </AdminLayout>
    );
}

function Thumb({
    product,
    off,
    uploading,
    onPick,
}: {
    product: Product;
    off: boolean;
    uploading: boolean;
    onPick: () => void;
}) {
    if (uploading) {
        return (
            <span className="fth" aria-label="Mengunggah foto">
                <span className="spin" />
            </span>
        );
    }
    const first = product.photos[0];
    if (!first) {
        return (
            <button type="button" className="fth-add" aria-label={`Tambah foto ${product.name}`} onClick={onPick}>
                + Foto
            </button>
        );
    }
    return (
        <span className={`fth ${off ? 'off' : ''}`}>
            {first.thumb_url ? (
                <img src={first.thumb_url} alt="" className="size-full object-cover" />
            ) : (
                <Icon name="camera" />
            )}
            {product.photos.length > 1 && <span className="pc">{product.photos.length}</span>}
        </span>
    );
}

function HideDialog({
    product,
    reasons,
    base,
    onClose,
}: {
    product: Product | null;
    reasons: Reason[];
    base: string;
    onClose: () => void;
}) {
    const [code, setCode] = useState('');
    const [note, setNote] = useState('');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        setCode('');
        setNote('');
        setErrors({});
    }, [product]);

    const submit = () => {
        if (!product) return;
        const local: Record<string, string> = {};
        if (code === '') local.reason_code = 'Pilih alasan.';
        if (code === 'LAINNYA' && note.trim() === '') local.note = 'Tulis catatan untuk alasan Lainnya.';
        if (Object.keys(local).length > 0) {
            setErrors(local);
            return;
        }
        router.put(
            `${base}/products/${product.id}/visibility`,
            { reason_code: code, note },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                onSuccess: () => onClose(),
                onError: (bag) => setErrors(bag as Record<string, string>),
            },
        );
    };

    return (
        <Modal
            open={product !== null}
            title={`Sembunyikan "${product?.name ?? ''}" dari pembeli?`}
            onClose={onClose}
            footer={
                <>
                    <button type="button" className="btn btn-ghost" onClick={onClose}>
                        Batal
                    </button>
                    <button type="button" className="btn btn-danger" disabled={busy} onClick={submit}>
                        {busy ? <span className="spin" /> : <Icon name="eye-off" size="sm" />}
                        Sembunyikan
                    </button>
                </>
            }
        >
            <p className="m-0 text-sm text-muted">
                Dagangan hilang dari Detail Lapak dan pencarian. Pedagang tetap melihatnya berlabel "Disembunyikan
                Admin" beserta alasan, dan tidak bisa menampilkannya sendiri.
            </p>
            <fieldset className="m-0 flex flex-col gap-1.5 border-0 p-0">
                <legend className="field-label">
                    Alasan <span className="text-danger">*</span>
                </legend>
                {reasons.map((reason) => (
                    <label
                        key={reason.code}
                        className={`flex min-h-10 cursor-pointer items-center gap-2.5 rounded-sm border-[1.5px] px-2.5 text-sm font-semibold ${
                            code === reason.code ? 'border-primary bg-primary-soft' : 'border-line'
                        }`}
                    >
                        <input
                            type="radio"
                            name="hide_reason"
                            value={reason.code}
                            checked={code === reason.code}
                            onChange={() => setCode(reason.code)}
                            className="size-[18px] accent-primary"
                        />
                        {reason.label}
                    </label>
                ))}
                <FieldError message={errors.reason_code} />
            </fieldset>
            <div>
                <label className="field-label" htmlFor="hide-note">
                    Catatan untuk pedagang{' '}
                    <span className="font-medium text-muted">
                        {code === 'LAINNYA' ? '(wajib untuk Lainnya)' : '(opsional, wajib bila Lainnya)'}
                    </span>
                    <span className="cnt">{note.length}/255</span>
                </label>
                <textarea
                    id="hide-note"
                    className={`inp ${errors.note ? 'err' : ''}`}
                    maxLength={255}
                    value={note}
                    aria-invalid={errors.note ? true : undefined}
                    onChange={(event) => setNote(event.target.value)}
                />
                <FieldError message={errors.note} />
                <div className="hint">Tampil di app pedagang bersama tombol WhatsApp Admin.</div>
            </div>
        </Modal>
    );
}

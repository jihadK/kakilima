import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import EmptyState from '@/components/EmptyState';
import Icon from '@/components/Icon';
import { NotifyBanner } from '@/components/lapak/ChangeLog';
import ConfirmDialog from '@/components/lapak/ConfirmDialog';
import { LapakTitle, lapakCrumbs, NotListedBanner, SellerTabs } from '@/components/lapak/LapakHead';
import PointMap from '@/components/lapak/PointMap';
import SpotPanel from '@/components/lapak/SpotPanel';
import Modal from '@/components/Modal';
import AdminLayout from '@/layouts/AdminLayout';
import { dateOnly, dateTime, timeOnly } from '@/lib/format';
import { clock, dayName, isToday, nightLabel } from '@/lib/lapak';
import type { LapakHeader, NotifyState, Spot } from '@/types/lapak';

interface Props {
    seller: LapakHeader;
    spots: Spot[];
    limits: { max_spots: number };
    removal_suggestion: number | null;
    /**
     * Spot the server makes primary when the current primary is deleted (AT2-15, BUG-014);
     * `null` = no other spot. Older servers omit it: the dialog then names nobody.
     */
    primary_successor_id?: number | null;
    /** Page-level variant of `Spot.in_use_since` (only one spot can be in use); either is accepted. */
    in_use_since?: string | null;
    mangkal_radius_m: number;
    notification: NotifyState;
}

export default function SellersSpots({
    seller,
    spots,
    limits,
    removal_suggestion,
    primary_successor_id,
    in_use_since,
    mangkal_radius_m,
    notification,
}: Props) {
    const base = `/admin/sellers/${seller.id}`;
    const zone = seller.zone;
    const full = spots.length >= limits.max_spots;
    const suggestion = spots.find((spot) => spot.id === removal_suggestion) ?? null;
    const flash = usePage().flash;

    const [panel, setPanel] = useState<{ spot: Spot | null; seq: number } | null>(null);
    const [deleting, setDeleting] = useState<Spot | null>(null);
    const [busy, setBusy] = useState(false);
    const [inUseId, setInUseId] = useState<number | null>(null);
    const inUse = spots.find((spot) => spot.id === inUseId) ?? null;
    const [warnings, setWarnings] = useState<string[]>([]);
    const seq = useRef(0);

    useEffect(() => {
        const saved = flash.spot_saved;
        if (saved && saved.warnings.length > 0) setWarnings(saved.warnings.map((w) => w.message));
    }, [flash.spot_saved]);

    const open = (spot: Spot | null) => {
        seq.current += 1;
        setPanel({ spot, seq: seq.current });
    };

    /** "sejak 14.05 WIB" (+ day when not today) for the spot in use now; `null` when the server sent no time. */
    const inUseSince = (spot: Spot) => {
        const since = spot.in_use_since ?? (spot.is_current ? in_use_since : null);
        if (!since) return null;
        const at = `${timeOnly(since, zone.iana)} ${zone.label}`;
        return isToday(since, zone.iana) ? `sejak ${at} hari ini` : `sejak ${dayName(since, zone.iana)} · ${at}`;
    };

    const lastUsed = (spot: Spot) => {
        if (spot.is_current) {
            const since = inUseSince(spot);
            return since ? `Dipakai ${since}` : 'Sedang dipakai sekarang';
        }
        if (!spot.last_used_at) return 'Belum pernah dipakai';
        const at = `${timeOnly(spot.last_used_at, zone.iana)} ${zone.label}`;
        return `Terakhir dipakai ${dayName(spot.last_used_at, zone.iana)} · ${at}`;
    };

    // The successor comes from the server so the dialog and the result always agree (BUG-014).
    const successor = spots.find((spot) => spot.id === primary_successor_id) ?? null;

    const confirmDelete = () => {
        if (!deleting) return;
        const target = deleting;
        router.delete(`${base}/spots/${target.id}`, {
            preserveScroll: true,
            preserveState: true,
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
            onSuccess: (page) => {
                setDeleting(null);
                if (page.flash.problem?.code === 'TEMPAT_SEDANG_DIPAKAI') {
                    setInUseId(target.id);
                } else {
                    setPanel(null);
                }
            },
        });
    };

    const makePrimary = (spot: Spot) => {
        router.put(`${base}/spots/${spot.id}/primary`, {}, { preserveScroll: true, preserveState: true });
    };

    const reload = () => {
        router.reload({
            only: ['spots', 'seller', 'removal_suggestion', 'primary_successor_id', 'in_use_since'],
            onSuccess: (page) => {
                const fresh = (page.props.spots as Spot[]).find((s) => s.id === panel?.spot?.id) ?? null;
                if (fresh) {
                    open(fresh);
                } else {
                    setPanel(null);
                }
            },
        });
    };

    return (
        <AdminLayout crumbs={lapakCrumbs(seller, 'tempat')}>
            <LapakTitle
                seller={seller}
                sub={`Jam mengikuti waktu lapak (${zone.label}).`}
                actions={
                    <button type="button" className="btn btn-primary" disabled={full} onClick={() => open(null)}>
                        <Icon name="plus" size="sm" />
                        Tambah Tempat
                    </button>
                }
            />
            <SellerTabs seller={seller} current="tempat" counts={{ spots: spots.length }} />
            <NotListedBanner seller={seller} />

            {full && (
                <div className="banner warn mb-4" role="status">
                    <Icon name="alert" />
                    <div className="min-w-0 flex-1">
                        <b>Tempat sudah {limits.max_spots} (batas)</b>
                        Hapus tempat yang tidak dipakai lagi sebelum menambah.{' '}
                        {suggestion ? (
                            <>
                                Saran: <b className="inline">{suggestion.name}</b> —{' '}
                                {suggestion.has_schedule ? 'berjadwal' : 'tanpa jadwal'},{' '}
                                {suggestion.last_used_at
                                    ? `terakhir dipakai ${dateOnly(suggestion.last_used_at, zone.iana)}`
                                    : 'belum pernah dipakai'}
                                .
                            </>
                        ) : (
                            'Semua tempat berjadwal. Hapus salah satu bila sudah tidak dipakai.'
                        )}
                    </div>
                    {suggestion && (
                        <button
                            type="button"
                            className="btn btn-ghost btn-sm self-center"
                            onClick={() => setDeleting(suggestion)}
                        >
                            <Icon name="trash" size="sm" />
                            Hapus tempat ini
                        </button>
                    )}
                </div>
            )}

            {warnings.length > 0 && (
                <div className="banner warn mb-4" role="status">
                    <Icon name="info" />
                    <div className="min-w-0 flex-1">
                        <b>Tersimpan, dengan catatan</b>
                        {warnings.map((message) => (
                            <div key={message}>{message}</div>
                        ))}
                    </div>
                    <button
                        type="button"
                        className="btn-icon self-center"
                        aria-label="Tutup catatan"
                        onClick={() => setWarnings([])}
                    >
                        <Icon name="x" size="sm" />
                    </button>
                </div>
            )}

            {spots.length === 0 ? (
                <section className="card">
                    <EmptyState
                        title="Belum ada tempat mangkal"
                        action={
                            <button type="button" className="btn btn-primary btn-sm" onClick={() => open(null)}>
                                <Icon name="plus" size="sm" />
                                Tambah Tempat
                            </button>
                        }
                    >
                        Pedagang keliling boleh tanpa tempat. Tempat juga tercatat otomatis saat pedagang memilih
                        Mangkal di HP-nya.
                    </EmptyState>
                </section>
            ) : (
                <div className="grid items-start gap-4 desk:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
                    <section className="card">
                        <h2 className="card-title">Tempat mangkal</h2>
                        <div className="card-sub mb-3.5">
                            {spots.length} dari {limits.max_spots} · pembeli melihat 5 teratas sebagai "Biasanya di
                            sini"
                        </div>
                        <ol className="m-0 flex list-none flex-col gap-2.5 p-0">
                            {spots.map((spot, index) => (
                                <li
                                    key={spot.id}
                                    className={`flex gap-3.5 rounded-lg border-[1.5px] p-3.5 ${spot.is_current ? 'border-success bg-spot-current' : 'border-transparent bg-surface-2'}`}
                                >
                                    <span className="grid size-8 shrink-0 place-items-center rounded-full bg-secondary text-sm font-extrabold text-white">
                                        {index + 1}
                                    </span>
                                    <div className="min-w-0 flex-1">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <b className="text-lg">{spot.name}</b>
                                            {spot.is_primary && (
                                                <span className="tag brand">
                                                    <Icon name="star" size="xs" />
                                                    Utama
                                                </span>
                                            )}
                                            {spot.is_current && (
                                                <span className="tag ok">
                                                    <Icon name="pin-lapak" size="xs" />
                                                    Sedang dipakai
                                                </span>
                                            )}
                                            {spot.updated_by_admin && (
                                                <span
                                                    className="tag info"
                                                    title={`Diubah ${spot.updated_by_admin.by ?? 'Admin'} · ${dateTime(spot.updated_by_admin.at, zone.iana)} ${zone.label}`}
                                                >
                                                    Diubah Admin
                                                </span>
                                            )}
                                        </div>
                                        <div className="mt-0.5 text-sm text-muted">
                                            {[
                                                spot.source === 'PEDAGANG' ? 'Dibuat pedagang dari HP' : null,
                                                spot.address,
                                                spot.landmark ? `patokan: ${spot.landmark}` : null,
                                                areaText(spot),
                                            ]
                                                .filter(Boolean)
                                                .join(' · ')}
                                        </div>
                                        <div className="mt-2 flex flex-col gap-[3px] text-sm font-bold">
                                            {spot.has_schedule ? (
                                                spot.schedules.map((group) => (
                                                    <span
                                                        key={`${group.days.join()}-${group.start}`}
                                                        className="flex flex-wrap items-center gap-1.5"
                                                    >
                                                        <Icon name="calendar" size="xs" />
                                                        {group.days_label} {group.hours_label}
                                                        {group.crosses_midnight && (
                                                            <span className="night">
                                                                <Icon name="moon" size="xs" />
                                                                {nightLabel(group.days, clock(group.end))}
                                                            </span>
                                                        )}
                                                    </span>
                                                ))
                                            ) : (
                                                <span className="flex items-center gap-1.5 text-muted">
                                                    <Icon name="calendar" size="xs" />
                                                    Jadwal tidak tetap
                                                </span>
                                            )}
                                        </div>
                                        <div className="mt-0.5 text-sm text-muted">{lastUsed(spot)}</div>
                                    </div>
                                    <div className="flex flex-col items-end gap-0.5">
                                        <button type="button" className="btn-link" onClick={() => open(spot)}>
                                            Ubah
                                        </button>
                                        {!spot.is_primary && (
                                            <button
                                                type="button"
                                                className="btn-link"
                                                onClick={() => makePrimary(spot)}
                                            >
                                                Jadikan utama
                                            </button>
                                        )}
                                        <button
                                            type="button"
                                            className="btn-link danger"
                                            onClick={() => setDeleting(spot)}
                                        >
                                            Hapus
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ol>
                    </section>
                    <section className="card">
                        <h2 className="card-title">Peta tempat</h2>
                        <div className="card-sub mb-3.5">Angka = nomor tempat di daftar</div>
                        <PointMap
                            pins={spots.map((spot, index) => ({
                                id: spot.id,
                                lat: spot.lat,
                                lng: spot.lng,
                                kind: 'mangkal',
                                label: String(index + 1),
                                title: `${index + 1}. ${spot.name} — buka`,
                            }))}
                            onPinClick={(id) => {
                                const spot = spots.find((s) => s.id === id);
                                if (spot) open(spot);
                            }}
                            ariaLabel={`Peta ${spots.length} tempat mangkal`}
                        />
                        <div className="hint">
                            Klik pin untuk membuka tempat itu. Peta skematis (tanpa jalan); cek lokasi persis lewat
                            tautan Google Maps di panel tempat.
                        </div>
                    </section>
                </div>
            )}

            <section className="card mt-4">
                <NotifyBanner notification={notification} zone={zone} />
                <p className="m-0 text-sm text-muted">
                    Riwayat perubahan tempat dan jadwal ada di{' '}
                    <Link href={`${base}#jejak-audit`} className="font-bold text-primary-hover">
                        Jejak audit Ringkasan →
                    </Link>
                </p>
            </section>

            {panel && (
                <SpotPanel
                    key={`${panel.spot?.id ?? 'baru'}-${panel.seq}`}
                    seller={seller}
                    spot={panel.spot}
                    spots={spots}
                    radiusM={mangkal_radius_m}
                    maxSpots={limits.max_spots}
                    onClose={() => setPanel(null)}
                    onOpenSpot={(spot) => open(spot)}
                    onDelete={(spot) => setDeleting(spot)}
                    onReload={reload}
                />
            )}

            <ConfirmDialog
                open={deleting !== null}
                title={`Hapus "${deleting?.name ?? ''}"?`}
                confirmLabel="Hapus"
                icon="trash"
                busy={busy}
                onClose={() => setDeleting(null)}
                onConfirm={confirmDelete}
            >
                Jadwalnya ikut terhapus dan tidak tampil lagi ke pembeli.
                {deleting?.is_primary && successor && successor.id !== deleting.id && (
                    <>
                        {' '}
                        <b className="text-ink">{successor.name}</b> menjadi tempat utama.
                    </>
                )}
                {deleting?.is_primary && !successor && primary_successor_id === undefined && spots.length > 1 && (
                    <> Tempat yang paling baru dipakai menjadi tempat utama.</>
                )}
            </ConfirmDialog>

            <Modal
                open={inUse !== null}
                title="Tempat ini sedang dipakai"
                onClose={() => setInUseId(null)}
                footer={
                    <>
                        <button type="button" className="btn btn-ghost" onClick={() => setInUseId(null)}>
                            Tutup
                        </button>
                        <Link href={base} className="btn btn-outline">
                            Lihat sesi di Ringkasan
                        </Link>
                    </>
                }
            >
                <p className="m-0 text-sm text-muted">
                    <b className="text-ink">{inUse?.name}</b> sedang dipakai pedagang untuk mangkal
                    {inUse && inUseSince(inUse) ? ` ${inUseSince(inUse)}` : ''}. Tempat bisa dihapus setelah pedagang
                    pindah, berhenti, atau sesinya dihentikan.
                </p>
            </Modal>
        </AdminLayout>
    );
}

/** Area name, skipped when the address already contains it (seeded addresses often do). */
function areaText(spot: Spot): string | null {
    const area = spot.custom_area_name ?? spot.area_label;
    if (!area) return null;
    return spot.address?.toLowerCase().includes(area.toLowerCase()) ? null : area;
}

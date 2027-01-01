import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import Icon from '@/components/Icon';
import { WhoBadge } from '@/components/lapak/ChangeLog';
import { lapakCrumbs, SellerTabs } from '@/components/lapak/LapakHead';
import SessionCard, { endReasonLabel, endReasons, modeLabel } from '@/components/lapak/SessionCard';
import Modal from '@/components/Modal';
import ReasonDialog from '@/components/ReasonDialog';
import AuditTrail from '@/components/seller/AuditTrail';
import HistoryTimeline from '@/components/seller/HistoryTimeline';
import SellerFacts from '@/components/seller/SellerFacts';
import SellerPhotos from '@/components/seller/SellerPhotos';
import WhatsAppButton from '@/components/seller/WhatsAppButton';
import StatusChip from '@/components/StatusChip';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { channelLabels, timeOnly, zoneLabel } from '@/lib/format';
import { dayName, durationShort } from '@/lib/lapak';
import type { Reason } from '@/types';
import type { CurrentSession, LapakHeader, PastSession, ProductSummary, SpotsSummary } from '@/types/lapak';
import type { AuditEntry, HistoryEntry, SellerDetail } from '@/types/seller';

interface Props {
    seller: SellerDetail;
    history: HistoryEntry[];
    audit: AuditEntry[];
    deactivate_reasons: Reason[];
    lapak: LapakHeader;
    products_summary: ProductSummary;
    spots_summary: SpotsSummary;
    session: CurrentSession | null;
    recent_sessions: PastSession[];
    stall_photo_public_url: string | null;
}

export default function SellersShow({
    seller,
    history,
    audit,
    deactivate_reasons,
    lapak,
    products_summary,
    spots_summary,
    session,
    recent_sessions,
}: Props) {
    const [deactivating, setDeactivating] = useState(false);
    const [reactivating, setReactivating] = useState(false);
    const [busy, setBusy] = useState(false);
    const lastChange = history[0];
    const base = `/admin/sellers/${seller.id}`;

    const reactivate = () => {
        router.post(
            `/admin/sellers/${seller.id}/reactivate`,
            {},
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => {
                    setBusy(false);
                    setReactivating(false);
                },
            },
        );
    };

    return (
        <AdminLayout crumbs={lapakCrumbs(lapak, 'ringkasan')}>
            <PageHeader
                title={seller.business_name}
                badge={<StatusChip status={seller.status} />}
                sub={
                    <>
                        {seller.registration_channel === 'ADMIN' && seller.created_by
                            ? `Didaftarkan Admin (${seller.created_by})`
                            : channelLabels[seller.registration_channel]}
                        {' · '}
                        <When at={seller.created_at} zone={seller.zone} />
                    </>
                }
                actions={
                    <>
                        {seller.whatsapp && seller.status !== 'MENUNGGU_VERIFIKASI' && (
                            <WhatsAppButton sellerId={seller.id} url={seller.whatsapp.url} />
                        )}
                        {seller.status === 'TERVERIFIKASI' && (
                            <button
                                type="button"
                                className="btn btn-danger-outline"
                                onClick={() => setDeactivating(true)}
                            >
                                Nonaktifkan
                            </button>
                        )}
                        {seller.status === 'NONAKTIF' && (
                            <button type="button" className="btn btn-success" onClick={() => setReactivating(true)}>
                                <Icon name="check" size="sm" />
                                Aktifkan kembali
                            </button>
                        )}
                        {seller.status === 'MENUNGGU_VERIFIKASI' && (
                            <Link href={`/admin/verifications/${seller.id}`} className="btn btn-primary">
                                Tinjau verifikasi
                            </Link>
                        )}
                    </>
                }
            />

            <SellerTabs seller={lapak} current="ringkasan" />

            {(seller.status === 'NONAKTIF' || seller.status === 'DITOLAK') && (
                <div className="banner danger mb-4" role="status">
                    <Icon name="alert" />
                    <div>
                        <b>
                            {seller.status === 'NONAKTIF' ? 'Dinonaktifkan' : 'Ditolak'}
                            {seller.status_reason_label ? `: ${seller.status_reason_label}` : ''}
                        </b>
                        {lastChange && lastChange.to_status === seller.status && (
                            <>
                                {lastChange.actor_name ? `Oleh ${lastChange.actor_name} · ` : ''}
                                <When at={lastChange.created_at} zone={seller.zone} />
                            </>
                        )}
                        {seller.status_note && <> · "{seller.status_note}"</>}
                    </div>
                </div>
            )}

            {seller.status === 'TERVERIFIKASI' && (
                <SessionCard
                    sellerId={seller.id}
                    businessName={seller.business_name}
                    zone={seller.zone}
                    session={session}
                    last={recent_sessions.find((row) => row.ended_at !== null) ?? null}
                    delivery={{
                        enabled: seller.delivery_enabled,
                        fee: seller.delivery_fee,
                        radiusKm: seller.delivery_radius_km,
                    }}
                    whatsappUrl={seller.whatsapp?.url ?? null}
                />
            )}

            <div className="mb-4 grid gap-4 tablet:grid-cols-2">
                <Link href={`${base}/products`} className="card block text-ink no-underline hover:border-primary">
                    <div className="flex items-center justify-between gap-3">
                        <h2 className="card-title">Dagangan</h2>
                        <span className="text-sm font-bold text-primary-hover">Kelola →</span>
                    </div>
                    <div className="mt-2 text-xl font-extrabold">{products_summary.total} dagangan</div>
                    <div className="text-sm text-muted">
                        {products_summary.total === 0
                            ? 'Belum ada dagangan. Bantu isi katalog.'
                            : products_summary.label}
                    </div>
                    {products_summary.without_photo > 0 && (
                        <div className="mt-2">
                            <span className="tag warn">{products_summary.without_photo} belum ada foto</span>
                        </div>
                    )}
                </Link>
                <Link href={`${base}/spots`} className="card block text-ink no-underline hover:border-primary">
                    <div className="flex items-center justify-between gap-3">
                        <h2 className="card-title">Tempat &amp; jadwal</h2>
                        <span className="text-sm font-bold text-primary-hover">Kelola →</span>
                    </div>
                    <div className="mt-2 text-xl font-extrabold">{spots_summary.total} tempat</div>
                    <div className="text-sm text-muted">
                        {spots_summary.primary
                            ? `Utama: ${spots_summary.primary.name} · ${spots_summary.primary.schedule_label}`
                            : 'Belum ada tempat mangkal. Pedagang keliling ditanya "Jualan di sini?" saat mulai jualan.'}
                    </div>
                    {spots_summary.without_schedule > 0 && (
                        <div className="mt-2">
                            <span className="tag">{spots_summary.without_schedule} tanpa jadwal</span>
                        </div>
                    )}
                </Link>
            </div>

            <div className="grid items-start gap-4 desk:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
                <div className="flex flex-col gap-4">
                    <section className="card">
                        <div className="mb-3.5 flex flex-wrap items-center justify-between gap-3">
                            <h2 className="card-title">Data lapak</h2>
                            <Link href={`${base}/settings`} className="btn-link no-underline hover:underline">
                                Ubah di Pengaturan lapak →
                            </Link>
                        </div>
                        <SellerFacts seller={seller} />
                    </section>
                    <section className="card">
                        <h2 className="card-title mb-3.5">Foto</h2>
                        <SellerPhotos seller={seller} />
                    </section>
                    {seller.status === 'TERVERIFIKASI' && (
                        <RecentSessions sessions={recent_sessions} zoneLabelText={seller.zone.label} />
                    )}
                </div>
                <div className="flex flex-col gap-4">
                    <section className="card">
                        <h2 className="card-title mb-3.5">Riwayat verifikasi</h2>
                        <HistoryTimeline history={history} zone={seller.zone} />
                    </section>
                    <section className="card scroll-mt-20" id="jejak-audit">
                        <h2 className="card-title mb-3.5">Jejak audit</h2>
                        <AuditTrail audit={audit} zone={seller.zone} />
                    </section>
                </div>
            </div>

            <ReasonDialog
                open={deactivating}
                onClose={() => setDeactivating(false)}
                title={`Nonaktifkan ${seller.business_name}?`}
                intro="Lapak tidak tampil ke pembeli dan tidak bisa Mulai Jualan. Sesi jualan yang berjalan ikut dihentikan. Alasan & catatan tampil di aplikasi pedagang."
                action={`/admin/sellers/${seller.id}/deactivate`}
                reasons={deactivate_reasons}
                noteLabel="Catatan untuk pedagang (opsional)"
                submitLabel="Nonaktifkan"
            />

            <Modal
                open={reactivating}
                title={`Aktifkan kembali ${seller.business_name}?`}
                onClose={() => setReactivating(false)}
                footer={
                    <>
                        <button type="button" className="btn btn-ghost" onClick={() => setReactivating(false)}>
                            Batal
                        </button>
                        <button type="button" className="btn btn-success" disabled={busy} onClick={reactivate}>
                            {busy ? <span className="spin" /> : <Icon name="check" size="sm" />}
                            Aktifkan kembali
                        </button>
                    </>
                }
            >
                <p className="m-0 text-sm text-muted">
                    Lapak kembali tampil ke pembeli setelah pedagang Mulai Jualan. Pedagang mendapat pemberitahuan.
                </p>
            </Modal>
        </AdminLayout>
    );
}

/** "10 sesi terakhir" (02b); times in each session's own zone. */
function RecentSessions({ sessions, zoneLabelText }: { sessions: PastSession[]; zoneLabelText: string }) {
    return (
        <section className="card">
            <h2 className="card-title">10 sesi terakhir</h2>
            <div className="card-sub mb-3.5">Waktu dalam zona lapak ({zoneLabelText})</div>
            {sessions.length === 0 ? (
                <p className="m-0 text-sm text-muted">Belum pernah berjualan.</p>
            ) : (
                <div className="overflow-x-auto">
                    <table className="dtable">
                        <thead>
                            <tr>
                                <th>Tanggal</th>
                                <th>Jam</th>
                                <th>Lama</th>
                                <th>Mode</th>
                                <th>Diakhiri</th>
                            </tr>
                        </thead>
                        <tbody>
                            {sessions.map((row) => {
                                const reason = row.end_reason ? endReasons[row.end_reason] : undefined;
                                const own = zoneLabel(row.timezone);
                                return (
                                    <tr key={row.id}>
                                        <td className="whitespace-nowrap">{dayName(row.started_at, row.timezone)}</td>
                                        <td className="whitespace-nowrap">
                                            {timeOnly(row.started_at, row.timezone)} –{' '}
                                            {row.ended_at ? timeOnly(row.ended_at, row.timezone) : <b>berjalan</b>}
                                            {own !== zoneLabelText && <span className="zone">{own}</span>}
                                        </td>
                                        <td className="whitespace-nowrap">{durationShort(row.duration_minutes)}</td>
                                        <td>{modeLabel(row.start_mode)}</td>
                                        <td>
                                            {row.ended_at ? (
                                                <span className="inline-flex flex-wrap items-center gap-1.5">
                                                    <WhoBadge type={reason?.who ?? row.ended_by_type ?? 'SISTEM'} />
                                                    {endReasonLabel(row)}
                                                </span>
                                            ) : (
                                                '—'
                                            )}
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
        </section>
    );
}

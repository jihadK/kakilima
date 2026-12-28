import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import Icon from '@/components/Icon';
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
import { channelLabels } from '@/lib/format';
import type { Reason } from '@/types';
import type { AuditEntry, HistoryEntry, SellerDetail } from '@/types/seller';

interface Props {
    seller: SellerDetail;
    history: HistoryEntry[];
    audit: AuditEntry[];
    deactivate_reasons: Reason[];
}

export default function SellersShow({ seller, history, audit, deactivate_reasons }: Props) {
    const [deactivating, setDeactivating] = useState(false);
    const [reactivating, setReactivating] = useState(false);
    const [busy, setBusy] = useState(false);
    const lastChange = history[0];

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
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Pedagang', href: '/admin/sellers' },
                { label: 'Detail' },
            ]}
        >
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

            <div className="grid items-start gap-4 desk:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
                <div className="flex flex-col gap-4">
                    <section className="card">
                        <h2 className="card-title mb-3.5">Data lapak</h2>
                        <SellerFacts seller={seller} />
                    </section>
                    <section className="card">
                        <h2 className="card-title mb-3.5">Foto</h2>
                        <SellerPhotos seller={seller} />
                    </section>
                    <section className="card">
                        <h2 className="card-title">Titik mangkal</h2>
                        {seller.spot ? (
                            <div className="mt-2.5 flex items-center gap-1.5 text-sm font-bold">
                                <Icon name="pin" size="sm" />
                                {seller.spot.name}
                                {seller.spot.lat !== null && seller.spot.lng !== null && (
                                    <span className="font-semibold text-muted">
                                        {' '}
                                        · {seller.spot.lat.toFixed(4).replace('.', ',')},{' '}
                                        {seller.spot.lng.toFixed(4).replace('.', ',')}
                                    </span>
                                )}
                            </div>
                        ) : (
                            <p className="mt-2.5 mb-0 text-sm text-muted">
                                Belum ada titik mangkal. Pedagang keliling ditanya "Jualan di sini?" saat mulai jualan.
                            </p>
                        )}
                    </section>
                </div>
                <div className="flex flex-col gap-4">
                    <section className="card">
                        <h2 className="card-title mb-3.5">Riwayat verifikasi</h2>
                        <HistoryTimeline history={history} zone={seller.zone} />
                    </section>
                    <section className="card">
                        <h2 className="card-title mb-3.5">Jejak audit</h2>
                        <AuditTrail audit={audit} zone={seller.zone} />
                    </section>
                </div>
            </div>

            <ReasonDialog
                open={deactivating}
                onClose={() => setDeactivating(false)}
                title={`Nonaktifkan ${seller.business_name}?`}
                intro="Lapak tidak tampil ke pembeli dan tidak bisa Mulai Jualan. Alasan & catatan tampil di aplikasi pedagang."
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

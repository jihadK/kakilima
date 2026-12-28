import { Link, router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import Icon from '@/components/Icon';
import ReasonDialog from '@/components/ReasonDialog';
import HistoryTimeline from '@/components/seller/HistoryTimeline';
import SellerFacts from '@/components/seller/SellerFacts';
import SellerPhotos from '@/components/seller/SellerPhotos';
import StatusChip from '@/components/StatusChip';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { csrfHeaders } from '@/lib/csrf';
import { waited } from '@/lib/format';
import type { Reason } from '@/types';
import type { HistoryEntry, SellerDetail } from '@/types/seller';

interface Props {
    seller: SellerDetail;
    history: HistoryEntry[];
    reject_reasons: Reason[];
    resubmitted: boolean;
    next: { id: number; business_name: string } | null;
    now: string;
}

const UNDO_SECONDS = 5;

export default function VerificationsShow({ seller, history, reject_reasons, resubmitted, next, now }: Props) {
    const [rejecting, setRejecting] = useState(false);
    const [countdown, setCountdown] = useState<number | null>(null);
    const pending = useRef(false);
    const timer = useRef<number | undefined>(undefined);
    const approveUrl = `/admin/sellers/${seller.id}/approve`;
    const waiting = seller.status === 'MENUNGGU_VERIFIKASI';

    const stop = () => {
        window.clearInterval(timer.current);
        pending.current = false;
        setCountdown(null);
    };

    // Leaving the page (another visit, closing the tab) sends the approval right away instead of losing it.
    const sendNow = useCallback(() => {
        if (!pending.current) return;
        pending.current = false;
        window.clearInterval(timer.current);
        void fetch(approveUrl, {
            method: 'POST',
            keepalive: true,
            credentials: 'same-origin',
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                ...csrfHeaders(),
            },
            body: '{}',
        });
    }, [approveUrl]);

    const submit = () => {
        pending.current = false;
        window.clearInterval(timer.current);
        router.post(approveUrl, {}, { preserveScroll: true, onFinish: () => setCountdown(null) });
    };

    const approve = () => {
        pending.current = true;
        setCountdown(UNDO_SECONDS);
        let left = UNDO_SECONDS;
        timer.current = window.setInterval(() => {
            left -= 1;
            if (left <= 0) {
                submit();
            } else {
                setCountdown(left);
            }
        }, 1000);
    };

    useEffect(() => {
        const offBefore = router.on('before', (event) => {
            if (pending.current && event.detail.visit.url.pathname !== approveUrl) sendNow();
        });
        window.addEventListener('pagehide', sendNow);
        return () => {
            offBefore();
            window.removeEventListener('pagehide', sendNow);
            sendNow();
        };
    }, [approveUrl, sendNow]);

    const previous = history.filter(
        (entry) => entry.transition_code === 'V4' || entry.transition_code === 'V2' || entry.transition_code === 'V5',
    );

    return (
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Verifikasi', href: '/admin/verifications' },
                { label: 'Tinjau' },
            ]}
        >
            <PageHeader
                title={seller.business_name}
                badge={
                    <>
                        <StatusChip status={countdown !== null ? 'TERVERIFIKASI' : seller.status} />
                        {resubmitted && <span className="tag info">Pengajuan ulang</span>}
                    </>
                }
                sub={
                    seller.submitted_at ? (
                        <>
                            {resubmitted ? 'Diajukan ulang ' : 'Diajukan '}
                            <When at={seller.submitted_at} zone={seller.zone} />
                            {waiting && ` · menunggu ${waited(seller.submitted_at, now)}`}
                        </>
                    ) : undefined
                }
                actions={
                    waiting && countdown === null ? (
                        <>
                            <button type="button" className="btn btn-danger-outline" onClick={() => setRejecting(true)}>
                                <Icon name="x" size="sm" />
                                Tolak
                            </button>
                            <button type="button" className="btn btn-success" onClick={approve}>
                                <Icon name="check" size="sm" />
                                Setujui
                            </button>
                        </>
                    ) : !waiting ? (
                        next ? (
                            <Link href={`/admin/verifications/${next.id}`} className="btn btn-primary">
                                Berikutnya: {next.business_name}
                                <Icon name="arrow" size="sm" />
                            </Link>
                        ) : (
                            <Link href="/admin/verifications" className="btn btn-ghost">
                                Kembali ke antrian
                            </Link>
                        )
                    ) : undefined
                }
            />

            <div className="grid items-start gap-4 desk:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
                <section className="card">
                    <h2 className="card-title">Foto KTP &amp; foto lapak</h2>
                    <div className="card-sub mb-3.5">Bandingkan nama dan wajah. Akses foto KTP dicatat.</div>
                    <SellerPhotos seller={seller} />
                </section>
                <div className="flex flex-col gap-4">
                    <section className="card">
                        <h2 className="card-title mb-3.5">Data isian</h2>
                        <SellerFacts seller={seller} />
                    </section>
                    <section className="card">
                        <h2 className="card-title mb-3.5">{resubmitted ? 'Penolakan sebelumnya' : 'Riwayat'}</h2>
                        <HistoryTimeline history={previous.length > 0 ? previous : history} zone={seller.zone} />
                    </section>
                </div>
            </div>

            <ReasonDialog
                open={rejecting}
                onClose={() => setRejecting(false)}
                title="Tolak pendaftaran?"
                intro="Pedagang menerima alasan ini dan bisa memperbaiki lalu mengirim ulang. Tulis dengan bahasa sederhana."
                action={`/admin/sellers/${seller.id}/reject`}
                reasons={reject_reasons}
                noteLabel="Catatan untuk pedagang (opsional)"
                submitLabel="Kirim Penolakan"
            />

            {countdown !== null && (
                <div
                    role="status"
                    className="fixed right-6 bottom-6 z-50 flex max-w-[480px] items-center gap-3 rounded-lg bg-ink px-4 py-3.5 text-sm text-white shadow-float"
                >
                    <Icon name="check-circle" />
                    <span>
                        <b>{seller.business_name} disetujui.</b> Notifikasi terkirim dalam <b>{countdown} detik</b>.
                    </span>
                    <button type="button" className="btn btn-sm ml-2 bg-white text-ink" onClick={stop}>
                        Batalkan
                    </button>
                </div>
            )}
        </AdminLayout>
    );
}

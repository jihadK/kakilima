import { router } from '@inertiajs/react';
import { useState } from 'react';

import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import type { SellerDetail } from '@/types/seller';

/**
 * Stall photo + KTP. The KTP stays covered until "Lihat" — that POST is audited and returns a signed
 * URL valid for 5 minutes (never a public path).
 */
export default function SellerPhotos({ seller }: { seller: SellerDetail }) {
    const [ktpUrl, setKtpUrl] = useState<string | null>(null);
    const [opening, setOpening] = useState(false);
    const [zoom, setZoom] = useState<string | null>(null);

    const reveal = () => {
        setOpening(true);
        router.post(
            `/admin/sellers/${seller.id}/ktp`,
            {},
            {
                preserveScroll: true,
                preserveState: true,
                onFlash: (flash) => {
                    if (flash.ktp_url?.seller_id === seller.id) setKtpUrl(flash.ktp_url.url);
                },
                onFinish: () => setOpening(false),
            },
        );
    };

    const box = 'aspect-[4/3] w-full overflow-hidden rounded-lg bg-surface-2';

    return (
        <div className="grid gap-4 tablet:grid-cols-2">
            <figure className="m-0">
                <div className={box}>
                    <img
                        src={seller.stall_photo_url}
                        alt={`Foto lapak ${seller.business_name}`}
                        className="size-full object-cover"
                    />
                </div>
                <figcaption className="mt-2 flex items-center justify-between text-sm font-bold">
                    Foto lapak
                    <button type="button" className="btn-link" onClick={() => setZoom(seller.stall_photo_url)}>
                        Perbesar
                    </button>
                </figcaption>
            </figure>
            <figure className="m-0">
                {!seller.has_ktp ? (
                    <div
                        className={`${box} grid place-items-center border-2 border-dashed border-line p-3 text-center text-sm font-bold text-muted`}
                    >
                        <div className="flex flex-col items-center gap-1">
                            <Icon name="info" />
                            Tidak ada foto KTP
                            <span className="font-medium">
                                {seller.registration_channel === 'ADMIN'
                                    ? 'Didaftarkan Admin tanpa KTP'
                                    : 'Belum diunggah'}
                            </span>
                        </div>
                    </div>
                ) : ktpUrl ? (
                    <div className={box}>
                        <img
                            src={ktpUrl}
                            alt={`Foto KTP ${seller.owner.name ?? ''}`}
                            className="size-full object-contain"
                        />
                    </div>
                ) : (
                    <div
                        className={`${box} relative grid place-items-center bg-ink/80 p-4 text-center text-sm font-semibold text-white`}
                    >
                        <div className="flex flex-col items-center gap-2.5">
                            <Icon name="lock" />
                            Data pribadi. Setiap akses dicatat.
                            <button
                                type="button"
                                className="btn btn-sm bg-white text-ink"
                                onClick={reveal}
                                disabled={opening}
                            >
                                {opening ? <span className="spin" /> : <Icon name="eye" size="sm" />}
                                Lihat foto KTP
                            </button>
                        </div>
                    </div>
                )}
                <figcaption className="mt-2 flex items-center justify-between gap-2 text-sm font-bold">
                    Foto KTP
                    {seller.has_ktp &&
                        (ktpUrl ? (
                            <span className="tag warn">
                                <Icon name="eye" size="xs" />
                                Dibuka · tercatat
                            </span>
                        ) : (
                            <span className="tag">
                                <Icon name="lock" size="xs" />
                                Privat
                            </span>
                        ))}
                </figcaption>
            </figure>
            <Modal open={zoom !== null} title="Foto lapak" onClose={() => setZoom(null)} wide>
                {zoom && (
                    <img
                        src={zoom}
                        alt={`Foto lapak ${seller.business_name}`}
                        className="max-h-[70vh] w-full rounded-lg object-contain"
                    />
                )}
            </Modal>
        </div>
    );
}

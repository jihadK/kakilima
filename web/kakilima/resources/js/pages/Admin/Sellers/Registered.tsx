import { Link } from '@inertiajs/react';

import Icon from '@/components/Icon';
import WhatsAppButton from '@/components/seller/WhatsAppButton';
import StatusChip from '@/components/StatusChip';
import AdminLayout from '@/layouts/AdminLayout';
import { rupiah, sellerTypeLabels } from '@/lib/format';
import type { SellerDetail } from '@/types/seller';

import ilustrasi from '../../../../images/ilustrasi-gerobak.svg';

/** W04 success: no QR code and no automatic sending (K-02). */
export default function SellersRegistered({ seller }: { seller: SellerDetail }) {
    return (
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Pedagang', href: '/admin/sellers' },
                { label: 'Terdaftar' },
            ]}
        >
            <section className="hero-grad relative flex min-h-[200px] items-stretch gap-4 overflow-hidden rounded-2xl px-7 pt-6">
                <div className="min-w-0 flex-1 self-center pb-6">
                    <StatusChip status={seller.status} />
                    <h1 className="mt-2.5 mb-2 text-h1 font-extrabold">{seller.business_name} sudah terdaftar</h1>
                    <div className="text-muted">
                        Langkah terakhir: kirim tautan aplikasi ke{' '}
                        <b className="text-ink">{seller.owner.name ?? 'pedagang'}</b> lewat WhatsApp Anda.
                    </div>
                </div>
                <img
                    src={ilustrasi}
                    alt=""
                    className="pointer-events-none -mb-2.5 hidden w-[220px] shrink-0 self-end tablet:block"
                />
            </section>
            <div className="mt-4 grid items-start gap-4 desk:grid-cols-2">
                <section className="card">
                    <h2 className="card-title">Pesan WhatsApp</h2>
                    <div className="card-sub">Terbuka di WhatsApp Anda. Periksa, lalu tekan kirim sendiri.</div>
                    {seller.whatsapp ? (
                        <>
                            <div className="mt-3.5 rounded-[16px_16px_16px_4px] bg-whatsapp-bubble px-4 py-3.5 text-sm leading-[21px] whitespace-pre-line text-whatsapp-ink">
                                {seller.whatsapp.message}
                            </div>
                            <div className="mt-4 flex flex-wrap gap-2.5">
                                <WhatsAppButton
                                    sellerId={seller.id}
                                    url={seller.whatsapp.url}
                                    className="btn btn-primary"
                                />
                                <NextSteps sellerId={seller.id} />
                            </div>
                        </>
                    ) : (
                        <>
                            <p className="mt-3.5 mb-0 text-sm text-muted">
                                Nomor HP pedagang tidak bisa dipakai untuk WhatsApp.
                            </p>
                            <div className="mt-4 flex flex-wrap gap-2.5">
                                <NextSteps sellerId={seller.id} />
                            </div>
                        </>
                    )}
                    <div className="hint">Dagangan dan jadwal boleh diisi nanti. Foto dagangan boleh menyusul.</div>
                </section>
                <section className="card">
                    <h2 className="card-title">Ringkasan</h2>
                    <dl className="dl mt-3.5">
                        <dt>Pemilik</dt>
                        <dd>
                            {seller.owner.name ?? '—'} · {seller.owner.phone_display}
                        </dd>
                        <dt>Kategori</dt>
                        <dd>{seller.category.name}</dd>
                        <dt>Tipe</dt>
                        <dd>{sellerTypeLabels[seller.seller_type]}</dd>
                        <dt>Titik mangkal</dt>
                        <dd>{seller.spot?.name ?? 'Belum ada'}</dd>
                        <dt>Zona waktu</dt>
                        <dd>
                            {seller.zone.label} ({seller.timezone_source === 'ADMIN' ? 'diatur Admin' : 'otomatis'})
                        </dd>
                        <dt>Antar</dt>
                        <dd>
                            {seller.delivery_enabled
                                ? `Ya · ${rupiah(seller.delivery_fee ?? 0)}${seller.delivery_radius_km !== null ? ` · ${String(seller.delivery_radius_km).replace('.', ',')} km` : ''}`
                                : 'Tidak'}
                        </dd>
                    </dl>
                    <div className="mt-[18px] flex flex-wrap gap-2.5">
                        <Link href={`/admin/sellers/${seller.id}`} className="btn btn-ghost btn-sm">
                            Lihat detail
                        </Link>
                        <Link href="/admin/sellers/create" className="btn btn-ghost btn-sm">
                            <Icon name="plus" size="sm" />
                            Daftarkan lagi
                        </Link>
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}

/** PLAN-02 W04: continue straight into the catalogue (quick add focused) or the places. */
function NextSteps({ sellerId }: { sellerId: number }) {
    return (
        <>
            <Link href={`/admin/sellers/${sellerId}/products?fokus=tambah`} className="btn btn-outline">
                <Icon name="plus" size="sm" />
                Isi dagangan
            </Link>
            <Link href={`/admin/sellers/${sellerId}/spots`} className="btn btn-ghost">
                <Icon name="pin" size="sm" />
                Atur tempat &amp; jadwal
            </Link>
        </>
    );
}

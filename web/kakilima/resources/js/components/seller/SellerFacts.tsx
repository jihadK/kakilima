import { rupiah, sellerTypeLabels } from '@/lib/format';
import type { SellerDetail } from '@/types/seller';

export default function SellerFacts({ seller }: { seller: SellerDetail }) {
    return (
        <dl className="dl">
            <dt>Pemilik</dt>
            <dd>{seller.owner.name ?? '—'}</dd>
            <dt>Nomor HP</dt>
            <dd className="flex flex-wrap items-center gap-1.5">
                {seller.owner.phone_display}
                {seller.owner.has_logged_in ? (
                    <span className="tag ok">Sudah masuk app</span>
                ) : (
                    <span className="tag">Belum masuk app</span>
                )}
                {seller.owner.deactivated && <span className="tag danger">Akun nonaktif</span>}
            </dd>
            <dt>Kategori</dt>
            <dd>{seller.category.name}</dd>
            <dt>Tipe</dt>
            <dd>{sellerTypeLabels[seller.seller_type]}</dd>
            <dt>Antar</dt>
            <dd>
                {seller.delivery_enabled
                    ? `Ya · ongkir ${rupiah(seller.delivery_fee ?? 0)}${seller.delivery_radius_km !== null ? ` · radius ${String(seller.delivery_radius_km).replace('.', ',')} km` : ''}`
                    : 'Tidak'}
            </dd>
            <dt>Tombol telepon/WA</dt>
            <dd>{seller.show_contact ? 'Tampil' : 'Disembunyikan'}</dd>
            <dt>Zona waktu</dt>
            <dd className="flex flex-wrap items-center gap-1.5">
                {seller.zone.label} · {seller.zone.iana}
                <span className="tag">{seller.timezone_source === 'ADMIN' ? 'Diatur Admin' : 'Otomatis'}</span>
            </dd>
        </dl>
    );
}

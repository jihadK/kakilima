import { router } from '@inertiajs/react';
import { useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import { SellingChip } from '@/components/lapak/LapakHead';
import PointMap from '@/components/lapak/PointMap';
import { rupiah, timeOnly } from '@/lib/format';
import { clock, dayName, durationLong, isToday, minutesOf, minutesSince } from '@/lib/lapak';
import type { Zone } from '@/types';
import type { CurrentSession, PastSession } from '@/types/lapak';

import ilustrasi from '../../../images/ilustrasi-gerobak.svg';

/** `end_reason` → actor + label (SPEC W05 "10 sesi terakhir"). */
export const endReasons: Record<string, { who: 'ADMIN' | 'PEDAGANG' | 'SISTEM'; label: string }> = {
    PEDAGANG: { who: 'PEDAGANG', label: 'Berhenti sendiri' },
    PINDAH_TEMPAT_BERHENTI: { who: 'PEDAGANG', label: 'Berhenti saat pindah tempat' },
    AUTO_TANPA_LOKASI: { who: 'SISTEM', label: 'Otomatis: tanpa kabar lokasi' },
    AUTO_JADWAL_SELESAI: { who: 'SISTEM', label: 'Otomatis: jadwal selesai' },
    AUTO_MANGKAL_MAKS: { who: 'SISTEM', label: 'Otomatis: batas lama mangkal' },
    ADMIN_HENTIKAN: { who: 'ADMIN', label: 'Dihentikan Admin' },
    ADMIN_NONAKTIF: { who: 'ADMIN', label: 'Lapak dinonaktifkan' },
    AKUN_NONAKTIF: { who: 'ADMIN', label: 'Akun dinonaktifkan' },
};

export function endReasonLabel(session: PastSession): string {
    const reason = session.end_reason ? endReasons[session.end_reason] : undefined;
    if (!reason) return session.end_reason ?? '—';
    if (session.end_reason === 'ADMIN_HENTIKAN') return `Dihentikan Admin (${session.ended_by_name ?? 'Admin'})`;
    return reason.label;
}

export const modeLabel = (mode: string) => (mode === 'MANGKAL' ? 'Mangkal' : 'Keliling');

/** "1 menit lalu" / "2 jam 5 menit lalu". */
const ago = (value: string) => `${durationLong(minutesSince(value))} lalu`;

interface Props {
    sellerId: number;
    businessName: string;
    zone: Zone;
    session: CurrentSession | null;
    last: PastSession | null;
    delivery: { enabled: boolean; fee: number | null; radiusKm: number | null; radiusDefaultKm?: number };
    whatsappUrl: string | null;
}

/** W05 "Sesi sekarang" (paket 02b): four looks — visible, hidden, resting, not selling. */
export default function SessionCard({ sellerId, businessName, zone, session, last, delivery, whatsappUrl }: Props) {
    const [stopping, setStopping] = useState(false);
    const [reloading, setReloading] = useState(false);

    const at = (value: string) => {
        const time = timeOnly(value, zone.iana);
        return isToday(value, zone.iana) ? time : `${dayName(value, zone.iana)} · ${time}`;
    };
    const zoneTag = <span className="zone">{zone.label}</span>;

    const reload = () =>
        router.reload({
            only: ['session', 'recent_sessions', 'lapak', 'audit'],
            onStart: () => setReloading(true),
            onFinish: () => setReloading(false),
        });

    const head = (
        <div className="mb-3.5 flex flex-wrap items-center gap-2.5">
            <h2 className="card-title mr-2">Sesi sekarang</h2>
            {session ? (
                <>
                    <SellingChip status={session.selling_status} label={session.selling_status_label} size="lg" />
                    <span className="tag">
                        <Icon name={session.selling_mode === 'MANGKAL' ? 'pin-lapak' : 'gerobak'} size="xs" />
                        {session.selling_mode_label}
                        {session.selling_mode === 'MANGKAL' && session.spot?.name ? ` · ${session.spot.name}` : ''}
                    </span>
                    <span className="text-sm font-semibold text-muted">
                        sejak {at(session.started_at)} {zone.label} · {durationLong(minutesSince(session.started_at))}
                    </span>
                </>
            ) : (
                <span className="chip abu lg">Tidak Berjualan</span>
            )}
            <button
                type="button"
                className="btn-icon ml-auto"
                onClick={reload}
                disabled={reloading}
                aria-label="Muat ulang sesi"
                title="Muat ulang"
            >
                {reloading ? <span className="spin" /> : <Icon name="refresh" size="sm" />}
            </button>
        </div>
    );

    if (!session) {
        return (
            <section className="card sess mb-4" aria-label="Sesi sekarang">
                <div>
                    {head}
                    <dl className="dl">
                        <dt>Terakhir berjualan</dt>
                        <dd>
                            {last ? (
                                <>
                                    {dayName(last.started_at, last.timezone)} ·{' '}
                                    {timeOnly(last.started_at, last.timezone)}
                                    {last.ended_at ? `–${timeOnly(last.ended_at, last.timezone)}` : ''}
                                    {zoneTag}
                                    <small>
                                        {modeLabel(last.start_mode)} · diakhiri:{' '}
                                        {last.end_reason === 'ADMIN_HENTIKAN' ? (
                                            <>
                                                <b>{endReasonLabel(last)}</b> · pedagang sudah diberi tahu
                                            </>
                                        ) : (
                                            endReasonLabel(last)
                                        )}
                                    </small>
                                </>
                            ) : (
                                'Belum pernah berjualan.'
                            )}
                        </dd>
                        <dt>Bisa berjualan?</dt>
                        <dd>Ya · pedagang cukup menekan Mulai Jualan di HP</dd>
                    </dl>
                </div>
                <div className="flex items-center gap-3 self-start rounded-md bg-surface-2 p-3.5 text-sm">
                    <img src={ilustrasi} alt="" className="w-20 shrink-0" />
                    <div>
                        <b className="block">Tidak tampil di peta pembeli</b>
                        Tempat mangkal tetap tampil sebagai "Biasanya di sini".
                    </div>
                </div>
            </section>
        );
    }

    const resting = session.selling_status === 'ISTIRAHAT';
    const mangkal = session.selling_mode === 'MANGKAL';
    const visible = session.visible_to_buyers;
    const look = visible && !resting ? 'on' : 'warn';
    const rules = session.rules;

    let hiddenWhy = '';
    if (session.hidden_reason === 'BELUM_JAWAB_PINDAH' && session.left_spot_at) {
        hiddenWhy = `Keluar dari tempat pukul ${timeOnly(session.left_spot_at, zone.iana)} (${ago(session.left_spot_at)}) dan belum menjawab "Anda pindah tempat?". Pin disembunyikan setelah ${rules.left_spot_hide_minutes} menit. Pin muncul lagi setelah pedagang menjawab atau kembali ke tempat.`;
    } else if (session.hidden_reason === 'LOKASI_LAMA') {
        hiddenWhy = `Lokasi terakhir ${ago(session.location_at)} (lebih dari ${rules.hide_after_minutes} menit). Pin muncul lagi begitu HP pedagang mengirim lokasi.`;
    }

    let autoWhy: string;
    if (resting) {
        autoWhy = 'Istirahat tidak menghentikan hitungan ini.';
    } else if (session.auto_end_basis === 'JADWAL' && session.schedule_end) {
        const end = clock(session.schedule_end);
        const after =
            (minutesOf(timeOnly(session.auto_end_at, zone.iana).replace('.', ':')) -
                minutesOf(session.schedule_end) +
                1440) %
            1440;
        autoWhy = `${after} menit setelah jadwal selesai (${end}).`;
    } else if (session.auto_end_basis === 'MANGKAL_MAKS') {
        autoWhy = `${rules.mangkal_max_hours} jam setelah tempat dipilih (tempat ini tanpa jadwal).`;
    } else {
        autoWhy = `Bila tidak ada lokasi baru selama ${rules.auto_end_minutes} menit. Pedagang diingatkan ${rules.reminder_minutes} menit sebelumnya.`;
    }

    const radius = delivery.radiusKm ?? delivery.radiusDefaultKm ?? null;
    const deliveryText = session.delivery_available_now
        ? `Ya · ongkir ${rupiah(delivery.fee ?? 0)}${radius !== null ? ` · sampai ${String(radius).replace('.', ',')} km` : ''}`
        : 'Tidak';

    let askUrl: string | null = null;
    if (!visible && whatsappUrl) {
        try {
            const url = new URL(whatsappUrl);
            const where = session.spot?.name ?? 'tempat biasa';
            url.searchParams.set('text', `Halo Pak/Bu ${businessName}, apakah masih berjualan di ${where}?`);
            askUrl = url.toString();
        } catch {
            askUrl = null;
        }
    }

    return (
        <section className={`card sess mb-4 ${look}`} aria-label="Sesi sekarang">
            <div>
                {head}
                <dl className="dl">
                    {mangkal ? (
                        <>
                            <dt>Tempat dipilih</dt>
                            <dd>
                                {at(session.started_at)}
                                {zoneTag}
                                {session.spot?.name ? ` · ${session.spot.name}` : ''}
                            </dd>
                        </>
                    ) : (
                        <>
                            <dt>Lokasi diterima</dt>
                            <dd>
                                {ago(session.location_at)} · {at(session.location_at)}
                                {zoneTag}
                                {(session.accuracy_m !== null || session.last_device) && (
                                    <small>
                                        {session.accuracy_m !== null
                                            ? `Akurasi ${Math.round(session.accuracy_m)} m`
                                            : ''}
                                        {session.accuracy_m !== null && session.last_device ? ' · ' : ''}
                                        {session.last_device ? `dari ${session.last_device}` : ''}
                                    </small>
                                )}
                            </dd>
                        </>
                    )}
                    <dt>Terlihat pembeli</dt>
                    <dd>
                        {visible ? (
                            <span className="vis y">
                                <Icon name="eye" size="sm" />
                                {resting ? 'Ya, berlabel Istirahat' : 'Ya'}
                            </span>
                        ) : (
                            <>
                                <span className="vis n">
                                    <Icon name="eye-off" size="sm" />
                                    Tidak
                                </span>
                                {hiddenWhy && <small>{hiddenWhy}</small>}
                            </>
                        )}
                    </dd>
                    <dt>Bisa antar sekarang</dt>
                    <dd>
                        {resting ? (
                            <>
                                — <small>Tidak berlaku saat istirahat</small>
                            </>
                        ) : (
                            deliveryText
                        )}
                    </dd>
                    <dt>Akhir otomatis</dt>
                    <dd>
                        {at(session.auto_end_at)}
                        {zoneTag}
                        <small>{autoWhy}</small>
                    </dd>
                </dl>
                <div className="mt-4 flex flex-wrap items-center gap-2.5">
                    <button type="button" className="btn btn-danger-outline" onClick={() => setStopping(true)}>
                        <Icon name="stop" size="sm" />
                        Hentikan sesi
                    </button>
                    {askUrl ? (
                        <a
                            href={askUrl}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="btn btn-ghost btn-sm"
                            onClick={() =>
                                router.post(
                                    `/admin/sellers/${sellerId}/whatsapp`,
                                    {},
                                    { preserveScroll: true, preserveState: true },
                                )
                            }
                        >
                            <Icon name="chat" size="sm" />
                            Tanya lewat WhatsApp
                        </a>
                    ) : (
                        <span className="hint m-0">Untuk pedagang yang lupa menekan Berhenti. Lapak tetap aktif.</span>
                    )}
                </div>
            </div>
            <div>
                <PointMap
                    pins={[{ id: 'now', lat: session.lat, lng: session.lng, kind: mangkal ? 'mangkal' : 'keliling' }]}
                    ariaLabel={mangkal ? `Tempat ${session.spot?.name ?? ''}` : 'Posisi terakhir pedagang'}
                    hint={mangkal ? 'Titik tempat · hanya untuk Admin' : 'Posisi terakhir · hanya untuk Admin'}
                />
            </div>

            <StopDialog
                open={stopping}
                sellerId={sellerId}
                businessName={businessName}
                onClose={() => setStopping(false)}
            />
        </section>
    );
}

function StopDialog({
    open,
    sellerId,
    businessName,
    onClose,
}: {
    open: boolean;
    sellerId: number;
    businessName: string;
    onClose: () => void;
}) {
    const [note, setNote] = useState('');
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const close = () => {
        if (busy) return;
        setError(null);
        onClose();
    };

    const stop = () => {
        setError(null);
        router.delete(`/admin/sellers/${sellerId}/session`, {
            data: note.trim() === '' ? {} : { note: note.trim() },
            preserveScroll: true,
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
            onSuccess: () => {
                setNote('');
                onClose();
            },
            onError: (errors) => setError(errors.note ?? 'Belum berhasil. Coba lagi.'),
            onNetworkError: () => {
                setError('Belum berhasil. Coba lagi.');
                return false;
            },
        });
    };

    return (
        <Modal
            open={open}
            title={`Hentikan sesi jualan ${businessName}?`}
            onClose={close}
            footer={
                <>
                    <button type="button" className="btn btn-ghost" onClick={close} disabled={busy}>
                        Batal
                    </button>
                    <button type="button" className="btn btn-danger" onClick={stop} disabled={busy}>
                        {busy ? <span className="spin" /> : <Icon name="stop" size="sm" />}
                        Hentikan Sesi
                    </button>
                </>
            }
        >
            <p className="mt-0 mb-3 text-sm text-muted">
                Gunakan bila pedagang sudah pulang tetapi lupa menekan Berhenti Jualan.
            </p>
            <ul className="facts mb-4">
                <li>
                    <Icon name="eye-off" size="sm" />
                    <span>Pin langsung hilang dari peta pembeli (paling lama 15 detik).</span>
                </li>
                <li>
                    <Icon name="check" size="sm" />
                    <span>
                        Lapak <b>tetap aktif</b>. Pedagang bisa Mulai Jualan lagi kapan saja.
                    </span>
                </li>
                <li>
                    <Icon name="phone" size="sm" />
                    <span>Pedagang menerima notifikasi "Sesi jualan dihentikan Admin".</span>
                </li>
            </ul>
            <label className="field-label" htmlFor="stop-note">
                Catatan <span className="font-semibold text-muted">(opsional, hanya terlihat Admin)</span>
                <span className="cnt">{note.length}/255</span>
            </label>
            <textarea
                id="stop-note"
                className="inp min-h-20"
                maxLength={255}
                value={note}
                onChange={(event) => setNote(event.target.value)}
            />
            {error && (
                <div role="alert">
                    <FieldError message={error} />
                </div>
            )}
        </Modal>
    );
}

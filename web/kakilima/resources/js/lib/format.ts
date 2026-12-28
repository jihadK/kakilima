import type { Iana, RegistrationChannel, SellerType, VerificationStatus } from '@/types';

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'];

const partsCache = new Map<string, Intl.DateTimeFormat>();

function formatter(zone: Iana): Intl.DateTimeFormat {
    let found = partsCache.get(zone);
    if (!found) {
        found = new Intl.DateTimeFormat('en-GB', {
            timeZone: zone,
            year: 'numeric',
            month: 'numeric',
            day: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            hourCycle: 'h23',
        });
        partsCache.set(zone, found);
    }
    return found;
}

function parts(value: string | Date, zone: Iana) {
    const date = typeof value === 'string' ? new Date(value) : value;
    const map: Record<string, string> = {};
    for (const part of formatter(zone).formatToParts(date)) {
        map[part.type] = part.value;
    }
    return {
        day: Number(map.day),
        month: MONTHS[Number(map.month) - 1] ?? '',
        year: map.year ?? '',
        time: `${map.hour}.${map.minute}`,
    };
}

/** `17 Nov 2026 14.30` in the given zone. */
export function dateTime(value: string | Date, zone: Iana): string {
    const p = parts(value, zone);
    return `${p.day} ${p.month} ${p.year} ${p.time}`;
}

/** `17 Nov 2026`. */
export function dateOnly(value: string | Date, zone: Iana): string {
    const p = parts(value, zone);
    return `${p.day} ${p.month} ${p.year}`;
}

/** `14.30`. */
export function timeOnly(value: string | Date, zone: Iana): string {
    return parts(value, zone).time;
}

/** `Rp12.000`. */
export function rupiah(value: number | string): string {
    const amount = Math.round(Number(value));
    return `Rp${amount.toLocaleString('id-ID').replace(/,/g, '.')}`;
}

/** `5 jam`, `2 hari`, `30 menit` between two instants. */
export function waited(from: string, now: string): string {
    const minutes = Math.max(0, Math.floor((new Date(now).getTime() - new Date(from).getTime()) / 60000));
    if (minutes < 60) return `${minutes} menit`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours} jam`;
    return `${Math.floor(hours / 24)} hari`;
}

export function hoursBetween(from: string, now: string): number {
    return (new Date(now).getTime() - new Date(from).getTime()) / 3600000;
}

export const statusLabels: Record<VerificationStatus, string> = {
    MENUNGGU_VERIFIKASI: 'Menunggu verifikasi',
    TERVERIFIKASI: 'Terverifikasi',
    DITOLAK: 'Ditolak',
    NONAKTIF: 'Nonaktif',
};

export const statusColors: Record<VerificationStatus, 'kuning' | 'hijau' | 'merah'> = {
    MENUNGGU_VERIFIKASI: 'kuning',
    TERVERIFIKASI: 'hijau',
    DITOLAK: 'merah',
    NONAKTIF: 'merah',
};

export const sellerTypeLabels: Record<SellerType, string> = {
    KELILING: 'Keliling',
    MANGKAL: 'Mangkal',
    KEDUANYA: 'Keliling & mangkal',
};

export const channelLabels: Record<RegistrationChannel, string> = {
    ADMIN: 'Didaftarkan Admin',
    MANDIRI: 'Daftar sendiri',
};

export const roleLabels = {
    SUPER_ADMIN: 'Super Admin',
    ADMIN: 'Admin',
} as const;

export const zoneOptions: { value: Iana; label: string; hint: string }[] = [
    { value: 'Asia/Jakarta', label: 'WIB', hint: 'Sumatra, Jawa, Kalimantan Barat & Tengah' },
    { value: 'Asia/Makassar', label: 'WITA', hint: 'Bali, NTB, NTT, Kalimantan Selatan, Timur & Utara, Sulawesi' },
    { value: 'Asia/Jayapura', label: 'WIT', hint: 'Maluku, Papua' },
];

export function zoneLabel(iana: Iana): string {
    return zoneOptions.find((zone) => zone.value === iana)?.label ?? 'WIB';
}

import { dateOnly, dateTime, timeOnly } from '@/lib/format';
import type { Iana } from '@/types';

/* ---------- Harga ---------- */

/** Digits only, thousands shown while typing: `15000` → `15.000`. */
export function priceInput(text: string): string {
    const digits = text
        .replace(/\D/g, '')
        .replace(/^0+(?=\d)/, '')
        .slice(0, 9);
    return digits.replace(/\B(?=(\d{3})+(?!\d))/g, '.');
}

export function priceValue(text: string): number | null {
    const digits = text.replace(/\D/g, '');
    return digits === '' ? null : Number(digits);
}

/** KPT-168: "Maksud Anda Rp5.000?" for 1–99 (a forgotten "000"). Never applied automatically. */
export function priceSuggestion(text: string): number | null {
    const value = priceValue(text);
    return value !== null && value > 0 && value < 100 ? value * 1000 : null;
}

export const UNIT_SUGGESTIONS = ['porsi', 'mangkuk', 'gelas', 'biji', 'bungkus', 'tusuk', 'ikat', 'kg'];

/* ---------- Hari & jam ---------- */

export const DAYS = [
    { n: 1, short: 'Sen', long: 'Senin' },
    { n: 2, short: 'Sel', long: 'Selasa' },
    { n: 3, short: 'Rab', long: 'Rabu' },
    { n: 4, short: 'Kam', long: 'Kamis' },
    { n: 5, short: 'Jum', long: 'Jumat' },
    { n: 6, short: 'Sab', long: 'Sabtu' },
    { n: 7, short: 'Min', long: 'Minggu' },
];

export const dayLong = (n: number) => DAYS[(n - 1 + 7) % 7]?.long ?? '';
export const nextDay = (n: number) => (n % 7) + 1;

/** `1600`, `16`, `16.00`, `16:00`, `6.5` → `16.00` / `06.05`; `null` when it is not a time. */
export function normalizeTime(text: string): string | null {
    const value = text.trim();
    if (value === '') return null;
    let hours: number;
    let minutes: number;
    const sep = value.match(/^(\d{1,2})[.:,](\d{1,2})$/);
    if (sep) {
        hours = Number(sep[1]);
        minutes = Number(sep[2]);
    } else if (/^\d{1,4}$/.test(value)) {
        if (value.length <= 2) {
            hours = Number(value);
            minutes = 0;
        } else {
            hours = Number(value.slice(0, value.length - 2));
            minutes = Number(value.slice(-2));
        }
    } else {
        return null;
    }
    if (hours > 23 || minutes > 59) return null;
    return `${String(hours).padStart(2, '0')}.${String(minutes).padStart(2, '0')}`;
}

export const minutesOf = (time: string) => {
    const [h, m] = time.split(/[.:]/).map(Number);
    return (h ?? 0) * 60 + (m ?? 0);
};

/** `HH:MM` from the server → `HH.MM`. */
export const clock = (time: string) => time.replace(':', '.');

/** KPT-142: the row ends on the next day. */
export const crossesMidnight = (start: string, end: string) => minutesOf(end) <= minutesOf(start);

/** "selesai Minggu 02.00" (one day) or "selesai keesokan harinya 02.00". */
export function nightLabel(days: number[], end: string): string {
    const when = days.length === 1 && days[0] !== undefined ? dayLong(nextDay(days[0])) : 'keesokan harinya';
    return `selesai ${when} ${clock(end)}`;
}

/** Week minutes covered by a row (Mon 00.00 = 0), split at the week boundary. */
export function weekRanges(days: number[], start: string, end: string): [number, number][] {
    const s = minutesOf(start);
    let e = minutesOf(end);
    if (e <= s) e += 24 * 60;
    const week = 7 * 24 * 60;
    const out: [number, number][] = [];
    for (const day of days) {
        const from = (day - 1) * 24 * 60 + s;
        const to = (day - 1) * 24 * 60 + e;
        if (to > week) {
            out.push([from, week], [0, to - week]);
        } else {
            out.push([from, to]);
        }
    }
    return out;
}

export function rangesOverlap(a: [number, number][], b: [number, number][]): boolean {
    return a.some(([as, ae]) => b.some(([bs, be]) => as < be && bs < ae));
}

/* ---------- Koordinat ---------- */

export interface Point {
    lat: number;
    lng: number;
}

const valid = (lat: number, lng: number): Point | null =>
    Number.isFinite(lat) &&
    Number.isFinite(lng) &&
    Math.abs(lat) <= 90 &&
    Math.abs(lng) <= 180 &&
    !(lat === 0 && lng === 0)
        ? { lat, lng }
        : null;

/**
 * `-7,7712, 110,3778`, `-7.7712,110.3778`, `-7.7712 110.3778`, or a Google Maps link with coordinates
 * (`@lat,lng`, `q=lat,lng`, `!3dlat!4dlng`, `ll=`). Parsed in the browser — no geocoding (KPT-148).
 */
export function parseCoordinates(text: string): Point | null {
    const value = text.trim();
    if (value === '') return null;
    if (/https?:|maps|goo\.gl/i.test(value)) {
        const patterns = [
            /!3d(-?\d+(?:\.\d+)?)!4d(-?\d+(?:\.\d+)?)/,
            /@(-?\d+(?:\.\d+)?),(-?\d+(?:\.\d+)?)/,
            /[?&](?:q|query|ll|destination|center)=(-?\d+(?:\.\d+)?)(?:,|%2C)\s*(-?\d+(?:\.\d+)?)/i,
        ];
        for (const pattern of patterns) {
            const match = value.match(pattern);
            if (match) return valid(Number(match[1]), Number(match[2]));
        }
        return null;
    }
    const comma = value.match(/^(-?\d+),(\d+)\s*[,;]\s*(-?\d+),(\d+)$/);
    if (comma) return valid(Number(`${comma[1]}.${comma[2]}`), Number(`${comma[3]}.${comma[4]}`));
    const parts = value.split(/[\s,;]+/).filter(Boolean);
    if (parts.length !== 2) return null;
    return valid(Number(parts[0]), Number(parts[1]));
}

/** `-7,7712, 110,3778` (Indonesian decimal comma). */
export const coordText = (point: Point) =>
    `${point.lat.toFixed(6).replace('.', ',')}, ${point.lng.toFixed(6).replace('.', ',')}`;

export function distanceM(a: Point, b: Point): number {
    const rad = Math.PI / 180;
    const dLat = (b.lat - a.lat) * rad;
    const dLng = (b.lng - a.lng) * rad;
    const h = Math.sin(dLat / 2) ** 2 + Math.cos(a.lat * rad) * Math.cos(b.lat * rad) * Math.sin(dLng / 2) ** 2;
    return 2 * 6371000 * Math.asin(Math.sqrt(h));
}

/** Plain Google Maps link (no API key) for the Admin to check a point. */
export const mapsLink = (point: Point) =>
    `https://www.google.com/maps/search/?api=1&query=${point.lat.toFixed(6)},${point.lng.toFixed(6)}`;

/* ---------- Waktu relatif (zona lapak) ---------- */

function localDayKey(value: string | Date, zone: Iana): string {
    return new Intl.DateTimeFormat('en-CA', {
        timeZone: zone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    }).format(typeof value === 'string' ? new Date(value) : value);
}

const WEEKDAYS = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'];

function weekdayShort(value: string, zone: Iana): string {
    const name = new Intl.DateTimeFormat('en-US', { timeZone: zone, weekday: 'short' }).format(new Date(value));
    const index = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'].indexOf(name);
    return WEEKDAYS[index] ?? '';
}

export function isToday(value: string, zone: Iana, now: Date = new Date()): boolean {
    return localDayKey(value, zone) === localDayKey(now, zone);
}

/** "Hari ini" / "Kam 31 Des" (W05 sessions, W14 "terakhir dipakai"). */
export function dayName(value: string, zone: Iana, now: Date = new Date()): string {
    if (isToday(value, zone, now)) return 'Hari ini';
    const yesterday = new Date(now.getTime() - 86400000);
    if (localDayKey(value, zone) === localDayKey(yesterday, zone)) return 'Kemarin';
    const date = dateOnly(value, zone);
    const year = date.slice(-4);
    const sameYear = year === localDayKey(now, zone).slice(0, 4);
    return `${weekdayShort(value, zone)} ${sameYear ? date.slice(0, -5) : date}`;
}

/** "Hari ini · 14.32" or "17 Nov 2026 14.30" (change logs). The zone label is added by the caller. */
export function whenShort(value: string, zone: Iana, now: Date = new Date()): string {
    return isToday(value, zone, now) ? `Hari ini · ${timeOnly(value, zone)}` : dateTime(value, zone);
}

/** "8 j 18 m". */
export function durationShort(minutes: number): string {
    const h = Math.floor(minutes / 60);
    const m = minutes % 60;
    return h > 0 ? `${h} j ${m} m` : `${m} m`;
}

/** "8 jam 18 menit". */
export function durationLong(minutes: number): string {
    const h = Math.floor(minutes / 60);
    const m = minutes % 60;
    return h > 0 ? `${h} jam ${m} menit` : `${m} menit`;
}

export const minutesSince = (value: string, now: Date = new Date()) =>
    Math.max(0, Math.floor((now.getTime() - new Date(value).getTime()) / 60000));

/* ---------- File foto ---------- */

export const PHOTO_TYPES = ['image/jpeg', 'image/png', 'image/webp'];
export const PHOTO_MAX_BYTES = 5 * 1024 * 1024;

/** Browser-side check before upload (AT2-09; the server checks again). */
export function photoProblem(file: File): string | null {
    if (!PHOTO_TYPES.includes(file.type)) return `${file.name} bukan foto JPG, PNG, atau WEBP.`;
    if (file.size > PHOTO_MAX_BYTES) return `${file.name} lebih dari 5 MB. Pilih foto lain atau perkecil dulu.`;
    return null;
}

/** First Inertia error message whose key starts with `prefix`. */
export function errorsUnder(errors: Record<string, string | undefined>, prefix: string): string | undefined {
    const key = Object.keys(errors).find((name) => name === prefix || name.startsWith(`${prefix}.`));
    return key ? errors[key] : undefined;
}

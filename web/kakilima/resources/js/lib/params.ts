import { rupiah } from '@/lib/format';

export type ValueType = 'INT' | 'DECIMAL' | 'MONEY' | 'PERCENT' | 'DAY_TIME' | 'TIME' | 'TEXT';

export type ParamValue = number | string | { days_before: number; time: string } | null;

const decimal = (value: number) => String(value).replace('.', ',');
const clock = (value: string) => value.replace(':', '.');

/** `30 detik`, `Rp2.000`, `10%`, `H-1 20.00`, `0,5 km`. */
export function paramText(type: ValueType, value: ParamValue, unit: string | null): string {
    if (value === null || value === undefined) return '—';
    if (typeof value === 'object') return `H-${value.days_before} ${clock(value.time)}`;
    if (type === 'TEXT') return String(value);
    if (type === 'TIME') return clock(String(value));
    if (type === 'MONEY') return rupiah(Number(value));
    if (type === 'PERCENT') return `${decimal(Number(value))}%`;
    const number = typeof value === 'number' ? decimal(value) : String(value);
    return unit ? `${number} ${unit}` : number;
}

/** Range column: `15–120 · per 5`. */
export function rangeText(type: ValueType, min: ParamValue, max: ParamValue, step: number | null): string {
    if (type === 'TEXT') return 'Nomor E.164 valid';
    if (min === null || max === null) return '—';
    const range = `${paramText(type, min, null)}–${paramText(type, max, null)}`;
    const per = step && type !== 'DAY_TIME' && type !== 'TIME' ? ` · per ${decimal(step)}` : '';
    return `${range}${per}`;
}

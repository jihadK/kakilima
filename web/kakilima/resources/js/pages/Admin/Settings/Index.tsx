import { Form, Link } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import SearchInput from '@/components/SearchInput';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { paramText, rangeText, type ParamValue, type ValueType } from '@/lib/params';
import type { Zone } from '@/types';

interface Param {
    id: number;
    code: string;
    label: string;
    description: string | null;
    value_type: ValueType;
    value: ParamValue;
    default_value: ParamValue;
    min: ParamValue;
    max: ParamValue;
    step: number | null;
    unit: string | null;
    range_message: string | null;
    is_contact: boolean;
    changed: boolean;
    last_change: { admin_name: string; at: string } | null;
}

interface Group {
    code: string;
    label: string;
    local_time: boolean;
    items: Param[];
}

interface Props {
    groups: Group[];
    can_edit: boolean;
    zone: Zone;
}

function dayOptions(param: Param): number[] {
    const days = [param.min, param.max].map((v) => (typeof v === 'object' && v ? v.days_before : null));
    if (days[0] === null || days[1] === null) return [0, 1, 2, 3, 4, 5, 6, 7];
    const [from, to] = [Math.min(days[0], days[1]), Math.max(days[0], days[1])];
    return Array.from({ length: to - from + 1 }, (_, i) => from + i);
}

function timeStep(param: Param): number {
    return (param.step ?? 15) * 60;
}

function inputValue(param: Param): string {
    if (param.is_contact || param.value === null || typeof param.value === 'object') return '';
    return String(param.value).replace('.', ',');
}

function EditDialog({ param, onClose }: { param: Param | null; onClose: () => void }) {
    const [acknowledged, setAcknowledged] = useState(false);

    return (
        <Modal open={param !== null} title={param ? `Ubah: ${param.label}` : ''} onClose={onClose} wide>
            {param && (
                <Form
                    action={`/admin/settings/${param.id}`}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => {
                        setAcknowledged(false);
                        onClose();
                    }}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing, setError }) => (
                        <>
                            <div className="-mt-3 font-mono text-cap text-muted">{param.code}</div>
                            <div className="grid grid-cols-3 gap-2.5 rounded-lg bg-surface-2 p-3.5 text-sm">
                                <div>
                                    <span className="block text-cap text-muted">Nilai sekarang</span>
                                    <b>{paramText(param.value_type, param.value, param.unit)}</b>
                                </div>
                                <div>
                                    <span className="block text-cap text-muted">Rentang</span>
                                    <b>{rangeText(param.value_type, param.min, param.max, param.step)}</b>
                                </div>
                                <div>
                                    <span className="block text-cap text-muted">Nilai awal</span>
                                    <b>{paramText(param.value_type, param.default_value, param.unit)}</b>
                                </div>
                            </div>
                            {param.description && <p className="m-0 text-sm text-muted">{param.description}</p>}

                            {param.value_type === 'DAY_TIME' ? (
                                <div className="flex flex-wrap gap-3">
                                    <div>
                                        <label className="field-label" htmlFor="days_before">
                                            Hari sebelum
                                        </label>
                                        <select
                                            id="days_before"
                                            name="days_before"
                                            className="inp w-auto min-w-[120px]"
                                            defaultValue={
                                                typeof param.value === 'object' && param.value
                                                    ? param.value.days_before
                                                    : 1
                                            }
                                        >
                                            {dayOptions(param).map((day) => (
                                                <option key={day} value={day}>
                                                    H-{day}
                                                </option>
                                            ))}
                                        </select>
                                    </div>
                                    <div>
                                        <label className="field-label" htmlFor="time">
                                            Jam (setempat lapak)
                                        </label>
                                        <input
                                            id="time"
                                            name="time"
                                            type="time"
                                            step={timeStep(param)}
                                            className={`inp w-auto ${errors.time ? 'err' : ''}`}
                                            defaultValue={
                                                typeof param.value === 'object' && param.value ? param.value.time : ''
                                            }
                                        />
                                    </div>
                                    <div className="basis-full">
                                        <FieldError message={errors.time} />
                                    </div>
                                </div>
                            ) : param.value_type === 'TIME' ? (
                                <div>
                                    <label className="field-label" htmlFor="time">
                                        Jam baru (setempat lapak)
                                    </label>
                                    <input
                                        id="time"
                                        name="time"
                                        type="time"
                                        step={timeStep(param)}
                                        className={`inp w-auto ${errors.time ? 'err' : ''}`}
                                        defaultValue={typeof param.value === 'string' ? param.value : ''}
                                    />
                                    <FieldError message={errors.time} />
                                </div>
                            ) : (
                                <div>
                                    <label className="field-label" htmlFor="value">
                                        {param.is_contact ? 'Nomor WhatsApp baru' : 'Nilai baru'}
                                    </label>
                                    <div className={`affix max-w-[260px] ${errors.value ? 'err' : ''}`}>
                                        {param.value_type === 'MONEY' && <span>Rp</span>}
                                        <input
                                            id="value"
                                            name="value"
                                            inputMode={param.is_contact ? 'tel' : 'decimal'}
                                            maxLength={40}
                                            className="inp"
                                            defaultValue={inputValue(param)}
                                            onChange={() => errors.value && setError('value', '')}
                                        />
                                        {param.value_type === 'PERCENT' && <span>%</span>}
                                        {param.unit &&
                                            param.value_type !== 'MONEY' &&
                                            param.value_type !== 'PERCENT' && <span>{param.unit}</span>}
                                    </div>
                                    {param.range_message && !errors.value && (
                                        <div className="hint">{param.range_message}</div>
                                    )}
                                    <FieldError message={errors.value} />
                                </div>
                            )}

                            <div>
                                <label className="field-label" htmlFor="reason">
                                    Alasan perubahan <span className="text-danger">*</span>
                                </label>
                                <textarea
                                    id="reason"
                                    name="reason"
                                    maxLength={255}
                                    required
                                    className={`inp ${errors.reason ? 'err' : ''}`}
                                />
                                <FieldError message={errors.reason} />
                            </div>
                            <label className="flex cursor-pointer items-start gap-2.5 text-sm">
                                <input
                                    type="checkbox"
                                    name="acknowledged"
                                    checked={acknowledged}
                                    onChange={(event) => setAcknowledged(event.target.checked)}
                                    className="mt-0.5 size-[18px] shrink-0 accent-primary"
                                />
                                <span>
                                    Saya paham perubahan ini <b>berlaku untuk transaksi baru</b>; pesanan yang sedang
                                    berjalan tetap memakai nilai lama.
                                </span>
                            </label>
                            <FieldError message={errors.acknowledged} />
                            <div className="flex justify-end gap-2.5">
                                <button type="button" className="btn btn-ghost" onClick={onClose}>
                                    Batal
                                </button>
                                <button
                                    type="submit"
                                    className="btn btn-primary"
                                    disabled={processing || !acknowledged}
                                >
                                    {processing && <span className="spin" />}
                                    Simpan
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            )}
        </Modal>
    );
}

export default function SettingsIndex({ groups, can_edit, zone }: Props) {
    const [search, setSearch] = useState('');
    const [editing, setEditing] = useState<Param | null>(null);
    const total = groups.reduce((sum, group) => sum + group.items.length, 0);

    const shown = useMemo(() => {
        const term = search.trim().toLowerCase();
        if (!term) return groups;
        return groups
            .map((group) => ({
                ...group,
                items: group.items.filter(
                    (item) => item.label.toLowerCase().includes(term) || item.code.includes(term),
                ),
            }))
            .filter((group) => group.items.length > 0);
    }, [groups, search]);

    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Pengaturan Sistem' }]}>
            <PageHeader
                title="Pengaturan Sistem"
                sub={`${total} parameter · perubahan berlaku untuk transaksi baru`}
                actions={
                    <Link href="/admin/settings/history" className="btn btn-ghost">
                        <Icon name="history" size="sm" />
                        Riwayat perubahan
                    </Link>
                }
            />
            {!can_edit && (
                <div className="banner info mb-4">
                    <Icon name="lock" />
                    <div>
                        <b>Hanya bisa dilihat</b>
                        Perubahan parameter hanya oleh Super Admin.
                    </div>
                </div>
            )}
            <div className="mb-3.5 flex flex-wrap gap-2.5">
                <SearchInput value={search} onChange={setSearch} placeholder="Cari parameter" />
            </div>

            <div className="flex flex-col gap-3">
                {shown.map((group) => (
                    <details key={group.code} open={group.code !== 'kontak' || search !== ''} className="group">
                        <summary className="flex cursor-pointer list-none items-center gap-2 py-1.5 text-title font-extrabold">
                            <Icon name="chev-right" size="sm" className="transition-transform group-open:rotate-90" />
                            {group.label}
                            <small className="text-sm font-semibold text-muted">
                                {group.items.length} parameter
                                {group.local_time ? ' · jam setempat masing-masing lapak (WIB/WITA/WIT)' : ''}
                            </small>
                        </summary>
                        <div className="card mt-2 overflow-x-auto">
                            <table className="dtable">
                                <thead>
                                    <tr>
                                        <th>Parameter</th>
                                        <th>Nilai berlaku</th>
                                        <th>Rentang</th>
                                        <th>Nilai awal</th>
                                        <th>Terakhir diubah</th>
                                        {can_edit && (
                                            <th>
                                                <span className="sr-only">Aksi</span>
                                            </th>
                                        )}
                                    </tr>
                                </thead>
                                <tbody>
                                    {group.items.map((param) => (
                                        <tr key={param.id}>
                                            <td>
                                                <b>{param.label}</b>
                                                <div className="font-mono text-xs text-muted">{param.code}</div>
                                            </td>
                                            <td className="font-extrabold whitespace-nowrap">
                                                {param.changed && (
                                                    <span
                                                        className="mr-1.5 inline-block size-2 rounded-full bg-primary align-middle"
                                                        title="Berbeda dari nilai awal"
                                                    />
                                                )}
                                                {paramText(param.value_type, param.value, param.unit)}
                                            </td>
                                            <td className="whitespace-nowrap">
                                                {rangeText(param.value_type, param.min, param.max, param.step)}
                                            </td>
                                            <td>
                                                {param.is_contact ? (
                                                    <span className="text-muted">dari .env</span>
                                                ) : (
                                                    paramText(param.value_type, param.default_value, null)
                                                )}
                                            </td>
                                            <td className="whitespace-nowrap">
                                                {param.last_change ? (
                                                    <>
                                                        {param.last_change.admin_name} ·{' '}
                                                        <When at={param.last_change.at} zone={zone} />
                                                    </>
                                                ) : (
                                                    <span className="text-muted">Belum pernah</span>
                                                )}
                                            </td>
                                            {can_edit && (
                                                <td className="text-right">
                                                    <button
                                                        type="button"
                                                        className="btn btn-ghost btn-sm"
                                                        onClick={() => setEditing(param)}
                                                    >
                                                        Ubah
                                                    </button>
                                                </td>
                                            )}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    </details>
                ))}
            </div>
            {can_edit && <EditDialog param={editing} onClose={() => setEditing(null)} />}
        </AdminLayout>
    );
}

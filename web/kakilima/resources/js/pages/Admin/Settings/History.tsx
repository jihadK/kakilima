import EmptyState from '@/components/EmptyState';
import Pagination from '@/components/Pagination';
import When from '@/components/When';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';
import { useFilters } from '@/lib/filters';
import { paramText, type ParamValue, type ValueType } from '@/lib/params';
import type { Paginator, Zone } from '@/types';

interface HistoryRow {
    id: number;
    code: string;
    label: string;
    value_type: ValueType;
    unit: string | null;
    old_value: ParamValue;
    new_value: ParamValue;
    reason: string;
    admin_name: string;
    created_at: string;
}

interface Props {
    history: Paginator<HistoryRow>;
    filters: { code: string | null; admin: number | null; from: string | null; to: string | null };
    parameters: { code: string; label: string }[];
    admins: { id: number; name: string }[];
    zone: Zone;
}

export default function SettingsHistory({ history, filters, parameters, admins, zone }: Props) {
    const { values, set, reset, active } = useFilters('/admin/settings/history', {
        code: filters.code ?? '',
        admin: filters.admin ? String(filters.admin) : '',
        from: filters.from ?? '',
        to: filters.to ?? '',
    });

    return (
        <AdminLayout
            crumbs={[
                { label: 'Dashboard', href: '/admin' },
                { label: 'Pengaturan Sistem', href: '/admin/settings' },
                { label: 'Riwayat' },
            ]}
        >
            <PageHeader title="Riwayat perubahan parameter" sub="Semua perubahan tercatat dan tidak bisa dihapus" />
            <div className="mb-3.5 flex flex-wrap items-end gap-2.5">
                <select
                    className="inp w-auto min-w-[200px]"
                    aria-label="Parameter"
                    value={values.code}
                    onChange={(event) => set('code', event.target.value)}
                >
                    <option value="">Semua parameter</option>
                    {parameters.map((parameter) => (
                        <option key={parameter.code} value={parameter.code}>
                            {parameter.label}
                        </option>
                    ))}
                </select>
                <select
                    className="inp w-auto min-w-[170px]"
                    aria-label="Admin"
                    value={values.admin}
                    onChange={(event) => set('admin', event.target.value)}
                >
                    <option value="">Semua Admin</option>
                    {admins.map((admin) => (
                        <option key={admin.id} value={admin.id}>
                            {admin.name}
                        </option>
                    ))}
                </select>
                <label className="flex items-center gap-2 text-sm font-semibold text-muted">
                    Dari
                    <input
                        type="date"
                        className="inp w-auto"
                        value={values.from}
                        max={values.to || undefined}
                        onChange={(event) => set('from', event.target.value)}
                    />
                </label>
                <label className="flex items-center gap-2 text-sm font-semibold text-muted">
                    Sampai
                    <input
                        type="date"
                        className="inp w-auto"
                        value={values.to}
                        min={values.from || undefined}
                        onChange={(event) => set('to', event.target.value)}
                    />
                </label>
                <span className="text-cap text-muted">Tanggal dalam zona {zone.label}</span>
            </div>
            <div className="card">
                {history.data.length === 0 ? (
                    <EmptyState
                        title="Belum ada perubahan"
                        action={
                            active && (
                                <button type="button" className="btn btn-ghost btn-sm" onClick={reset}>
                                    Hapus filter
                                </button>
                            )
                        }
                    >
                        Semua parameter masih memakai nilai awal pada rentang ini.
                    </EmptyState>
                ) : (
                    <>
                        <div className="overflow-x-auto">
                            <table className="dtable">
                                <thead>
                                    <tr>
                                        <th>Waktu</th>
                                        <th>Parameter</th>
                                        <th>Lama → Baru</th>
                                        <th>Alasan</th>
                                        <th>Admin</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {history.data.map((row) => (
                                        <tr key={row.id}>
                                            <td>
                                                <When at={row.created_at} zone={zone} />
                                            </td>
                                            <td>
                                                <b>{row.label}</b>
                                                <div className="font-mono text-xs text-muted">{row.code}</div>
                                            </td>
                                            <td className="whitespace-nowrap">
                                                {paramText(row.value_type, row.old_value, row.unit)} →{' '}
                                                <b>{paramText(row.value_type, row.new_value, row.unit)}</b>
                                            </td>
                                            <td className="min-w-[220px]">{row.reason}</td>
                                            <td>{row.admin_name}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                        <Pagination page={history} />
                    </>
                )}
            </div>
        </AdminLayout>
    );
}

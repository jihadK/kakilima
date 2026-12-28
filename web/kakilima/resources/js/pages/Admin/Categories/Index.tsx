import { Form, router } from '@inertiajs/react';
import { useEffect, useState, type KeyboardEvent } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import Modal from '@/components/Modal';
import Switch from '@/components/Switch';
import AdminLayout, { PageHeader } from '@/layouts/AdminLayout';

interface Category {
    id: number;
    name: string;
    slug: string;
    icon_url: string | null;
    sort_order: number;
    is_active: boolean;
    seller_count: number;
}

type Editing = { mode: 'create' } | { mode: 'edit'; category: Category };

function CategoryDialog({ editing, onClose }: { editing: Editing | null; onClose: () => void }) {
    const category = editing?.mode === 'edit' ? editing.category : null;
    const [active, setActive] = useState(true);
    const [icon, setIcon] = useState<string | null>(null);

    useEffect(() => {
        setActive(category?.is_active ?? true);
        setIcon(category?.icon_url ?? null);
    }, [editing, category]);

    return (
        <Modal open={editing !== null} title={category ? 'Ubah kategori' : 'Tambah kategori'} onClose={onClose}>
            {editing && (
                <Form
                    action={category ? `/admin/categories/${category.id}` : '/admin/categories'}
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={onClose}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label className="field-label" htmlFor="category-name">
                                    Nama <span className="text-danger">*</span>
                                </label>
                                <input
                                    id="category-name"
                                    name="name"
                                    defaultValue={category?.name ?? ''}
                                    maxLength={40}
                                    required
                                    className={`inp ${errors.name ? 'err' : ''}`}
                                />
                                <FieldError message={errors.name} />
                            </div>
                            <div>
                                <span className="field-label">
                                    Ikon <span className="font-semibold text-muted">(opsional)</span>
                                </span>
                                <div className="flex items-center gap-3.5 rounded-lg border-[1.5px] border-dashed border-line-dashed bg-surface-2 p-3">
                                    <span className="grid size-14 shrink-0 place-items-center rounded-md bg-white text-secondary">
                                        {icon ? (
                                            <img src={icon} alt="" className="size-10 object-contain" />
                                        ) : (
                                            <Icon name="tag" />
                                        )}
                                    </span>
                                    <div className="flex flex-col items-start gap-1">
                                        <label htmlFor="category-icon" className="btn btn-ghost btn-sm">
                                            {icon ? 'Ganti' : 'Pilih file'}
                                        </label>
                                        <input
                                            id="category-icon"
                                            name="icon"
                                            type="file"
                                            accept="image/png"
                                            className="sr-only"
                                            onChange={(event) => {
                                                const file = event.target.files?.[0];
                                                if (file) setIcon(URL.createObjectURL(file));
                                            }}
                                        />
                                        <span className="text-cap text-muted">PNG maksimal 200 KB.</span>
                                    </div>
                                </div>
                                <FieldError message={errors.icon} />
                            </div>
                            {active && <input type="hidden" name="is_active" value="on" />}
                            <Switch
                                checked={active}
                                onChange={setActive}
                                label="Aktif (tampil di pilihan pedagang)"
                                showLabel
                            />
                            <div className="flex justify-end gap-2.5">
                                <button type="button" className="btn btn-ghost" onClick={onClose}>
                                    Batal
                                </button>
                                <button type="submit" className="btn btn-primary" disabled={processing}>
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

export default function CategoriesIndex({ categories }: { categories: Category[] }) {
    const [rows, setRows] = useState(categories);
    const [editing, setEditing] = useState<Editing | null>(null);
    const [removing, setRemoving] = useState<Category | null>(null);
    const [dragged, setDragged] = useState<number | null>(null);

    useEffect(() => setRows(categories), [categories]);

    const saveOrder = (next: Category[]) => {
        setRows(next);
        router.post(
            '/admin/categories/order',
            { ids: next.map((row) => row.id) },
            { preserveScroll: true, preserveState: true },
        );
    };

    const move = (from: number, to: number) => {
        if (to < 0 || to >= rows.length || from === to) return;
        const next = [...rows];
        const [item] = next.splice(from, 1);
        if (!item) return;
        next.splice(to, 0, item);
        saveOrder(next);
    };

    const onGripKey = (event: KeyboardEvent<HTMLButtonElement>, index: number) => {
        if (event.key === 'ArrowUp') {
            event.preventDefault();
            move(index, index - 1);
        } else if (event.key === 'ArrowDown') {
            event.preventDefault();
            move(index, index + 1);
        }
    };

    const toggle = (category: Category, active: boolean) => {
        router.post(`/admin/categories/${category.id}/active`, active ? { is_active: true } : {}, {
            preserveScroll: true,
            onSuccess: () => setRemoving(null),
        });
    };

    return (
        <AdminLayout crumbs={[{ label: 'Dashboard', href: '/admin' }, { label: 'Kategori' }]}>
            <PageHeader
                title="Kategori"
                sub={`${rows.length} kategori · geser untuk mengubah urutan di aplikasi`}
                actions={
                    <button type="button" className="btn btn-primary" onClick={() => setEditing({ mode: 'create' })}>
                        <Icon name="plus" size="sm" />
                        Tambah Kategori
                    </button>
                }
            />
            <div className="card overflow-x-auto">
                <table className="dtable">
                    <thead>
                        <tr>
                            <th className="w-11">
                                <span className="sr-only">Geser</span>
                            </th>
                            <th>Urutan</th>
                            <th>Nama</th>
                            <th className="text-right">Jumlah lapak</th>
                            <th>Aktif</th>
                            <th>
                                <span className="sr-only">Aksi</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows.map((category, index) => (
                            <tr
                                key={category.id}
                                draggable
                                onDragStart={() => setDragged(index)}
                                onDragOver={(event) => event.preventDefault()}
                                onDrop={() => {
                                    if (dragged !== null) move(dragged, index);
                                    setDragged(null);
                                }}
                                onDragEnd={() => setDragged(null)}
                                className={dragged === index ? 'opacity-50' : ''}
                            >
                                <td>
                                    <button
                                        type="button"
                                        className="grid size-9 cursor-grab place-items-center rounded-sm border-0 bg-transparent text-muted hover:bg-surface-2"
                                        aria-label={`Ubah urutan ${category.name}. Pakai panah atas atau bawah.`}
                                        onKeyDown={(event) => onGripKey(event, index)}
                                    >
                                        <Icon name="grip" size="sm" />
                                    </button>
                                </td>
                                <td>{index + 1}</td>
                                <td>
                                    <div className="flex items-center gap-2.5">
                                        <span className="grid size-9 shrink-0 place-items-center rounded-sm bg-surface-2 text-secondary">
                                            {category.icon_url ? (
                                                <img src={category.icon_url} alt="" className="size-6 object-contain" />
                                            ) : (
                                                <Icon name="tag" size="sm" />
                                            )}
                                        </span>
                                        <div>
                                            <b>{category.name}</b>
                                            {category.seller_count === 0 && (
                                                <small className="block text-cap text-muted">Belum dipakai</small>
                                            )}
                                        </div>
                                    </div>
                                </td>
                                <td className="text-right">{category.seller_count.toLocaleString('id-ID')}</td>
                                <td>
                                    <Switch
                                        checked={category.is_active}
                                        onChange={(value) => toggle(category, value)}
                                        label={`Aktifkan ${category.name}`}
                                    />
                                </td>
                                <td className="text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className="btn-link"
                                        onClick={() => setEditing({ mode: 'edit', category })}
                                    >
                                        Ubah
                                    </button>{' '}
                                    <button
                                        type="button"
                                        className="btn-link danger"
                                        onClick={() => setRemoving(category)}
                                    >
                                        Hapus
                                    </button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <CategoryDialog editing={editing} onClose={() => setEditing(null)} />

            <Modal
                open={removing !== null}
                title={
                    removing && removing.seller_count > 0
                        ? 'Kategori tidak bisa dihapus'
                        : `Hapus ${removing?.name ?? ''}?`
                }
                onClose={() => setRemoving(null)}
                footer={
                    removing && removing.seller_count > 0 ? (
                        <>
                            <button type="button" className="btn btn-ghost" onClick={() => setRemoving(null)}>
                                Tutup
                            </button>
                            {removing.is_active && (
                                <button
                                    type="button"
                                    className="btn btn-danger-outline"
                                    onClick={() => toggle(removing, false)}
                                >
                                    Nonaktifkan
                                </button>
                            )}
                        </>
                    ) : (
                        <>
                            <button type="button" className="btn btn-ghost" onClick={() => setRemoving(null)}>
                                Batal
                            </button>
                            <button
                                type="button"
                                className="btn btn-danger"
                                onClick={() =>
                                    removing &&
                                    router.delete(`/admin/categories/${removing.id}`, {
                                        preserveScroll: true,
                                        onFinish: () => setRemoving(null),
                                    })
                                }
                            >
                                Hapus
                            </button>
                        </>
                    )
                }
            >
                {removing && removing.seller_count > 0 ? (
                    <p className="m-0 text-sm text-muted">
                        <b className="text-ink">{removing.name}</b> dipakai{' '}
                        {removing.seller_count.toLocaleString('id-ID')} lapak. Nonaktifkan saja: kategori hilang dari
                        pilihan baru, lapak yang ada tetap tampil.
                    </p>
                ) : (
                    <p className="m-0 text-sm text-muted">Kategori belum dipakai lapak mana pun dan akan dihapus.</p>
                )}
            </Modal>
        </AdminLayout>
    );
}

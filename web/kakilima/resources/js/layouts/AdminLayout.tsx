import { Link, usePage } from '@inertiajs/react';
import { Fragment, useState, type ReactNode } from 'react';

import Icon, { type IconName } from '@/components/Icon';
import Toast from '@/components/Toast';
import { roleLabels } from '@/lib/format';

import ilustrasi from '../../images/ilustrasi-gerobak.svg';

export interface Crumb {
    label: string;
    href?: string;
}

interface Props {
    children: ReactNode;
    crumbs?: Crumb[];
    /** Right column — only the Dashboard uses it (mockup W02). */
    aside?: ReactNode;
}

interface MenuLink {
    label: string;
    href: string;
    icon?: IconName;
    match: (path: string) => boolean;
    badge?: number;
}

interface MenuGroup {
    label: string;
    icon: IconName;
    id: string;
    children: MenuLink[];
}

type MenuEntry = MenuLink | MenuGroup;

const starts = (prefix: string) => (path: string) => path === prefix || path.startsWith(`${prefix}/`);

function isGroup(entry: MenuEntry): entry is MenuGroup {
    return 'children' in entry;
}

function NavLink({ item, sub = false }: { item: MenuLink; sub?: boolean }) {
    const path = usePage().url.split('?')[0] ?? '';
    const active = item.match(path);
    return (
        <Link
            href={item.href}
            className={`nav-item ${active ? 'active' : ''}`}
            aria-current={active ? 'page' : undefined}
            title={sub ? undefined : item.label}
        >
            {!sub && item.icon && <Icon name={item.icon} />}
            <span className="nav-lbl min-w-0 flex-1 truncate">{item.label}</span>
            {item.badge !== undefined && item.badge > 0 && (
                <span className="badge-count" aria-label={`${item.badge} menunggu`}>
                    {item.badge}
                </span>
            )}
        </Link>
    );
}

function NavGroup({ group }: { group: MenuGroup }) {
    const [open, setOpen] = useState(true);
    const path = usePage().url.split('?')[0] ?? '';
    const active = group.children.some((child) => child.match(path));
    const first = group.children[0];
    return (
        <li>
            <button
                type="button"
                className="nav-item nav-group-toggle"
                aria-expanded={open}
                aria-controls={group.id}
                onClick={() => setOpen(!open)}
            >
                <Icon name={group.icon} />
                <span className="nav-lbl min-w-0 flex-1 truncate">{group.label}</span>
                <Icon
                    name="chev-right"
                    size="sm"
                    className={`nav-chev text-muted transition-transform ${open ? 'rotate-90' : ''}`}
                />
            </button>
            {/* Icon mode (≤ 1099 px) has no submenu: the group icon opens its first page. */}
            {first && (
                <Link
                    href={first.href}
                    className={`nav-item nav-group-link ${active ? 'active' : ''}`}
                    aria-current={active ? 'page' : undefined}
                    title={group.label}
                >
                    <Icon name={group.icon} />
                    <span className="nav-lbl">{group.label}</span>
                </Link>
            )}
            {open && (
                <ul
                    id={group.id}
                    className="nav-sub m-0 mt-0.5 mb-1.5 ml-[23px] flex list-none flex-col gap-0.5 border-l-[1.5px] border-line p-0 pl-3"
                >
                    {group.children.map((child) => (
                        <li key={child.href}>
                            <NavLink item={child} sub />
                        </li>
                    ))}
                </ul>
            )}
        </li>
    );
}

function Menu({ entries }: { entries: MenuEntry[] }) {
    return (
        <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {entries.map((entry) =>
                isGroup(entry) ? (
                    <NavGroup key={entry.id} group={entry} />
                ) : (
                    <li key={entry.href}>
                        <NavLink item={entry} />
                    </li>
                ),
            )}
        </ul>
    );
}

export default function AdminLayout({ children, crumbs = [], aside }: Props) {
    const { auth, pending_verifications } = usePage().props;
    const admin = auth.admin;

    // Menus for later plans (pesanan, laporan, …) stay hidden until they ship (AT-27).
    const main: MenuEntry[] = [
        { label: 'Dashboard', href: '/admin', icon: 'dash', match: (path) => path === '/admin' },
        {
            label: 'Pedagang',
            icon: 'store',
            id: 'menu-pedagang',
            children: [
                {
                    label: 'Semua pedagang',
                    href: '/admin/sellers',
                    match: (path) => starts('/admin/sellers')(path) && path !== '/admin/sellers/create',
                },
                {
                    label: 'Daftarkan pedagang',
                    href: '/admin/sellers/create',
                    match: (path) => path === '/admin/sellers/create',
                },
            ],
        },
        {
            label: 'Verifikasi',
            href: '/admin/verifications',
            icon: 'user-check',
            match: starts('/admin/verifications'),
            badge: pending_verifications,
        },
        { label: 'Pengguna', href: '/admin/users', icon: 'users', match: starts('/admin/users') },
        { label: 'Kategori', href: '/admin/categories', icon: 'tag', match: starts('/admin/categories') },
    ];

    const system: MenuEntry[] = [
        {
            label: 'Pengaturan',
            icon: 'sliders',
            id: 'menu-pengaturan',
            children: [
                { label: 'Parameter', href: '/admin/settings', match: (path) => path === '/admin/settings' },
                {
                    label: 'Riwayat perubahan',
                    href: '/admin/settings/history',
                    match: starts('/admin/settings/history'),
                },
            ],
        },
        ...(admin?.is_super
            ? [{ label: 'Akun Admin', href: '/admin/admins', icon: 'shield' as const, match: starts('/admin/admins') }]
            : []),
    ];

    return (
        <div
            className={`grid min-h-screen grid-cols-[var(--spacing-sidebar)_minmax(0,1fr)] max-desk:grid-cols-[var(--spacing-sidebar-mini)_minmax(0,1fr)] ${aside ? 'wide:grid-cols-[var(--spacing-sidebar)_minmax(0,1fr)_var(--spacing-right)]' : ''}`}
        >
            <div className="min-w-0">
                <aside
                    aria-label="Menu admin"
                    className="sb fixed top-5 bottom-5 left-5 z-20 flex w-[calc(var(--spacing-sidebar)-20px)] flex-col overflow-hidden rounded-2xl bg-surface pt-[18px] pb-3.5 shadow-float"
                >
                    <div className="sb-head flex items-center gap-2.5 pr-3.5 pb-3.5 pl-5">
                        <span className="grid size-10 shrink-0 place-items-center rounded-input bg-primary text-white">
                            <Icon name="gerobak" />
                        </span>
                        <span className="sb-brand min-w-0 flex-1 truncate text-[19px] leading-[22px] font-extrabold tracking-[0.3px]">
                            KAKI LIMA
                            <span className="block text-xs leading-[14px] font-semibold tracking-normal text-muted">
                                Portal Admin
                            </span>
                        </span>
                    </div>
                    <nav
                        className="sb-menu min-h-0 flex-1 overflow-x-hidden overflow-y-auto pt-0.5 pr-2 pb-2 pl-3.5"
                        aria-label="Menu utama"
                    >
                        <Menu entries={main} />
                        <div className="sb-sep mx-2 my-3 h-px bg-line" />
                        <Menu entries={system} />
                        <div className="sb-sep mx-2 my-3 h-px bg-line" />
                        <ul className="m-0 list-none p-0">
                            <li>
                                <Link
                                    href="/admin/logout"
                                    method="post"
                                    as="button"
                                    className="nav-item"
                                    title="Keluar"
                                >
                                    <Icon name="logout" />
                                    <span className="nav-lbl min-w-0 flex-1 truncate">Keluar</span>
                                </Link>
                            </li>
                        </ul>
                    </nav>
                    <div className="shrink-0 px-3.5 pt-2">
                        <div className="sb-cta cta-grad hidden flex-col rounded-xl px-4 pt-3 pb-4 text-white [@media(min-height:860px)]:flex">
                            <div className="mb-2 flex h-24 items-end justify-center">
                                <img src={ilustrasi} alt="" className="h-24 w-[133px]" />
                            </div>
                            <h3 className="m-0 text-[17px] leading-[22px] font-extrabold">Daftarkan pedagang baru</h3>
                            <p className="mt-1 mb-3 text-cap opacity-90">
                                Bantu pedagang mulai jualan. Akun langsung terverifikasi.
                            </p>
                            <Link
                                href="/admin/sellers/create"
                                className="btn btn-sm self-start bg-white text-primary-hover"
                            >
                                <Icon name="plus" size="sm" />
                                Daftarkan
                            </Link>
                        </div>
                        <Link
                            href="/admin/sellers/create"
                            className="sb-cta-compact btn btn-primary w-full [@media(min-height:860px)]:hidden"
                        >
                            <Icon name="plus" size="sm" />
                            Daftarkan pedagang
                        </Link>
                        <Link
                            href="/admin/sellers/create"
                            className="sb-cta-mini"
                            aria-label="Daftarkan pedagang baru"
                            title="Daftarkan pedagang baru"
                        >
                            <Icon name="plus" />
                        </Link>
                    </div>
                </aside>
            </div>

            <main className="min-w-0 px-7 pt-5 pb-12">
                {crumbs.length > 0 && (
                    <div className="mb-3.5 flex items-center gap-3">
                        <nav
                            aria-label="Lokasi"
                            className="flex min-w-0 flex-1 flex-wrap items-center gap-1.5 text-sm font-semibold text-muted"
                        >
                            {crumbs.map((crumb, index) => (
                                <Fragment key={`${crumb.label}-${index}`}>
                                    {index > 0 && <Icon name="chev-right" size="xs" />}
                                    {crumb.href ? (
                                        <Link
                                            href={crumb.href}
                                            className="text-primary-hover no-underline hover:underline"
                                        >
                                            {crumb.label}
                                        </Link>
                                    ) : (
                                        <span aria-current="page" className="text-ink">
                                            {crumb.label}
                                        </span>
                                    )}
                                </Fragment>
                            ))}
                        </nav>
                        {admin && (
                            <Link
                                href="/admin/profile"
                                className="flex h-12 items-center gap-2.5 rounded-full bg-white pr-3.5 pl-1.5 no-underline shadow-card"
                            >
                                <span className="avatar-grad grid size-9 place-items-center rounded-full text-cap font-extrabold text-white">
                                    {admin.initials}
                                </span>
                                <span className="text-left text-sm leading-[18px] font-extrabold">
                                    {admin.name}
                                    <span className="block text-xs font-semibold text-muted">
                                        {roleLabels[admin.role]}
                                    </span>
                                </span>
                            </Link>
                        )}
                    </div>
                )}
                {children}
            </main>

            {aside && (
                <aside
                    aria-label="Profil & aktivitas"
                    className="hidden min-w-0 rounded-l-3xl bg-w-bg-2 px-[22px] pt-5 pb-8 wide:block"
                >
                    {aside}
                </aside>
            )}
            <Toast />
        </div>
    );
}

export function PageHeader({
    title,
    sub,
    actions,
    badge,
}: {
    title: string;
    sub?: ReactNode;
    actions?: ReactNode;
    badge?: ReactNode;
}) {
    return (
        <div className="mb-[18px] flex flex-wrap items-end justify-between gap-4">
            <div>
                <div className="flex flex-wrap items-center gap-3">
                    <h1 className="m-0 text-h1 font-extrabold tracking-[-0.3px]">{title}</h1>
                    {badge}
                </div>
                {sub && <div className="mt-0.5 text-sm text-muted">{sub}</div>}
            </div>
            {actions && <div className="flex flex-wrap gap-2.5">{actions}</div>}
        </div>
    );
}

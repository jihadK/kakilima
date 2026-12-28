import { Link } from '@inertiajs/react';

import Icon from '@/components/Icon';
import type { Paginator } from '@/types';

/** Server-side pager. Link labels from the server are never rendered as HTML. */
export default function Pagination<T>({ page }: { page: Paginator<T> }) {
    if (page.total === 0) return null;
    const pages = page.links.slice(1, -1);
    const previous = page.links[0];
    const next = page.links[page.links.length - 1];
    const cell = 'inline-grid h-9 min-w-9 place-items-center rounded-sm px-2 text-sm font-bold no-underline';

    return (
        <nav className="flex flex-wrap items-center justify-between gap-3 pt-4 text-sm text-muted" aria-label="Halaman">
            <span>
                Menampilkan {page.from}–{page.to} dari {page.total.toLocaleString('id-ID')}
            </span>
            {page.last_page > 1 && (
                <div className="flex items-center gap-1">
                    {previous?.url ? (
                        <Link
                            href={previous.url}
                            preserveScroll
                            className={`${cell} text-ink hover:bg-surface-2`}
                            aria-label="Sebelumnya"
                        >
                            <Icon name="chev-left" size="sm" />
                        </Link>
                    ) : (
                        <span className={`${cell} text-disabled`} aria-hidden="true">
                            <Icon name="chev-left" size="sm" />
                        </span>
                    )}
                    {pages.map((link, index) =>
                        link.url === null ? (
                            <span key={`gap-${index}`} className={cell}>
                                …
                            </span>
                        ) : (
                            <Link
                                key={link.url}
                                href={link.url}
                                preserveScroll
                                aria-current={link.active ? 'page' : undefined}
                                className={`${cell} ${link.active ? 'bg-primary text-white' : 'text-ink hover:bg-surface-2'}`}
                            >
                                {link.page ?? '…'}
                            </Link>
                        ),
                    )}
                    {next?.url ? (
                        <Link
                            href={next.url}
                            preserveScroll
                            className={`${cell} text-ink hover:bg-surface-2`}
                            aria-label="Berikutnya"
                        >
                            <Icon name="chev-right" size="sm" />
                        </Link>
                    ) : (
                        <span className={`${cell} text-disabled`} aria-hidden="true">
                            <Icon name="chev-right" size="sm" />
                        </span>
                    )}
                </div>
            )}
        </nav>
    );
}

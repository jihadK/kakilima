import type { ReactNode } from 'react';

import ilustrasi from '../../images/ilustrasi-gerobak.svg';

export default function EmptyState({
    title,
    children,
    action,
}: {
    title: string;
    children?: ReactNode;
    action?: ReactNode;
}) {
    return (
        <div className="flex flex-wrap items-center gap-6 px-2 py-6">
            <img src={ilustrasi} alt="" className="h-[120px] w-auto" />
            <div className="flex max-w-[420px] flex-col items-start gap-2">
                <h3 className="m-0 text-title font-extrabold">{title}</h3>
                {children && <p className="m-0 text-sm text-muted">{children}</p>}
                {action}
            </div>
        </div>
    );
}

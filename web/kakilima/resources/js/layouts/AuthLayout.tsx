import type { ReactNode } from 'react';

import Icon from '@/components/Icon';

import ilustrasi from '../../images/ilustrasi-gerobak.svg';

/** W01 split screen: illustration on the left, form card on the right. */
export default function AuthLayout({ children }: { children: ReactNode }) {
    return (
        <div className="grid min-h-screen tablet:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
            <div className="hero-grad hidden flex-col items-center justify-center gap-4 px-12 text-center tablet:flex">
                <img src={ilustrasi} alt="" className="w-[320px] max-w-full" />
                <h2 className="m-0 max-w-[460px] text-h2 font-extrabold">
                    Bantu pedagang kaki lima ditemukan pembelinya
                </h2>
                <p className="m-0 max-w-[460px] text-muted">
                    Portal Admin KAKI LIMA: verifikasi pedagang, kelola kategori, dan atur aturan sistem.
                </p>
            </div>
            <div className="flex items-center justify-center px-6 py-10">
                <div className="card flex w-full max-w-[440px] flex-col gap-5 p-7">
                    <div className="flex items-center gap-2.5">
                        <span className="grid size-10 place-items-center rounded-input bg-primary text-white">
                            <Icon name="gerobak" />
                        </span>
                        <span className="text-[19px] leading-[22px] font-extrabold tracking-[0.3px]">
                            KAKI LIMA
                            <span className="block text-xs leading-[14px] font-semibold tracking-normal text-muted">
                                Portal Admin
                            </span>
                        </span>
                    </div>
                    {children}
                </div>
            </div>
        </div>
    );
}

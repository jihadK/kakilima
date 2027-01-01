export type Iana = 'Asia/Jakarta' | 'Asia/Makassar' | 'Asia/Jayapura';

export interface Zone {
    iana: Iana;
    label: string;
}

export type AdminRole = 'SUPER_ADMIN' | 'ADMIN';
export type VerificationStatus = 'MENUNGGU_VERIFIKASI' | 'TERVERIFIKASI' | 'DITOLAK' | 'NONAKTIF';
export type SellerType = 'KELILING' | 'MANGKAL' | 'KEDUANYA';
export type RegistrationChannel = 'ADMIN' | 'MANDIRI';
export type SellingStatus = 'OFFLINE' | 'BERJUALAN' | 'ISTIRAHAT';

export interface AuthAdmin {
    id: number;
    name: string;
    initials: string;
    email: string;
    role: AdminRole;
    is_super: boolean;
    zone: Zone;
}

export interface Reason {
    code: string;
    label: string;
}

export interface CategoryOption {
    id: number;
    name: string;
}

export interface PaginatorLink {
    url: string | null;
    label: string;
    page: number | null;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginatorLink[];
}

export interface Toast {
    kind: 'success' | 'error' | 'info';
    message: string;
}

/** Refused PLAN-02 write (SPEC-PLAN-02-admin "Bentuk error"). */
export interface Problem {
    code: string;
    message: string;
}

export interface FlashData {
    toast?: Toast;
    ktp_url?: { seller_id: number; url: string };
    temporary_password?: { title: string; name: string; password: string };
    problem?: Problem;
    created?: { id: number; name: string };
    spot_saved?: {
        id: number;
        warnings: { day: number; other_spot_id: number; other_spot_name: string; message: string }[];
        near_spot_id: number | null;
    };
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: { admin: AuthAdmin | null };
    pending_verifications: number;
    [key: string]: unknown;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: SharedProps;
        flashDataType: FlashData;
        errorValueType: string;
    }
}

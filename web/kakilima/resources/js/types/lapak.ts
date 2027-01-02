import type { Iana, SellerType, VerificationStatus, Zone } from '@/types';

/** `seller` head of W05/W13/W14/W15 (named `lapak` on W05). SPEC-PLAN-02-admin "Kontrak props". */
export interface LapakHeader {
    id: number;
    business_name: string;
    status: VerificationStatus;
    status_label: string;
    zone: Zone;
    selling: null | {
        status: 'BERJUALAN' | 'ISTIRAHAT';
        status_label: string;
        mode: 'KELILING' | 'MANGKAL';
        mode_label: string;
        spot_name: string | null;
    };
    tabs: { products: number; spots: number };
}

export interface AdminMark {
    by: string | null;
    at: string;
}

export interface ChangeLogEntry {
    action: string;
    actor_type: 'ADMIN' | 'USER' | 'SISTEM';
    actor_name: string | null;
    summary: string | null;
    changes: Record<string, unknown> | null;
    created_at: string;
}

export interface NotifyState {
    last_at: string | null;
    next_at: string | null;
    window_minutes: number;
}

export interface ProductPhoto {
    id: number;
    url: string | null;
    thumb_url: string | null;
}

export interface Product {
    id: number;
    name: string;
    price: number;
    price_label: string;
    unit: string | null;
    description: string | null;
    is_available: boolean;
    availability_label: string;
    track_stock: boolean;
    stock_qty: number | null;
    sort_order: number;
    photos: ProductPhoto[];
    hidden_by_admin: null | {
        reason_code: string;
        reason_label: string;
        note: string | null;
        at: string;
        by: string | null;
    };
    updated_by_admin: AdminMark | null;
    created_at: string;
    updated_at: string;
}

export interface ProductSummary {
    total: number;
    available: number;
    unavailable: number;
    hidden_by_admin: number;
    without_photo: number;
    label: string;
}

export interface ScheduleGroup {
    days: number[];
    days_label: string;
    start: string;
    end: string;
    hours_label: string;
    crosses_midnight: boolean;
}

export interface Spot {
    id: number;
    name: string;
    address: string | null;
    landmark: string | null;
    area_code: string | null;
    area_label: string | null;
    custom_area_name: string | null;
    lat: number;
    lng: number;
    photo_url: string | null;
    photo_thumb_url: string | null;
    is_primary: boolean;
    is_current: boolean;
    /** Start of the live mangkal at this spot (ISO UTC) while `is_current`; BUG-017. Older servers omit it. */
    in_use_since?: string | null;
    source: 'ADMIN' | 'PEDAGANG';
    last_used_at: string | null;
    schedules: ScheduleGroup[];
    schedule_label: string;
    has_schedule: boolean;
    updated_by_admin: AdminMark | null;
    created_at: string;
    updated_at: string;
}

export interface AreaHit {
    id: number;
    code: string;
    level: string;
    name: string;
    label: string;
    lat: number;
    lng: number;
    timezone: string;
}

export interface AreaGuess {
    area_code: string;
    area_name: string;
    automatic_name: string;
}

export interface StallSettings {
    business_name: string;
    owner_name: string | null;
    category: { id: number; name: string; is_active: boolean };
    seller_type: SellerType;
    delivery_enabled: boolean;
    delivery_fee: number;
    delivery_radius_km: number | null;
    delivery_radius_default_km: number;
    show_contact: boolean;
    timezone: Iana;
    timezone_label: string;
    timezone_source: 'OTOMATIS' | 'ADMIN';
    stall_photo: {
        url: string | null;
        thumb_url: string | null;
        original_url: string;
        changed: AdminMark | null;
    };
    updated_at: string;
}

export interface CurrentSession {
    session_id: number;
    started_at: string;
    start_mode: string;
    selling_status: 'BERJUALAN' | 'ISTIRAHAT';
    selling_status_label: string;
    selling_mode: 'KELILING' | 'MANGKAL';
    selling_mode_label: string;
    spot: null | { id: number; name: string | null };
    lat: number;
    lng: number;
    accuracy_m: number | null;
    location_at: string;
    last_device: string | null;
    left_spot_at: string | null;
    visible_to_buyers: boolean;
    hidden_reason: null | 'LOKASI_LAMA' | 'BELUM_JAWAB_PINDAH';
    delivery_available_now: boolean;
    auto_end_at: string;
    auto_end_basis: 'LOKASI' | 'JADWAL' | 'MANGKAL_MAKS';
    schedule_end: string | null;
    reminded_at: string | null;
    rules: {
        hide_after_minutes: number;
        left_spot_hide_minutes: number;
        auto_end_minutes: number;
        mangkal_max_hours: number;
        reminder_minutes: number;
    };
}

export interface PastSession {
    id: number;
    started_at: string;
    ended_at: string | null;
    start_mode: string;
    end_reason: string | null;
    ended_by_type: string | null;
    ended_by_name: string | null;
    duration_minutes: number;
    timezone: Iana;
}

export interface SpotsSummary {
    total: number;
    primary: null | { id: number; name: string; schedule_label: string };
    without_schedule: number;
}

import type { RegistrationChannel, SellerType, VerificationStatus, Zone } from '@/types';

export interface SellerDetail {
    id: number;
    business_name: string;
    status: VerificationStatus;
    status_label: string;
    status_reason_code: string | null;
    status_reason_label: string | null;
    status_note: string | null;
    registration_channel: RegistrationChannel;
    seller_type: SellerType;
    category: { id: number; name: string };
    created_at: string;
    submitted_at: string | null;
    verified_at: string | null;
    created_by: string | null;
    delivery_enabled: boolean;
    delivery_fee: number | null;
    delivery_radius_km: number | null;
    show_contact: boolean;
    zone: Zone;
    timezone_source: 'OTOMATIS' | 'ADMIN';
    has_ktp: boolean;
    stall_photo_url: string;
    owner: { id: number; name: string | null; phone_display: string; has_logged_in: boolean; deactivated: boolean };
    spot: { name: string; lat: number | null; lng: number | null } | null;
    whatsapp: { message: string; url: string } | null;
}

export interface HistoryEntry {
    from_status: VerificationStatus | null;
    to_status: VerificationStatus;
    transition_code: string;
    actor_type: string;
    actor_name: string | null;
    reason_code: string | null;
    reason_label: string | null;
    note: string | null;
    created_at: string;
}

export interface AuditEntry {
    action: string;
    actor_type: string;
    actor_name: string | null;
    changes: Record<string, unknown> | null;
    created_at: string;
}

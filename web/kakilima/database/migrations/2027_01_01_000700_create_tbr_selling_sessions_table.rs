//! `tbr_selling_sessions` — satu baris per sesi berjualan S1..S4 (PLAN-02b §5.2, STATUS_FLOW §3).
//!
//! - `ended_at` null = sesi aktif; **satu sesi aktif per lapak** (index unik parsial, AT2-35).
//!   `tbm_seller_profiles.selling_status` tetap sumber kebenaran status (C3-02).
//! - `end_reason` (§4.1, bukan status) dan pelaku S4 `ended_by_type` terisi bersama `ended_at`;
//!   alasan otomatis hanya oleh `SISTEM`, alasan pedagang hanya oleh `PEDAGANG`, Admin hanya `ADMIN`
//!   (`AKUN_NONAKTIF` bebas pelaku). `ended_by_id` = id `tbm_users` (PEDAGANG) / `tbm_admins` (ADMIN),
//!   kosong untuk SISTEM — polimorfik, tanpa FK (sama seperti `tbh_audit_logs`).
//! - `start_lat/lng` boleh dikosongkan job retensi 90 hari (KPT-146); baris sesi tetap untuk laporan.
//! - Index unik `(id, seller_profile_id)` = sasaran FK komposit posisi live & event (data satu lapak).
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbr_selling_sessions (
    id                bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    seller_profile_id bigint        NOT NULL
        REFERENCES tbm_seller_profiles (id) ON DELETE RESTRICT,
    started_at        timestamptz   NOT NULL DEFAULT now(),
    start_lat         numeric(10,7) NULL,
    start_lng         numeric(10,7) NULL,
    start_mode        varchar(10)   NOT NULL,
    ended_at          timestamptz   NULL,
    end_reason        varchar(30)   NULL,
    ended_by_type     varchar(10)   NULL,
    ended_by_id       bigint        NULL,
    timezone          varchar(32)   NOT NULL,
    created_at        timestamptz   NOT NULL DEFAULT now(),
    updated_at        timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT tbr_selling_sessions_start_mode_check CHECK (start_mode IN ('KELILING', 'MANGKAL')),
    CONSTRAINT tbr_selling_sessions_start_position_check CHECK (
        (start_lat IS NULL AND start_lng IS NULL)
        OR (start_lat BETWEEN -90 AND 90 AND start_lng BETWEEN -180 AND 180)
    ),
    CONSTRAINT tbr_selling_sessions_end_reason_check CHECK (end_reason IS NULL OR end_reason IN (
        'PEDAGANG', 'PINDAH_TEMPAT_BERHENTI',
        'AUTO_TANPA_LOKASI', 'AUTO_JADWAL_SELESAI', 'AUTO_MANGKAL_MAKS',
        'ADMIN_NONAKTIF', 'AKUN_NONAKTIF', 'ADMIN_HENTIKAN'
    )),
    CONSTRAINT tbr_selling_sessions_ended_by_type_check
        CHECK (ended_by_type IS NULL OR ended_by_type IN ('PEDAGANG', 'SISTEM', 'ADMIN')),
    CONSTRAINT tbr_selling_sessions_ended_together_check CHECK (
        (ended_at IS NULL AND end_reason IS NULL AND ended_by_type IS NULL AND ended_by_id IS NULL)
        OR (ended_at IS NOT NULL AND end_reason IS NOT NULL AND ended_by_type IS NOT NULL)
    ),
    CONSTRAINT tbr_selling_sessions_ended_after_start_check
        CHECK (ended_at IS NULL OR ended_at >= started_at),
    CONSTRAINT tbr_selling_sessions_ended_by_id_check CHECK (
        ended_by_type IS NULL
        OR (ended_by_type = 'SISTEM' AND ended_by_id IS NULL)
        OR (ended_by_type <> 'SISTEM' AND ended_by_id IS NOT NULL)
    ),
    CONSTRAINT tbr_selling_sessions_reason_actor_check CHECK (
        end_reason IS NULL
        OR end_reason = 'AKUN_NONAKTIF'
        OR (end_reason IN ('PEDAGANG', 'PINDAH_TEMPAT_BERHENTI') AND ended_by_type = 'PEDAGANG')
        OR (end_reason LIKE 'AUTO\_%' AND ended_by_type = 'SISTEM')
        OR (end_reason IN ('ADMIN_NONAKTIF', 'ADMIN_HENTIKAN') AND ended_by_type = 'ADMIN')
    ),
    CONSTRAINT tbr_selling_sessions_timezone_check
        CHECK (timezone IN ('Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura'))
);
CREATE UNIQUE INDEX tbr_selling_sessions_active_unique ON tbr_selling_sessions (seller_profile_id)
    WHERE ended_at IS NULL;
CREATE UNIQUE INDEX tbr_selling_sessions_id_seller_unique ON tbr_selling_sessions (id, seller_profile_id);
CREATE INDEX tbr_selling_sessions_seller_started_at_index
    ON tbr_selling_sessions (seller_profile_id, started_at);
CREATE INDEX tbr_selling_sessions_started_at_index ON tbr_selling_sessions (started_at);
COMMENT ON TABLE tbr_selling_sessions IS 'Sesi berjualan S1-S4 (PLAN-02 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

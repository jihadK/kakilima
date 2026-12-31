//! `tbh_selling_session_events` — bukti per transisi sesi S1–S4 & M0–M4 (PLAN-02b §5.2, AT2-60,
//! BR-AMN-09, KPT-146).
//!
//! - **Append-only:** trigger menolak UPDATE. DELETE tetap boleh untuk job retensi J2-03
//!   (dihapus setelah 90 hari, index `(created_at)`).
//! - Pengiriman lokasi berkala Keliling **tidak** dicatat di sini (NFR-06).
//! - `actor_id` = id `tbm_users` (PEDAGANG) / `tbm_admins` (ADMIN), kosong untuk SISTEM —
//!   polimorfik, tanpa FK. FK komposit menjamin sesi & tempat milik lapak yang sama.
//! - Fungsi trigger PL/pgSQL (bahasa trusted bawaan), dibuat oleh pemilik schema; tanpa superuser.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbh_selling_session_events (
    id                bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id        bigint        NOT NULL,
    seller_profile_id bigint        NOT NULL,
    kind              varchar(20)   NOT NULL,
    from_value        varchar(40)   NULL,
    to_value          varchar(40)   NULL,
    spot_id           bigint        NULL,
    lat               numeric(10,7) NULL,
    lng               numeric(10,7) NULL,
    actor_type        varchar(10)   NOT NULL,
    actor_id          bigint        NULL,
    created_at        timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT tbh_selling_session_events_session_fk FOREIGN KEY (session_id, seller_profile_id)
        REFERENCES tbr_selling_sessions (id, seller_profile_id) ON DELETE RESTRICT,
    CONSTRAINT tbh_selling_session_events_spot_fk FOREIGN KEY (spot_id, seller_profile_id)
        REFERENCES tbm_seller_spots (id, seller_profile_id) ON DELETE RESTRICT,
    CONSTRAINT tbh_selling_session_events_kind_check CHECK (kind IN (
        'MULAI', 'ISTIRAHAT', 'LANJUT', 'BERHENTI', 'GANTI_MODE', 'TEMPAT_DIPILIH',
        'KELUAR_RADIUS', 'KEMBALI_RADIUS', 'JAWAB_PINDAH', 'BISA_ANTAR', 'AUTO_SELESAI',
        'ADMIN_HENTIKAN'
    )),
    CONSTRAINT tbh_selling_session_events_position_check CHECK (
        (lat IS NULL AND lng IS NULL)
        OR (lat BETWEEN -90 AND 90 AND lng BETWEEN -180 AND 180)
    ),
    CONSTRAINT tbh_selling_session_events_actor_type_check
        CHECK (actor_type IN ('PEDAGANG', 'SISTEM', 'ADMIN')),
    CONSTRAINT tbh_selling_session_events_actor_id_check CHECK (
        (actor_type = 'SISTEM' AND actor_id IS NULL) OR (actor_type <> 'SISTEM' AND actor_id IS NOT NULL)
    )
);
CREATE INDEX tbh_selling_session_events_seller_created_at_index
    ON tbh_selling_session_events (seller_profile_id, created_at);
CREATE INDEX tbh_selling_session_events_session_id_index ON tbh_selling_session_events (session_id);
CREATE INDEX tbh_selling_session_events_created_at_index ON tbh_selling_session_events (created_at);
COMMENT ON TABLE tbh_selling_session_events IS 'Riwayat bukti sesi, append-only, retensi 90 hari (PLAN-02 §5.2)';

CREATE FUNCTION tbh_selling_session_events_append_only() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'tbh_selling_session_events is append-only'
        USING ERRCODE = 'restrict_violation';
END;
$$;
CREATE TRIGGER tbh_selling_session_events_no_update
    BEFORE UPDATE ON tbh_selling_session_events
    FOR EACH ROW EXECUTE FUNCTION tbh_selling_session_events_append_only();
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

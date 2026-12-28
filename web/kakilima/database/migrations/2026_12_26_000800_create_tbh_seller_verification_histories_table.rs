//! `tbh_seller_verification_histories` — riwayat transisi status verifikasi V1..V7
//! (PLAN-01 §4.1, §5.2). `actor_id` polimorfik (Admin / pengguna) sehingga tanpa FK.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbh_seller_verification_histories (
    id                bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    seller_profile_id bigint       NOT NULL
        REFERENCES tbm_seller_profiles (id) ON DELETE RESTRICT,
    from_status       varchar(30)  NULL,
    to_status         varchar(30)  NOT NULL,
    transition_code   varchar(4)   NOT NULL,
    actor_type        varchar(10)  NOT NULL,
    actor_id          bigint       NULL,
    reason_code       varchar(40)  NULL,
    note              varchar(255) NULL,
    created_at        timestamptz  NOT NULL DEFAULT now(),
    CONSTRAINT tbh_seller_verification_histories_from_status_check CHECK (from_status IS NULL
        OR from_status IN ('MENUNGGU_VERIFIKASI', 'TERVERIFIKASI', 'DITOLAK', 'NONAKTIF')),
    CONSTRAINT tbh_seller_verification_histories_to_status_check CHECK (to_status IN (
        'MENUNGGU_VERIFIKASI', 'TERVERIFIKASI', 'DITOLAK', 'NONAKTIF'
    )),
    CONSTRAINT tbh_seller_verification_histories_transition_check CHECK (
        (transition_code = 'V1' AND from_status IS NULL AND to_status = 'TERVERIFIKASI') OR
        (transition_code = 'V2' AND from_status IS NULL AND to_status = 'MENUNGGU_VERIFIKASI') OR
        (transition_code = 'V3' AND from_status = 'MENUNGGU_VERIFIKASI' AND to_status = 'TERVERIFIKASI') OR
        (transition_code = 'V4' AND from_status = 'MENUNGGU_VERIFIKASI' AND to_status = 'DITOLAK') OR
        (transition_code = 'V5' AND from_status = 'DITOLAK' AND to_status = 'MENUNGGU_VERIFIKASI') OR
        (transition_code = 'V6' AND from_status = 'TERVERIFIKASI' AND to_status = 'NONAKTIF') OR
        (transition_code = 'V7' AND from_status = 'NONAKTIF' AND to_status = 'TERVERIFIKASI')
    ),
    CONSTRAINT tbh_seller_verification_histories_actor_type_check
        CHECK (actor_type IN ('ADMIN', 'PEDAGANG', 'SISTEM')),
    CONSTRAINT tbh_seller_verification_histories_actor_id_check
        CHECK (actor_type = 'SISTEM' OR actor_id IS NOT NULL)
);
CREATE INDEX tbh_seller_verification_histories_profile_created_index
    ON tbh_seller_verification_histories (seller_profile_id, created_at);
COMMENT ON TABLE tbh_seller_verification_histories IS 'Riwayat status verifikasi pedagang (PLAN-01 §4.1)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

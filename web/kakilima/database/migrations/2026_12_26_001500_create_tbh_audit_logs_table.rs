//! `tbh_audit_logs` — jejak audit "oleh Admin" (UR-ADM-03, NFR-08, PLAN-01 §5.2).
//!
//! `actor_id` & `subject_id` polimorfik sehingga tanpa FK. `changes` = {field: [lama, baru]};
//! jangan pernah menyimpan sandi, token, atau kode OTP di sini.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbh_audit_logs (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    actor_type   varchar(10) NOT NULL,
    actor_id     bigint      NULL,
    action       varchar(60) NOT NULL,
    subject_type varchar(60) NULL,
    subject_id   bigint      NULL,
    changes      jsonb       NULL,
    ip_address   varchar(45) NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tbh_audit_logs_actor_type_check CHECK (actor_type IN ('ADMIN', 'USER', 'SISTEM')),
    CONSTRAINT tbh_audit_logs_actor_id_check CHECK (actor_type = 'SISTEM' OR actor_id IS NOT NULL),
    CONSTRAINT tbh_audit_logs_action_format_check CHECK (action ~ '^[a-z_]+(\.[a-z_]+)+$'),
    CONSTRAINT tbh_audit_logs_subject_pair_check
        CHECK ((subject_type IS NULL) = (subject_id IS NULL))
);
CREATE INDEX tbh_audit_logs_subject_index ON tbh_audit_logs (subject_type, subject_id);
CREATE INDEX tbh_audit_logs_actor_created_at_index ON tbh_audit_logs (actor_type, actor_id, created_at);
CREATE INDEX tbh_audit_logs_created_at_index ON tbh_audit_logs (created_at);
COMMENT ON TABLE tbh_audit_logs IS 'Jejak audit perubahan (PLAN-01 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

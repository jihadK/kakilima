//! `tbm_seller_spot_schedules` — jadwal per tempat mangkal (PLAN-02a §5.1, AT2-13, C3-04, KPT-142).
//!
//! - `day_of_week` ISO 1–7 (Senin = 1) = hari **mulai** baris; jam dinding lapak (`time`, zona
//!   `tbm_seller_profiles.timezone`, BR-WKT-02).
//! - `end_time <= start_time` = melewati tengah malam (mis. 18:00–02:00, KPT-142); jam sama
//!   ditolak, jadi lama satu baris < 24 jam. Jam dibulatkan menit (tanpa detik).
//! - Tumpuk antarbaris (termasuk lintas tengah malam) divalidasi `domain/schedule.rs`, bukan
//!   exclusion constraint (butuh `btree_gist` dan tidak menangani putaran minggu).
//! - Tempat dihapus lunak → jadwal ikut tidak berlaku (query menyaring `tbm_seller_spots.deleted_at`);
//!   simpan = ganti semua baris tempat itu dalam satu transaksi (E50), maka ON DELETE CASCADE.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbm_seller_spot_schedules (
    id             bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    seller_spot_id bigint                 NOT NULL
        REFERENCES tbm_seller_spots (id) ON DELETE CASCADE,
    day_of_week    smallint               NOT NULL,
    start_time     time without time zone NOT NULL,
    end_time       time without time zone NOT NULL,
    created_at     timestamptz            NOT NULL DEFAULT now(),
    updated_at     timestamptz            NOT NULL DEFAULT now(),
    CONSTRAINT tbm_seller_spot_schedules_day_of_week_check CHECK (day_of_week BETWEEN 1 AND 7),
    CONSTRAINT tbm_seller_spot_schedules_times_differ_check CHECK (start_time <> end_time),
    CONSTRAINT tbm_seller_spot_schedules_whole_minutes_check
        CHECK (extract(second FROM start_time) = 0 AND extract(second FROM end_time) = 0)
);
CREATE INDEX tbm_seller_spot_schedules_spot_day_index
    ON tbm_seller_spot_schedules (seller_spot_id, day_of_week, start_time);
COMMENT ON TABLE tbm_seller_spot_schedules IS 'Jadwal tempat mangkal, jam setempat lapak (PLAN-02 §5.1)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

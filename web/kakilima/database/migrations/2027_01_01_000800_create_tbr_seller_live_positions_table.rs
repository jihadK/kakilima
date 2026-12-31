//! `tbr_seller_live_positions` — posisi & mode sesi aktif, satu baris per lapak (PLAN-02b §5.2,
//! C3-01). Baris ada ⇔ sesi aktif (BERJUALAN/ISTIRAHAT); dihapus saat S4 (AT2-35).
//!
//! - Hanya titik terakhir; tidak ada riwayat jejak (NFR-06, KPT-146).
//! - Tabel sempit, `fillfactor = 70`, **tanpa index pada kolom yang sering berubah** (lat, lng,
//!   location_at, auto_end_at) agar ping Keliling tiap 30 detik menjadi HOT update. Index
//!   `(auto_end_at)` untuk J2-01 sengaja **tidak** dibuat: index itu mematahkan HOT, sedangkan
//!   memindai beberapa ribu baris aktif tiap menit murah. Tambah lewat migration baru bila U2-62
//!   menunjukkan sebaliknya.
//! - Mangkal ⇔ `current_spot_id` terisi; `left_spot_at` hanya untuk Mangkal (AT2-39, AT2-42).
//! - FK komposit menjamin sesi & tempat milik lapak yang sama. ON DELETE CASCADE dari sesi
//!   (baris sementara); tempat dihapus lunak, jadi RESTRICT.
use laravel::db::Transaction;

const SQL: &str = r#"
CREATE TABLE tbr_seller_live_positions (
    seller_profile_id bigint        PRIMARY KEY
        REFERENCES tbm_seller_profiles (id) ON DELETE CASCADE,
    session_id        bigint        NOT NULL,
    selling_mode      varchar(10)   NOT NULL,
    lat               numeric(10,7) NOT NULL,
    lng               numeric(10,7) NOT NULL,
    accuracy_m        smallint      NULL,
    location_at       timestamptz   NOT NULL,
    current_spot_id   bigint        NULL,
    left_spot_at      timestamptz   NULL,
    auto_end_at       timestamptz   NOT NULL,
    reminded_at       timestamptz   NULL,
    last_device       varchar(60)   NULL,
    updated_at        timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT tbr_seller_live_positions_session_fk FOREIGN KEY (session_id, seller_profile_id)
        REFERENCES tbr_selling_sessions (id, seller_profile_id) ON DELETE CASCADE,
    CONSTRAINT tbr_seller_live_positions_spot_fk FOREIGN KEY (current_spot_id, seller_profile_id)
        REFERENCES tbm_seller_spots (id, seller_profile_id) ON DELETE RESTRICT,
    CONSTRAINT tbr_seller_live_positions_selling_mode_check
        CHECK (selling_mode IN ('KELILING', 'MANGKAL')),
    CONSTRAINT tbr_seller_live_positions_coordinates_check
        CHECK (lat BETWEEN -90 AND 90 AND lng BETWEEN -180 AND 180),
    CONSTRAINT tbr_seller_live_positions_accuracy_check CHECK (accuracy_m IS NULL OR accuracy_m >= 0),
    CONSTRAINT tbr_seller_live_positions_spot_mode_check
        CHECK ((selling_mode = 'MANGKAL') = (current_spot_id IS NOT NULL)),
    CONSTRAINT tbr_seller_live_positions_left_spot_check
        CHECK (left_spot_at IS NULL OR selling_mode = 'MANGKAL')
) WITH (fillfactor = 70);
CREATE UNIQUE INDEX tbr_seller_live_positions_session_unique ON tbr_seller_live_positions (session_id);
COMMENT ON TABLE tbr_seller_live_positions IS 'Posisi live sesi aktif, tanpa riwayat jejak (PLAN-02 §5.2)';
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

//! Salinan publik foto lapak & foto tempat (KPT-158, PLAN-02a AT2-09, PLAN-03 E30/E31).
//!
//! `stall_photo_path` dan `tbm_seller_spots.photo_path` tetap di **disk privat** (satu folder
//! dengan alur verifikasi, dekat foto KTP) dan hanya dibaca Admin. Untuk pembeli, service
//! menulis salinan yang sudah dikompres (1.080 px) + thumbnail (320 px), tanpa EXIF, ke **disk
//! publik**; path-nya di kolom baru di bawah. Keduanya terisi bersama atau kosong bersama
//! (kosong = app memakai ilustrasi pengganti AT3-20). Path relatif, tanpa `/` awal dan `..`.
//!
//! Juga index unik `(id, seller_profile_id)` di `tbm_seller_spots` sebagai sasaran FK komposit
//! `tbr_seller_live_positions` (tempat Mangkal harus milik lapak yang sama).
//! Forward-only; hanya butuh hak pemilik tabel.
use laravel::db::Transaction;

const SQL: &str = r#"
ALTER TABLE tbm_seller_profiles
    ADD COLUMN stall_photo_public_path varchar(255) NULL,
    ADD COLUMN stall_photo_thumb_path  varchar(255) NULL,
    ADD CONSTRAINT tbm_seller_profiles_stall_photo_public_pair_check
        CHECK ((stall_photo_public_path IS NULL) = (stall_photo_thumb_path IS NULL)),
    ADD CONSTRAINT tbm_seller_profiles_stall_photo_public_path_check CHECK (
        stall_photo_public_path IS NULL
        OR (stall_photo_public_path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$'
            AND stall_photo_public_path !~ '\.\.')
    ),
    ADD CONSTRAINT tbm_seller_profiles_stall_photo_thumb_path_check CHECK (
        stall_photo_thumb_path IS NULL
        OR (stall_photo_thumb_path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$'
            AND stall_photo_thumb_path !~ '\.\.')
    );

ALTER TABLE tbm_seller_spots
    ADD COLUMN photo_public_path varchar(255) NULL,
    ADD COLUMN photo_thumb_path  varchar(255) NULL,
    ADD CONSTRAINT tbm_seller_spots_photo_public_pair_check
        CHECK ((photo_public_path IS NULL) = (photo_thumb_path IS NULL)),
    ADD CONSTRAINT tbm_seller_spots_photo_public_path_check CHECK (
        photo_public_path IS NULL
        OR (photo_public_path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$' AND photo_public_path !~ '\.\.')
    ),
    ADD CONSTRAINT tbm_seller_spots_photo_thumb_path_check CHECK (
        photo_thumb_path IS NULL
        OR (photo_thumb_path ~ '^[A-Za-z0-9_][A-Za-z0-9_./-]*$' AND photo_thumb_path !~ '\.\.')
    );

CREATE UNIQUE INDEX tbm_seller_spots_id_seller_unique ON tbm_seller_spots (id, seller_profile_id);
"#;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}

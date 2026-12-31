use laravel::db::{self, seeder};

/// Alasan default PLAN-01 §6.4 + PLAN-02 §5.1 (`PRODUK_SEMBUNYI`): (grup, kode, label, applies_to).
const REASONS: [(&str, &str, &str, Option<&str>); 24] = [
    (
        "VERIFIKASI_TOLAK",
        "FOTO_LAPAK_TIDAK_JELAS",
        "Foto lapak kurang jelas",
        None,
    ),
    (
        "VERIFIKASI_TOLAK",
        "FOTO_KTP_TIDAK_JELAS",
        "Foto KTP kurang jelas",
        None,
    ),
    (
        "VERIFIKASI_TOLAK",
        "DATA_TIDAK_SESUAI_KTP",
        "Nama tidak sama dengan KTP",
        None,
    ),
    (
        "VERIFIKASI_TOLAK",
        "KATEGORI_TIDAK_SESUAI",
        "Kategori dagangan kurang tepat",
        None,
    ),
    (
        "VERIFIKASI_TOLAK",
        "BUKAN_PEDAGANG",
        "Bukan usaha pedagang kaki lima",
        None,
    ),
    (
        "VERIFIKASI_TOLAK",
        "TIDAK_DAPAT_DIHUBUNGI",
        "Admin tidak bisa menghubungi nomor ini",
        None,
    ),
    ("VERIFIKASI_TOLAK", "LAINNYA", "Lainnya (lihat catatan)", None),
    (
        "PEDAGANG_NONAKTIF",
        "PERMINTAAN_PEDAGANG",
        "Atas permintaan pedagang",
        None,
    ),
    ("PEDAGANG_NONAKTIF", "MELANGGAR_ATURAN", "Melanggar aturan", None),
    (
        "PEDAGANG_NONAKTIF",
        "BANYAK_LAPORAN",
        "Banyak laporan dari pembeli",
        None,
    ),
    ("PEDAGANG_NONAKTIF", "LAINNYA", "Lainnya (lihat catatan)", None),
    ("AKUN_NONAKTIF", "PENIPUAN", "Terindikasi penipuan", None),
    ("AKUN_NONAKTIF", "PERMINTAAN_PENGGUNA", "Atas permintaan pengguna", None),
    ("AKUN_NONAKTIF", "LAINNYA", "Lainnya (lihat catatan)", None),
    (
        "PESANAN_TOLAK",
        "TIDAK_BISA_ANTAR",
        "Tidak bisa antar, bisa diambil",
        Some("ANTAR"),
    ),
    ("PESANAN_TOLAK", "BARANG_HABIS", "Barangnya habis", None),
    ("PESANAN_TOLAK", "SEDANG_RAMAI", "Sedang ramai, tidak sempat", None),
    ("PESANAN_TOLAK", "MAU_TUTUP", "Sudah mau tutup", None),
    ("PESANAN_TOLAK", "LAINNYA", "Lainnya", None),
    ("PRODUK_SEMBUNYI", "MELANGGAR_ATURAN", "Melanggar aturan", None),
    ("PRODUK_SEMBUNYI", "FOTO_TIDAK_PANTAS", "Foto tidak pantas", None),
    (
        "PRODUK_SEMBUNYI",
        "HARGA_TIDAK_WAJAR",
        "Harga tidak wajar / menyesatkan",
        None,
    ),
    ("PRODUK_SEMBUNYI", "BUKAN_DAGANGAN", "Bukan barang dagangan", None),
    ("PRODUK_SEMBUNYI", "LAINNYA", "Lainnya (lihat catatan)", None),
];

/// Upsert berdasar `reason_group` + `code` (PLAN-01 §10.4). Label & urutan mengikuti dokumen;
/// status aktif yang diubah Admin tidak ditimpa.
#[seeder]
pub async fn reason_options() -> laravel::Result<()> {
    for (index, (group, code, label, applies_to)) in REASONS.into_iter().enumerate() {
        let sort_order = i16::try_from(index + 1).unwrap_or(i16::MAX);

        db::query!(
            "INSERT INTO tbm_reason_options (reason_group, code, label, applies_to, sort_order)
             VALUES ({group}, {code}, {label}, {applies_to}, {sort_order})
             ON CONFLICT (reason_group, code) DO UPDATE SET
                 label = EXCLUDED.label,
                 applies_to = EXCLUDED.applies_to,
                 sort_order = EXCLUDED.sort_order,
                 updated_at = now()"
        )
        .insert()
        .await?;
    }

    Ok(())
}

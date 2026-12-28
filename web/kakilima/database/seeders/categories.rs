use laravel::db::{self, seeder};

/// Kategori awal PLAN-01 §10.1: (urut, nama, slug).
const CATEGORIES: [(i16, &str, &str); 20] = [
    (1, "Bakso & Mie Ayam", "bakso-mie-ayam"),
    (2, "Sate", "sate"),
    (3, "Nasi Goreng & Mie Goreng", "nasi-goreng"),
    (4, "Nasi & Lauk (uduk, pecel, rames)", "nasi-lauk"),
    (5, "Soto & Sop", "soto-sop"),
    (6, "Bubur", "bubur"),
    (7, "Siomay, Batagor & Cilok", "siomay-batagor"),
    (8, "Gorengan", "gorengan"),
    (9, "Martabak & Terang Bulan", "martabak"),
    (10, "Roti & Kue", "roti-kue"),
    (11, "Jajanan Pasar", "jajanan-pasar"),
    (12, "Seblak & Jajanan Pedas", "seblak"),
    (13, "Rujak, Asinan & Buah Potong", "rujak-buah"),
    (14, "Es & Minuman", "es-minuman"),
    (15, "Kopi Keliling", "kopi"),
    (16, "Jamu", "jamu"),
    (17, "Sayur & Bumbu Dapur", "sayur"),
    (18, "Ikan, Ayam & Daging", "ikan-daging"),
    (19, "Buah", "buah"),
    (20, "Lainnya", "lainnya"),
];

/// Menambah kategori yang belum ada; kategori yang sudah diubah Admin (nama, urutan, ikon,
/// aktif) tidak ditimpa.
#[seeder]
pub async fn categories() -> laravel::Result<()> {
    for (sort_order, name, slug) in CATEGORIES {
        db::query!(
            "INSERT INTO tbm_categories (name, slug, sort_order)
             VALUES ({name}, {slug}, {sort_order})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    Ok(())
}

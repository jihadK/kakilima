use laravel::config::Section;
use laravel::db::{self, seeder};

use crate::domain::params::{self, ParamSpec};
use crate::domain::phone::Phone;

/// Nilai awal `kontak.wa_admin` dibaca dari `.env` (K-13); nomor tidak ditulis di kode/dokumen.
#[derive(Clone, Section)]
pub struct ContactSeed {
    #[env("KONTAK_WA_ADMIN")]
    pub wa_admin: Option<String>,
}

const WA_ADMIN: &str = "kontak.wa_admin";

/// Label W09 (PLAN-01 §6.5.1) dan arti (USER_REQUIREMENTS §5.1) per kode parameter.
///
/// Hanya teks tampilan. Kode, tipe, nilai awal, rentang, langkah, satuan, dan `is_public` diambil
/// dari satu sumber: `crate::domain::params::CATALOG` (dipakai juga untuk validasi W09).
const LABELS: [(&str, &str, &str); 39] = [
    (
        "lokasi.interval_kirim_detik",
        "Kirim lokasi pedagang setiap",
        "Interval HP pedagang keliling mengirim posisi",
    ),
    (
        "lokasi.jarak_kirim_meter",
        "Kirim lokasi bila berpindah sejauh",
        "Kirim posisi lebih awal bila sudah berpindah sejauh ini",
    ),
    (
        "lokasi.sembunyi_menit",
        "Sembunyikan pin bila lokasi tidak baru",
        "Pedagang keliling disembunyikan dari peta bila posisi tidak diperbarui",
    ),
    (
        "lokasi.mangkal_radius_m",
        "Radius titik mangkal",
        "Radius geofence tempat mangkal; keluar radius memunculkan \"Anda pindah tempat?\". Minimum 100 m",
    ),
    (
        "lokasi.pindah_sembunyi_menit",
        "Sembunyikan bila keluar titik mangkal tanpa jawaban",
        "Pin pedagang mangkal disembunyikan bila \"Anda pindah tempat?\" tidak dijawab selama ini",
    ),
    (
        "sesi.auto_selesai_menit",
        "Akhiri sesi otomatis bila tidak ada kabar",
        "Sesi berjualan diakhiri otomatis bila tidak ada pembaruan",
    ),
    (
        "sesi.mangkal_maks_jam",
        "Lama maksimal mangkal tanpa jadwal",
        "Sesi mangkal tanpa jadwal diakhiri otomatis setelah sekian jam sejak mode Mangkal terakhir dipilih",
    ),
    (
        "pesanan.batas_respons_menit",
        "Batas waktu pedagang merespons pesanan",
        "Waktu pedagang untuk terima/tolak pesanan langsung",
    ),
    (
        "pesanan.radius_antar_default_km",
        "Radius antar bawaan",
        "Radius antar default (pedagang boleh mengubah)",
    ),
    (
        "pesanan.tunggu_ambil_menit",
        "Tunggu pembeli datang sebelum \"Tidak Datang\"",
        "Lama menunggu pembeli sebelum tombol Tidak Datang aktif",
    ),
    (
        "pesanan.maks_menunggu_per_pembeli",
        "Pesanan menunggu konfirmasi per pembeli (maks.)",
        "Maksimal pesanan Menunggu Konfirmasi per pembeli",
    ),
    (
        "pesanan.tawaran_ambil_menit",
        "Batas tawaran ambil sendiri",
        "Masa berlaku tawaran \"bisa diambil\" setelah pedagang menolak dengan alasan Tidak bisa antar, bisa diambil; hanya pesanan LANGSUNG",
    ),
    (
        "po.batas_pesan_default",
        "Batas pesan Open PO bawaan",
        "Batas pemesanan Open PO default, jam setempat lapak",
    ),
    (
        "po.maks_hari_kedepan",
        "Open PO paling jauh berapa hari ke depan",
        "Open PO paling jauh berapa hari ke depan",
    ),
    (
        "po.batas_respons_jam",
        "Batas waktu pedagang merespons Open PO",
        "Waktu pedagang merespons Open PO",
    ),
    (
        "po.batas_respons_sebelum_jam",
        "…atau paling lambat sebelum jam serah terima",
        "…atau paling lambat sekian jam sebelum jam serah terima",
    ),
    (
        "po.pengingat_pembeli",
        "Pengingat pembeli",
        "Waktu pengingat pembeli (dengan tombol Batalkan), jam setempat lapak",
    ),
    (
        "po.pengingat_pedagang",
        "Pengingat pedagang (hari H)",
        "Jam pengingat pedagang pada pagi hari H, jam setempat lapak",
    ),
    (
        "po.tanya_selesai_jam",
        "Tanya pedagang bila Open PO belum selesai setelah",
        "Sistem menanyakan pedagang bila Open PO belum diselesaikan sekian jam setelah jam serah terima",
    ),
    (
        "request.batas_respons_jam",
        "Batas waktu pedagang menjawab request",
        "Waktu pedagang menjawab request",
    ),
    (
        "request.batas_konfirmasi_jam",
        "Batas waktu pembeli menyetujui tawaran",
        "Waktu pembeli menyetujui tawaran",
    ),
    (
        "request.maks_aktif_per_pedagang",
        "Request aktif per pembeli ke satu pedagang (maks.)",
        "Maksimal request aktif pembeli ke satu pedagang",
    ),
    (
        "cari.radius_default_km",
        "Radius awal peta pembeli",
        "Radius awal peta pembeli",
    ),
    (
        "amn.po_maks_aktif_pembeli_baru",
        "Open PO aktif untuk pembeli baru (maks.)",
        "Maksimal Open PO aktif untuk pembeli tanpa pesanan selesai",
    ),
    (
        "amn.po_maks_nilai_pembeli_baru",
        "Nilai Open PO aktif pembeli baru (maks.)",
        "Maksimal total nilai Open PO aktif pembeli baru",
    ),
    (
        "amn.blokir_tidak_datang",
        "Blokir otomatis setelah \"Tidak Datang\" sebanyak (0 = mati)",
        "Jumlah Tidak Datang dalam periode hitung sebelum pembeli diblokir otomatis; 0 = blokir otomatis dimatikan",
    ),
    (
        "amn.periode_hitung_hari",
        "Periode hitung \"Tidak Datang\"",
        "Periode hitung Tidak Datang (hari ke belakang)",
    ),
    ("amn.lama_blokir_hari", "Lama blokir otomatis", "Lama blokir otomatis"),
    (
        "amn.batas_sanggah_jam",
        "Batas waktu pembeli menyanggah \"Tidak Datang\"",
        "Waktu pembeli menyanggah tanda Tidak Datang",
    ),
    (
        "amn.tinjau_penyelesaian_persen",
        "Tinjau pedagang bila penyelesaian di bawah",
        "Pedagang ditinjau Admin bila tingkat penyelesaian di bawah nilai ini",
    ),
    (
        "amn.tinjau_min_pesanan",
        "…dengan minimal pesanan diterima",
        "…dengan minimal jumlah pesanan diterima (30 hari)",
    ),
    (
        "amn.tampil_penyelesaian_min_pesanan",
        "Tampilkan \"% selesai\" setelah pesanan diterima sebanyak",
        "Tingkat penyelesaian baru ditampilkan ke pembeli setelah pedagang menerima minimal sekian pesanan; sebelumnya \"Pedagang baru\"",
    ),
    (
        "otp.berlaku_menit",
        "Kode masuk berlaku selama",
        "Masa berlaku kode OTP",
    ),
    (
        "otp.jeda_kirim_ulang_detik",
        "Jeda minta kode lagi",
        "Jeda sebelum boleh minta kode lagi",
    ),
    (
        "otp.maks_kirim_per_jam",
        "Minta kode per jam (maks.)",
        "Maksimal permintaan kode per nomor per jam",
    ),
    (
        "otp.maks_kirim_per_hari",
        "Minta kode per hari (maks.)",
        "Maksimal permintaan kode per nomor per hari",
    ),
    (
        "otp.maks_salah_per_kode",
        "Salah kode sebelum kode hangus",
        "Kode hangus setelah salah sekian kali",
    ),
    (
        "otp.kunci_menit",
        "Kunci nomor setelah terlalu sering salah, selama",
        "Lama nomor dikunci setelah terlalu banyak kode salah",
    ),
    (
        "kontak.wa_admin",
        "Nomor WhatsApp Admin",
        "Nomor WhatsApp bantuan Admin yang ditampilkan di aplikasi & pesan wa.me",
    ),
];

fn label_of(code: &str) -> Option<(&'static str, &'static str)> {
    LABELS
        .iter()
        .find(|(known, ..)| *known == code)
        .map(|(_, label, description)| (*label, *description))
}

/// Kolom `tbs_settings` satu parameter, dari katalog domain + label di atas.
struct SettingRow {
    code: &'static str,
    group: &'static str,
    value_type: &'static str,
    default: String,
    min: Option<String>,
    max: Option<String>,
    step: Option<String>,
    unit: Option<&'static str>,
    public: bool,
    label: &'static str,
    description: &'static str,
}

impl SettingRow {
    fn new(spec: &ParamSpec, wa_admin: Option<&str>) -> laravel::Result<Self> {
        let (label, description) = label_of(spec.code)
            .ok_or_else(|| laravel::Error::msg(format!("label parameter {} belum ada di seeder", spec.code)))?;
        let default = match (spec.code, wa_admin) {
            (WA_ADMIN, Some(number)) => number.to_owned(),
            _ => spec.default_json_text().unwrap_or_else(|| "null".to_owned()),
        };
        let (min, max) = spec.bounds_json_text().unzip();

        Ok(Self {
            code: spec.code,
            group: spec.group(),
            value_type: spec.value_type.code(),
            default,
            min,
            max,
            step: spec.step_text(),
            unit: spec.unit,
            public: spec.public,
            label,
            description,
        })
    }
}

/// Upsert 39 parameter (PLAN-01 §10.3). Menambah parameter yang belum ada dan menyegarkan
/// metadata (label, rentang, satuan) dari katalog, tetapi **tidak** menimpa `value` yang sudah
/// berlaku — kecuali nilai masih JSON `null` (belum pernah diisi, mis. `kontak.wa_admin`).
#[seeder]
pub async fn settings() -> laravel::Result<()> {
    let wa_admin = wa_admin_value()?;

    for spec in params::CATALOG {
        let setting = SettingRow::new(spec, wa_admin.as_deref())?;

        db::query!(
            "INSERT INTO tbs_settings (
                 code, setting_group, label, description, value_type, value, default_value,
                 min_value, max_value, step, unit, is_public
             ) VALUES (
                 {setting.code}, {setting.group}, {setting.label}, {setting.description},
                 {setting.value_type}, {setting.default}::jsonb, {setting.default}::jsonb,
                 {setting.min}::jsonb, {setting.max}::jsonb, {setting.step}::numeric,
                 {setting.unit}, {setting.public}
             )
             ON CONFLICT (code) DO UPDATE SET
                 setting_group = EXCLUDED.setting_group,
                 label = EXCLUDED.label,
                 description = EXCLUDED.description,
                 value_type = EXCLUDED.value_type,
                 default_value = EXCLUDED.default_value,
                 min_value = EXCLUDED.min_value,
                 max_value = EXCLUDED.max_value,
                 step = EXCLUDED.step,
                 unit = EXCLUDED.unit,
                 is_public = EXCLUDED.is_public,
                 value = CASE WHEN tbs_settings.value = 'null'::jsonb
                              THEN EXCLUDED.value ELSE tbs_settings.value END,
                 updated_at = now()"
        )
        .insert()
        .await?;
    }

    if wa_admin.is_none() {
        tracing::warn!(
            "KONTAK_WA_ADMIN kosong: parameter kontak.wa_admin belum terisi (isi lewat W09 atau .env lalu seed ulang)"
        );
    }

    Ok(())
}

/// Nomor WA Admin dari `.env` sebagai teks JSON E.164, atau `None` bila belum diisi. Hanya nomor
/// seluler Indonesia (D-18), sama dengan aturan W09.
fn wa_admin_value() -> laravel::Result<Option<String>> {
    let number = laravel::config().section::<ContactSeed>().wa_admin.clone();
    let Some(number) = number.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };

    let phone = Phone::parse(&number)
        .map_err(|_| laravel::Error::msg("KONTAK_WA_ADMIN harus nomor seluler Indonesia, mis. +62812xxxxxxx"))?;

    Ok(Some(serde_json::to_string(phone.as_str())?))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_catalog_parameter_has_exactly_one_label_and_no_label_is_orphaned() {
        let catalog: HashSet<_> = params::CATALOG.iter().map(|spec| spec.code).collect();
        let labelled: HashSet<_> = LABELS.iter().map(|(code, ..)| *code).collect();
        assert_eq!(labelled.len(), LABELS.len(), "duplicate label rows");
        assert_eq!(catalog, labelled);
        for (code, label, description) in LABELS {
            assert!(!label.trim().is_empty() && !description.trim().is_empty(), "{code}");
        }
    }

    #[test]
    fn every_row_builds_from_the_catalog() {
        for spec in params::CATALOG {
            let row = SettingRow::new(spec, None).unwrap();
            assert_eq!(row.code, spec.code);
            if spec.code == WA_ADMIN {
                assert_eq!((row.default.as_str(), row.min, row.step), ("null", None, None));
            } else {
                let default: serde_json::Value = serde_json::from_str(&row.default).unwrap();
                assert_eq!(spec.parse(&default).map(|_| ()), Ok(()), "{}", spec.code);
            }
        }
        let wa = SettingRow::new(params::spec(WA_ADMIN).unwrap(), Some("\"+6281100000000\"")).unwrap();
        assert_eq!(wa.default, "\"+6281100000000\"");
    }
}

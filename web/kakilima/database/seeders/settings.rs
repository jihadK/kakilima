use laravel::config::Section;
use laravel::db::{self, seeder};

/// Nilai awal `kontak.wa_admin` dibaca dari `.env` (K-13); nomor tidak ditulis di kode/dokumen.
#[derive(Clone, Section)]
pub struct ContactSeed {
    #[env("KONTAK_WA_ADMIN")]
    pub wa_admin: Option<String>,
}

/// Satu parameter sistem (PLAN-01 §6.5, label §6.5.1, arti dari USER_REQUIREMENTS §5.1).
/// Nilai JSON ditulis sebagai teks JSON.
struct SettingSeed {
    code: &'static str,
    value_type: &'static str,
    default: &'static str,
    min: Option<&'static str>,
    max: Option<&'static str>,
    step: Option<&'static str>,
    unit: Option<&'static str>,
    public: bool,
    label: &'static str,
    description: &'static str,
}

const fn int(
    code: &'static str,
    [default, min, max, step]: [&'static str; 4],
    unit: &'static str,
    public: bool,
    label: &'static str,
    description: &'static str,
) -> SettingSeed {
    typed(
        code,
        "INT",
        [default, min, max, step],
        Some(unit),
        public,
        label,
        description,
    )
}

const fn typed(
    code: &'static str,
    value_type: &'static str,
    [default, min, max, step]: [&'static str; 4],
    unit: Option<&'static str>,
    public: bool,
    label: &'static str,
    description: &'static str,
) -> SettingSeed {
    SettingSeed {
        code,
        value_type,
        default,
        min: Some(min),
        max: Some(max),
        step: Some(step),
        unit,
        public,
        label,
        description,
    }
}

const WA_ADMIN: &str = "kontak.wa_admin";

const SETTINGS: [SettingSeed; 39] = [
    int(
        "lokasi.interval_kirim_detik",
        ["30", "15", "120", "5"],
        "detik",
        true,
        "Kirim lokasi pedagang setiap",
        "Interval HP pedagang keliling mengirim posisi",
    ),
    int(
        "lokasi.jarak_kirim_meter",
        ["50", "20", "500", "10"],
        "meter",
        true,
        "Kirim lokasi bila berpindah sejauh",
        "Kirim posisi lebih awal bila sudah berpindah sejauh ini",
    ),
    int(
        "lokasi.sembunyi_menit",
        ["10", "3", "30", "1"],
        "menit",
        false,
        "Sembunyikan pin bila lokasi tidak baru",
        "Pedagang keliling disembunyikan dari peta bila posisi tidak diperbarui",
    ),
    int(
        "lokasi.mangkal_radius_m",
        ["150", "100", "500", "10"],
        "meter",
        true,
        "Radius titik mangkal",
        "Radius geofence tempat mangkal; keluar radius memunculkan \"Anda pindah tempat?\". Minimum 100 m",
    ),
    int(
        "lokasi.pindah_sembunyi_menit",
        ["5", "2", "30", "1"],
        "menit",
        false,
        "Sembunyikan bila keluar titik mangkal tanpa jawaban",
        "Pin pedagang mangkal disembunyikan bila \"Anda pindah tempat?\" tidak dijawab selama ini",
    ),
    int(
        "sesi.auto_selesai_menit",
        ["60", "30", "240", "5"],
        "menit",
        false,
        "Akhiri sesi otomatis bila tidak ada kabar",
        "Sesi berjualan diakhiri otomatis bila tidak ada pembaruan",
    ),
    int(
        "sesi.mangkal_maks_jam",
        ["12", "4", "18", "1"],
        "jam",
        false,
        "Lama maksimal mangkal tanpa jadwal",
        "Sesi mangkal tanpa jadwal diakhiri otomatis setelah sekian jam sejak mode Mangkal terakhir dipilih",
    ),
    int(
        "pesanan.batas_respons_menit",
        ["5", "2", "30", "1"],
        "menit",
        false,
        "Batas waktu pedagang merespons pesanan",
        "Waktu pedagang untuk terima/tolak pesanan langsung",
    ),
    typed(
        "pesanan.radius_antar_default_km",
        "DECIMAL",
        ["2", "0.5", "10", "0.5"],
        Some("km"),
        true,
        "Radius antar bawaan",
        "Radius antar default (pedagang boleh mengubah)",
    ),
    int(
        "pesanan.tunggu_ambil_menit",
        ["30", "10", "120", "5"],
        "menit",
        false,
        "Tunggu pembeli datang sebelum \"Tidak Datang\"",
        "Lama menunggu pembeli sebelum tombol Tidak Datang aktif",
    ),
    int(
        "pesanan.maks_menunggu_per_pembeli",
        ["3", "1", "10", "1"],
        "kali",
        false,
        "Pesanan menunggu konfirmasi per pembeli (maks.)",
        "Maksimal pesanan Menunggu Konfirmasi per pembeli",
    ),
    int(
        "pesanan.tawaran_ambil_menit",
        ["15", "5", "60", "5"],
        "menit",
        false,
        "Batas tawaran ambil sendiri",
        "Masa berlaku tawaran \"bisa diambil\" setelah pedagang menolak dengan alasan Tidak bisa antar, bisa diambil; hanya pesanan LANGSUNG",
    ),
    typed(
        "po.batas_pesan_default",
        "DAY_TIME",
        [
            r#"{"days_before":1,"time":"20:00"}"#,
            r#"{"days_before":1,"time":"06:00"}"#,
            r#"{"days_before":3,"time":"23:30"}"#,
            "30",
        ],
        None,
        false,
        "Batas pesan Open PO bawaan",
        "Batas pemesanan Open PO default, jam setempat lapak",
    ),
    int(
        "po.maks_hari_kedepan",
        ["7", "1", "30", "1"],
        "hari",
        false,
        "Open PO paling jauh berapa hari ke depan",
        "Open PO paling jauh berapa hari ke depan",
    ),
    int(
        "po.batas_respons_jam",
        ["12", "1", "24", "1"],
        "jam",
        false,
        "Batas waktu pedagang merespons Open PO",
        "Waktu pedagang merespons Open PO",
    ),
    int(
        "po.batas_respons_sebelum_jam",
        ["3", "1", "12", "1"],
        "jam",
        false,
        "…atau paling lambat sebelum jam serah terima",
        "…atau paling lambat sekian jam sebelum jam serah terima",
    ),
    typed(
        "po.pengingat_pembeli",
        "DAY_TIME",
        [
            r#"{"days_before":1,"time":"17:00"}"#,
            r#"{"days_before":1,"time":"06:00"}"#,
            r#"{"days_before":3,"time":"23:00"}"#,
            "30",
        ],
        None,
        false,
        "Pengingat pembeli",
        "Waktu pengingat pembeli (dengan tombol Batalkan), jam setempat lapak",
    ),
    typed(
        "po.pengingat_pedagang",
        "TIME",
        [r#""06:00""#, r#""04:00""#, r#""10:00""#, "30"],
        None,
        false,
        "Pengingat pedagang (hari H)",
        "Jam pengingat pedagang pada pagi hari H, jam setempat lapak",
    ),
    int(
        "po.tanya_selesai_jam",
        ["2", "1", "12", "1"],
        "jam",
        false,
        "Tanya pedagang bila Open PO belum selesai setelah",
        "Sistem menanyakan pedagang bila Open PO belum diselesaikan sekian jam setelah jam serah terima",
    ),
    int(
        "request.batas_respons_jam",
        ["24", "1", "72", "1"],
        "jam",
        false,
        "Batas waktu pedagang menjawab request",
        "Waktu pedagang menjawab request",
    ),
    int(
        "request.batas_konfirmasi_jam",
        ["24", "1", "72", "1"],
        "jam",
        false,
        "Batas waktu pembeli menyetujui tawaran",
        "Waktu pembeli menyetujui tawaran",
    ),
    int(
        "request.maks_aktif_per_pedagang",
        ["3", "1", "10", "1"],
        "kali",
        false,
        "Request aktif per pembeli ke satu pedagang (maks.)",
        "Maksimal request aktif pembeli ke satu pedagang",
    ),
    typed(
        "cari.radius_default_km",
        "DECIMAL",
        ["3", "1", "10", "0.5"],
        Some("km"),
        true,
        "Radius awal peta pembeli",
        "Radius awal peta pembeli",
    ),
    int(
        "amn.po_maks_aktif_pembeli_baru",
        ["1", "1", "5", "1"],
        "kali",
        false,
        "Open PO aktif untuk pembeli baru (maks.)",
        "Maksimal Open PO aktif untuk pembeli tanpa pesanan selesai",
    ),
    typed(
        "amn.po_maks_nilai_pembeli_baru",
        "MONEY",
        ["100000", "20000", "1000000", "5000"],
        Some("Rp"),
        false,
        "Nilai Open PO aktif pembeli baru (maks.)",
        "Maksimal total nilai Open PO aktif pembeli baru",
    ),
    int(
        "amn.blokir_tidak_datang",
        ["2", "0", "10", "1"],
        "kali",
        false,
        "Blokir otomatis setelah \"Tidak Datang\" sebanyak (0 = mati)",
        "Jumlah Tidak Datang dalam periode hitung sebelum pembeli diblokir otomatis; 0 = blokir otomatis dimatikan",
    ),
    int(
        "amn.periode_hitung_hari",
        ["30", "7", "90", "1"],
        "hari",
        false,
        "Periode hitung \"Tidak Datang\"",
        "Periode hitung Tidak Datang (hari ke belakang)",
    ),
    int(
        "amn.lama_blokir_hari",
        ["7", "1", "30", "1"],
        "hari",
        false,
        "Lama blokir otomatis",
        "Lama blokir otomatis",
    ),
    int(
        "amn.batas_sanggah_jam",
        ["24", "6", "72", "1"],
        "jam",
        false,
        "Batas waktu pembeli menyanggah \"Tidak Datang\"",
        "Waktu pembeli menyanggah tanda Tidak Datang",
    ),
    typed(
        "amn.tinjau_penyelesaian_persen",
        "PERCENT",
        ["70", "50", "95", "5"],
        Some("%"),
        false,
        "Tinjau pedagang bila penyelesaian di bawah",
        "Pedagang ditinjau Admin bila tingkat penyelesaian di bawah nilai ini",
    ),
    int(
        "amn.tinjau_min_pesanan",
        ["10", "5", "100", "1"],
        "kali",
        false,
        "…dengan minimal pesanan diterima",
        "…dengan minimal jumlah pesanan diterima (30 hari)",
    ),
    int(
        "amn.tampil_penyelesaian_min_pesanan",
        ["10", "1", "50", "1"],
        "kali",
        false,
        "Tampilkan \"% selesai\" setelah pesanan diterima sebanyak",
        "Tingkat penyelesaian baru ditampilkan ke pembeli setelah pedagang menerima minimal sekian pesanan; sebelumnya \"Pedagang baru\"",
    ),
    int(
        "otp.berlaku_menit",
        ["5", "2", "10", "1"],
        "menit",
        false,
        "Kode masuk berlaku selama",
        "Masa berlaku kode OTP",
    ),
    int(
        "otp.jeda_kirim_ulang_detik",
        ["60", "30", "300", "1"],
        "detik",
        false,
        "Jeda minta kode lagi",
        "Jeda sebelum boleh minta kode lagi",
    ),
    int(
        "otp.maks_kirim_per_jam",
        ["5", "3", "10", "1"],
        "kali",
        false,
        "Minta kode per jam (maks.)",
        "Maksimal permintaan kode per nomor per jam",
    ),
    int(
        "otp.maks_kirim_per_hari",
        ["10", "5", "20", "1"],
        "kali",
        false,
        "Minta kode per hari (maks.)",
        "Maksimal permintaan kode per nomor per hari",
    ),
    int(
        "otp.maks_salah_per_kode",
        ["5", "3", "10", "1"],
        "kali",
        false,
        "Salah kode sebelum kode hangus",
        "Kode hangus setelah salah sekian kali",
    ),
    int(
        "otp.kunci_menit",
        ["30", "15", "120", "1"],
        "menit",
        false,
        "Kunci nomor setelah terlalu sering salah, selama",
        "Lama nomor dikunci setelah terlalu banyak kode salah",
    ),
    SettingSeed {
        code: WA_ADMIN,
        value_type: "TEXT",
        default: "null",
        min: None,
        max: None,
        step: None,
        unit: None,
        public: true,
        label: "Nomor WhatsApp Admin",
        description: "Nomor WhatsApp bantuan Admin yang ditampilkan di aplikasi & pesan wa.me",
    },
];

/// Upsert 39 parameter (PLAN-01 §10.3). Menambah parameter yang belum ada dan menyegarkan
/// metadata (label, rentang, satuan) dari dokumen, tetapi **tidak** menimpa `value` yang sudah
/// berlaku — kecuali nilai masih JSON `null` (belum pernah diisi, mis. `kontak.wa_admin`).
#[seeder]
pub async fn settings() -> laravel::Result<()> {
    let wa_admin = wa_admin_value()?;

    for setting in &SETTINGS {
        let group = setting.code.split('.').next().unwrap_or_default();
        let default = match (setting.code, &wa_admin) {
            (WA_ADMIN, Some(value)) => value.as_str(),
            _ => setting.default,
        };

        db::query!(
            "INSERT INTO tbs_settings (
                 code, setting_group, label, description, value_type, value, default_value,
                 min_value, max_value, step, unit, is_public
             ) VALUES (
                 {setting.code}, {group}, {setting.label}, {setting.description},
                 {setting.value_type}, {default}::jsonb, {default}::jsonb,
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

/// Nomor WA Admin dari `.env` sebagai teks JSON, atau `None` bila belum diisi.
fn wa_admin_value() -> laravel::Result<Option<String>> {
    let number = laravel::config().section::<ContactSeed>().wa_admin.clone();
    let Some(number) = number.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };

    if !is_e164(&number) {
        return Err(laravel::Error::msg(
            "KONTAK_WA_ADMIN harus nomor E.164, mis. +62812xxxxxxx",
        ));
    }

    Ok(Some(serde_json::to_string(&number)?))
}

fn is_e164(number: &str) -> bool {
    let Some(digits) = number.strip_prefix('+') else {
        return false;
    };

    (8..=15).contains(&digits.len()) && !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit())
}

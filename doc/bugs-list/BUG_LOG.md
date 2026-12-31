# BUG_LOG — KAKI LIMA

Log bug append-only milik kl-qa. Satu bug per baris; detail di bawah tabel (anchor = ID).
Tingkat: Kritis / Tinggi / Sedang / Rendah. Status: Open / Fixed / Verified / Won't fix.
Temuan keamanan minimal Tinggi. Tidak ada nilai rahasia, IP server, atau password di log ini.

| ID | Tanggal | Rencana | Komponen | Judul | Langkah reproduksi (ringkas) | Harapan | Kenyataan | Tingkat | Status |
|---|---|---|---|---|---|---|---|---|---|
| BUG-001 | 2026-12-31 | PLAN-01 | devops / api (keamanan) | Trusted proxy tidak dikonfigurasi: di belakang Nginx semua klien terbaca satu IP | Lihat [detail](#bug-001) | Batas laju & throttle login dihitung per IP klien asli (§5.4, D-26) | `src/app.rs` tanpa `trust_proxies`; di belakang Nginx `request.ip()` = 127.0.0.1 untuk semua orang → batas jelajah tamu & throttle login jadi global | Tinggi | Diperbaiki — menunggu verifikasi QA |
| BUG-002 | 2026-12-31 | PLAN-01 | web (W04) | Antar nyala tanpa radius menyimpan 2,0 km tetap, bukan null | Lihat [detail](#bug-002) | Ongkir 0, radius **null** (pakai parameter) — U25 | `delivery_radius_km = 2.0` tersimpan (angka 2.0 ditulis tetap di kode) | Sedang | Diperbaiki — menunggu verifikasi QA |
| BUG-003 | 2026-12-31 | PLAN-01 | web (W08) | Nama kategori duplikat lolos bila beda spasi di tengah | Lihat [detail](#bug-003) | Ditolak "sudah dipakai" — U44, AT-09 | "Bakso  &  Mie Ayam" (spasi ganda) diterima sebagai kategori baru; spasi ganda tersimpan | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-004 | 2026-12-31 | PLAN-01 | api / log | WARN di setiap panggilan E10 & simpan W09 selama `kontak.wa_admin` belum diisi | Lihat [detail](#bug-004) | Nilai null yang sah (spec: `support_whatsapp` boleh null) tidak menghasilkan peringatan | 40 baris WARN "stored parameter value fails its rule code=kontak.wa_admin" dalam satu sesi uji | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-005 | 2026-12-31 | PLAN-01 | web (W04/W05) | Pesan WhatsApp §8.1 berakhir "WhatsApp Admin -." bila kontak Admin kosong | Lihat [detail](#bug-005) | Pesan memuat kontak Admin (U26) atau baris itu tidak ditampilkan | Teks "Butuh bantuan? WhatsApp Admin -." terkirim ke pedagang | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-006 | 2026-12-31 | PLAN-01 | db | Tabel framework memakai `timestamp without time zone` | Lihat [detail](#bug-006) | Semua kolom waktu `timestamptz` (U80, CLAUDE.md) | 10 kolom di `tbs_sessions`, `tbs_cache`, `tbs_cache_locks`, `tbs_jobs`, `tbs_failed_jobs`, `job_batches` bertipe `timestamp` | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-007 | 2026-12-31 | PLAN-01 | web (W09) | Pesan tolak W09 untuk "bukan angka" / pecahan tidak memuat rentang | Lihat [detail](#bug-007) | Pesan berisi rentang diizinkan (U50) | "Isi angka yang valid." / "Nilai harus kelipatan 1." tanpa rentang | Rendah | Diperbaiki — menunggu verifikasi QA |

---

### BUG-001

**Komponen:** `web/kakilima/src/app.rs` (`with_middleware`), `src/http/middleware/api.rs`, `src/http/handlers/admin/auth.rs`, `support::ip`.
**Rujukan:** PLAN-01 §5.4 (batas per IP, login Admin "email + IP"), D-25, D-26, §13.2 (Nginx mem-proxy ke 127.0.0.1:8000, `.env.example` baris SERVER_HOST), U95, U104; dokumentasi resmi Laravel Rust 0.5.0 `docs/deployment.md` ("Tell Laravel to trust it, so `request.ip()` returns the client's address") dan `docs/middleware.md#trusting-proxies`.

**Langkah reproduksi**
1. `grep -rn "trust_proxies" web/kakilima/src` → tidak ada hasil (tidak ada konfigurasi proxy tepercaya).
2. Jalankan server lokal, kirim 64× `GET /api/v1/areas?q=sukajadi` (header app sah, tanpa `X-Install-Id`) → permintaan ke-39 dst. 429 (batas IP bekerja untuk peer langsung).
3. Kirim lagi dengan `X-Forwarded-For: 203.0.113.7` / `X-Real-IP` / `Forwarded: for=...` → tetap 429: framework membuang header forwarded karena tidak ada proxy tepercaya (perilaku benar untuk lokal).
4. Akibatnya pada deploy rencana (§13.2: Nginx → 127.0.0.1:8000) setiap permintaan tercatat dari 127.0.0.1.

**Hasil:** di server, (a) batas jelajah tamu 60/menit & 2.000/hari per IP berlaku untuk **semua** pengguna sekaligus — satu klien (atau beban normal) membuat seluruh App Pembeli menerima 429 selama sisa hari; (b) kunci throttle login Admin `email|127.0.0.1` = per email saja → siapa pun bisa mengunci akun Admin dengan 5 percobaan salah (DoS login); (c) kolom IP di `tbh_audit_logs` selalu 127.0.0.1 sehingga jejak audit tidak berguna. E01/E02 (20/jam & 30/menit per IP) akan mewarisi masalah yang sama.
**Harapan:** `middleware.trust_proxies([...])` hanya untuk alamat Nginx lokal (bukan `"*"` bila port 8000 dapat dijangkau dari luar), plus uji bahwa header forwarded dari klien langsung tetap diabaikan.
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** env baru `TRUSTED_PROXIES` (section `config::proxies::Proxies`, daftar IP/CIDR dipisah koma) dipasang di `src/app.rs` lewat `try_trust_proxies`; kosong (bawaan) = tidak percaya siapa pun, nilai tidak valid = app gagal start. `.env.example` diberi komentar (server: `127.0.0.1`, Nginx wajib `proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;` — framework hanya membaca `X-Forwarded-For`). Test: `tests/trusted_proxies.rs` (tanpa konfigurasi `X-Forwarded-For`/`X-Real-IP`/`Forwarded` diabaikan; di belakang proxy tepercaya tiap klien punya batas sendiri; peer tak tepercaya tidak bisa memilih IP; throttle login & IP audit memakai IP klien; nilai tidak valid menghentikan start). Perlu tindak lanjut kl-devops: isi `TRUSTED_PROXIES=127.0.0.1` di `.env` server & cek konfigurasi Nginx.

### BUG-002

**Komponen:** `web/kakilima/src/http/handlers/admin/sellers.rs` fungsi `store` (`form.delivery_radius_km.unwrap_or(2.0)`).
**Rujukan:** PLAN-01 U25, §6.3 ("radius km (default parameter)"), parameter `pesanan.radius_antar_default_km`.

**Langkah reproduksi**
1. Masuk portal sebagai Admin, buka W04, isi isian wajib + foto lapak, nyalakan **Melayani antar**, biarkan ongkir & radius kosong, simpan.
2. `SELECT delivery_fee, delivery_radius_km FROM tbm_seller_profiles WHERE id = <baru>;`

**Hasil:** `delivery_fee = 0` (benar), `delivery_radius_km = 2.0` (data uji QA, profil id 1).
**Harapan:** `delivery_radius_km = NULL` agar lapak mengikuti parameter `pesanan.radius_antar_default_km` yang berlaku; dengan angka tetap, perubahan parameter oleh Super Admin tidak berpengaruh pada lapak ini, dan nilai 2.0 juga tidak membaca parameter sama sekali (props `radius_default` hanya dipakai di form).
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** `store` menyimpan radius hanya bila diisi (kosong → `NULL`). Form W04 tidak lagi terisi otomatis dengan nilai parameter (yang membuat radius tetap tersimpan); nilai parameter tampil sebagai placeholder + petunjuk "Kosongkan untuk ikut parameter (sekarang … km)". Test: `bug_002_delivery_without_a_radius_follows_the_parameter` (`tests/admin_sellers.rs`).

### BUG-003

**Komponen:** `web/kakilima/src/http/handlers/admin/categories.rs` (`name_taken`, `store`, `update`).
**Rujukan:** PLAN-01 U44, W08 "nama wajib unik", AT-09.

**Langkah reproduksi**
1. Masuk portal (Super Admin), W08 → Tambah kategori `bakso & mie ayam` → ditolak "sudah dipakai" (benar).
2. Tambah `Bakso  &  Mie Ayam` (dua spasi di sekitar `&`).

**Hasil:** diterima, toast "Kategori Bakso  &  Mie Ayam ditambahkan."; nama tersimpan dengan spasi ganda dan tampil hampir identik dengan kategori lama (di app dan form W04). (Kategori uji sudah dihapus lagi.)
**Harapan:** nama dinormalisasi (spasi beruntun → satu, seperti `domain::name::normalize` untuk nama pemilik/usaha) sebelum cek unik & simpan; duplikat ditolak.
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** `store`/`update` W08 memakai `name::normalize(.., CATEGORY_NAME)` (2–40) sebelum cek unik & simpan; `name_taken` membandingkan nama lama yang juga dinormalisasi di SQL (`lower(regexp_replace(btrim(name), '[[:space:]]+', ' ', 'g'))`) sehingga baris lama berspasi ganda tetap terdeteksi. Test: `bug_003_names_differing_only_in_inner_spaces_are_the_same` (`tests/admin_categories.rs`). Catatan untuk kl-db: index unik `tbm_categories_name_unique` masih `lower(name)` (tanpa normalisasi spasi) — cukup sebagai pengaman kasus huruf.

### BUG-004

**Komponen:** `web/kakilima/src/services/settings.rs` `current_set` (dipanggil `services/app_config.rs` dan handler W09).
**Rujukan:** spec 0.3.1 `AppInfo.support_whatsapp` (`string | null`, "null bila belum diisi"), seeder `settings` (nilai JSON null untuk `kontak.wa_admin` bila `KONTAK_WA_ADMIN` kosong), U97.

**Langkah reproduksi**
1. DB dev dengan `kontak.wa_admin` belum diisi (bawaan seeder bila env kosong).
2. Panggil `GET /api/v1/app-config` dengan `X-App-Id: CUSTOMER` beberapa kali; atau simpan parameter apa pun di W09.
3. Lihat log server.

**Hasil:** setiap permintaan menulis `WARN ... stored parameter value fails its rule code=kontak.wa_admin error="value has the wrong type"` (40 baris dalam sesi uji ini). E10 dipanggil setiap app dibuka, jadi di produksi log akan dibanjiri peringatan palsu dan peringatan asli tertutup.
**Harapan:** nilai null "belum diisi" diperlakukan sebagai keadaan sah (tanpa WARN); WARN hanya untuk nilai tersimpan yang benar-benar melanggar aturan.
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** `ParamSpec::is_unset` (null/teks kosong untuk parameter tanpa default, yaitu `kontak.wa_admin`) dilewati tanpa WARN; pembacaan dipisah ke `services::settings::read_values` (mengembalikan daftar nilai rusak) dan `current_set` hanya mencatat WARN untuk daftar itu. Test: `bug_004_an_empty_contact_is_unset_not_broken` (unit, `domain::params`) dan `bug_004_an_unfilled_admin_contact_is_not_a_broken_value` (`tests/admin_settings.rs`, termasuk nilai rusak sungguhan tetap dilaporkan).

### BUG-005

**Komponen:** `web/kakilima/src/services/sellers.rs` `whatsapp_message`.
**Rujukan:** PLAN-01 §8.1, U26 ("... kontak Admin").

**Langkah reproduksi**
1. `kontak.wa_admin` belum diisi.
2. Daftarkan pedagang lewat W04 → halaman sukses → lihat pesan WhatsApp.

**Hasil:** baris terakhir pesan: `Butuh bantuan? WhatsApp Admin -.` — membingungkan pedagang awam (PR-01..05).
**Harapan:** baris kontak disembunyikan bila kosong, atau tombol "Kirim lewat WhatsApp" menampilkan peringatan agar Super Admin mengisi `kontak.wa_admin` di W09 dulu.
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** bila `kontak.wa_admin` kosong/tidak valid, baris terakhir menjadi "Butuh bantuan? Balas pesan ini." (pesan dikirim dari WhatsApp Admin sendiri, jadi membalas = menghubungi Admin); bila terisi tetap "Butuh bantuan? WhatsApp Admin 0811-….". Test: `bug_005_the_whatsapp_message_reads_well_without_an_admin_contact` (`tests/admin_sellers.rs`). Varian teks ini perlu dicatat di PLAN-01 §8.1 (kl-system-analyst).

### BUG-006

**Komponen:** migrasi bawaan framework `0001_01_01_000001..000003` (`table.timestamp(...)`).
**Rujukan:** PLAN-01 U80, CLAUDE.md ("Tipe: `timestamptz` (UTC)"), §5.0.

**Langkah reproduksi:** `SELECT table_name, column_name FROM information_schema.columns WHERE table_schema='public' AND data_type LIKE 'timestamp without%';`
**Hasil:** `tbs_sessions.last_activity`, `tbs_cache.expiration`, `tbs_cache_locks.expiration`, `tbs_jobs.reserved_at/available_at/created_at`, `tbs_failed_jobs.failed_at`, `job_batches.created_at/cancelled_at/finished_at`. Saat ini aman karena `SHOW TimeZone` = UTC pada koneksi app, tetapi bergantung pada pengaturan sesi DB.
**Harapan:** `timestamptz`, atau pengecualian tabel framework dicatat resmi di PLAN-01 §5.0 (seperti D-08 untuk nama tabel).
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** migrasi forward-only baru `2026_12_31_000100_alter_framework_timestamps_to_timestamptz` mengubah ke-10 kolom ke `timestamptz` (`USING … AT TIME ZONE 'UTC'`), tanpa superuser. Aman karena driver PostgreSQL 0.5.0 membaca/menulis kolom itu sebagai `Timestamp` dan menerima `TIMESTAMP` maupun `TIMESTAMPTZ`. Sudah dijalankan di DB dev lokal (`migrate`: 1 migration ran). Test: `tests/framework_tables.rs` (tidak ada kolom `timestamp without time zone`; cache database + kunci kedaluwarsa, sesi database portal, hitung antrian database tetap berjalan).

### BUG-007

**Komponen:** `web/kakilima/src/http/handlers/admin/settings.rs` (`value_json`, pesan langkah dari `domain::params`).
**Rujukan:** PLAN-01 U50 ("Ditolak dengan pesan berisi rentang diizinkan").

**Langkah reproduksi:** W09 → `pesanan.batas_respons_menit` → isi `abc` (atau kosong) dengan alasan → simpan; ulangi dengan `5.5`.
**Hasil:** `abc`/kosong → "Isi angka yang valid."; `5.5` → "Nilai harus kelipatan 1." Keduanya tanpa rentang 2–30 menit. (Min−1 / maks+1 sudah benar: "Nilai harus antara 2 dan 30 menit.")
**Harapan:** semua penolakan nilai menyebut rentang diizinkan, mis. "Isi angka bulat 2–30 menit."
**Perbaikan (kl-api, 2026-12-31) — menunggu verifikasi QA:** isian kosong/bukan angka memakai pesan domain "Isi dengan angka. Nilai harus antara 2 dan 30 menit." (juga hari/jam kosong → pesan rentang); salah langkah → "Isi angka bulat antara 2 dan 30 menit." (langkah 1) atau "Nilai harus kelipatan 0,5 antara 1 dan 10 km."; jam → "Jam harus kelipatan 30 menit. Pilih antara …". Test: `bug_007_every_number_rejection_names_the_range` (unit, semua parameter angka di katalog) dan `bug_007_unreadable_and_fractional_values_name_the_range` (`tests/admin_settings.rs`).

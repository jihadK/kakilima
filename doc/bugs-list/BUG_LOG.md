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
| BUG-008 | 2027-01-02 | PLAN-02a | api / media (W13, W15) | File JPG rusak (terpotong) diterima; salinan publik sebagian besar abu-abu | Lihat [detail](#bug-008) | Ditolak 422 "Foto tidak bisa dibaca. Coba foto lain." (AT2-27, U2-02) | Produk & foto lapak tersimpan dengan salinan 640/160 yang abu-abu (yang sampai ke pembeli) | Sedang | Diperbaiki — menunggu verifikasi QA |
| BUG-009 | 2027-01-02 | PLAN-02a | api / web (keamanan, U2-56) | `GET /media/stall/` (folder) menjawab 500 dengan halaman debug yang memuat path disk | Lihat [detail](#bug-009) | 404 untuk folder di bawah `/media/`, tanpa detail server | 500 "can't read `.\storage/app/public/media\stall`: Access is denied" (path lokal bocor saat `APP_DEBUG`) | Tinggi | Diperbaiki — menunggu verifikasi QA |
| BUG-010 | 2027-01-02 | PLAN-02a | web (W15) | Setelah Simpan berhasil, formulir W15 tetap "ada perubahan" | Lihat [detail](#bug-010) | Kaki "Semua perubahan tersimpan.", tombol Simpan mati, tanpa titik kuning di tab | "{n} perubahan belum disimpan", tombol aktif, pindah tab memunculkan "Tinggalkan tanpa menyimpan?" padahal sudah tersimpan | Sedang | Diperbaiki — menunggu verifikasi QA |
| BUG-011 | 2027-01-02 | PLAN-02a | api / db (W14) | Daerah & nama tempat otomatis W14 tidak pernah terisi | Lihat [detail](#bug-011) | Kelurahan/kecamatan terdekat mengisi daerah & nama "Dekat …" (AT2-14) | `/admin/areas/nearest` selalu `{"data":null}` (juga untuk Sukajadi/Yogyakarta); tempat baru bernama "Tempat jualan 1", `area_code` kosong | Sedang | Diperbaiki — menunggu verifikasi QA |
| BUG-012 | 2027-01-02 | PLAN-02a | web (AdminLayout) | Lebar 1024: sidebar tidak ke mode ikon, tombol "Daftarkan pedagang" menutupi menu | Lihat [detail](#bug-012) | ≤ 1099 px sidebar mode ikon (SPEC-PLAN-02-admin "Tablet", PLAN-01); semua menu terjangkau | Sidebar tetap 248 px; di 1024×640 tombol menutupi "Akun Admin", "Keluar" tidak terjangkau (sidebar `overflow: hidden`) | Sedang | Diperbaiki — menunggu verifikasi QA |
| BUG-013 | 2027-01-02 | PLAN-02a | web (W13) | Geser Tersedia saat stok 0 hanya memberi toast "Belum tersimpan. Coba lagi." | Lihat [detail](#bug-013) | Pesan alasan dari server "Stok masih 0. Isi jumlah stok dulu." (PR-05) | Toast umum yang menyuruh mencoba lagi (akan gagal lagi) | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-014 | 2027-01-02 | PLAN-02a | web (W14) | Dialog hapus tempat utama menyebut calon utama yang salah | Lihat [detail](#bug-014) | Nama di dialog = tempat yang dijadikan utama oleh server (AT2-15) | Dialog: "QA touch menjadi tempat utama."; server menjadikan "QA Tempat 10" (toast benar) | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-015 | 2027-01-02 | PLAN-02a | api (W13, W14) | Simpan tanpa perubahan tetap menulis audit & notifikasi gabungan | Lihat [detail](#bug-015) | Tidak ada baris audit/notifikasi bila tidak ada yang berubah (atau Simpan mati seperti W15) | `product.update` / `spot.update` dengan before = after; notifikasi "Admin mengubah dagangan" terpicu | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-016 | 2027-01-02 | PLAN-02a | api (audit) | Aksi audit `schedule.replace` tidak pernah ditulis | Lihat [detail](#bug-016) | Simpan jadwal → `schedule.replace` (PLAN-02 §6, SPEC "Aksi tulis") | Jadwal hanya tercatat di dalam `spot.create`/`spot.update` | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-017 | 2027-01-02 | PLAN-02a | web (W14) | Kartu tempat "Sedang dipakai" tetap menulis "Belum pernah dipakai" | Lihat [detail](#bug-017) | "Dipakai sejak {jam} WIB hari ini" (SPEC W14 "Terakhir dipakai"); dialog 409 menyebut "sejak {jam}" | "Sedang dipakai" + "Belum pernah dipakai" di kartu yang sama; dialog 409 tanpa jam | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-018 | 2027-01-02 | PLAN-02a | web (W13) | Pesan error harga tetap tampil setelah saran "Maksud Anda" diklik | Lihat [detail](#bug-018) | Error isian hilang/diperbarui saat nilai diperbaiki | "Harga Rp100 sampai Rp10.000.000." tetap di bawah "50.000" sampai dikirim ulang | Rendah | Diperbaiki — menunggu verifikasi QA |
| BUG-019 | 2027-01-02 | PLAN-02a | api (W15) | Nilai enum tidak sah memberi pesan bawaan framework | Lihat [detail](#bug-019) | "Pilih tipe lapak." / "Pilih zona waktu." (SPEC W15 pesan error) | "Pilihan seller type tidak valid." / "Pilihan timezone tidak valid." | Rendah | Diperbaiki — menunggu verifikasi QA |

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

---

*Uji PLAN-02a portal Admin (commit 8c33042, 107e79a) — kl-qa, 2027-01-01/02, server lokal `cargo run -- serve` + Edge headless (CDP) + klien HTTP sesi cookie. Data uji dibuat di lapak #6 (Martabak Bang Jago), #53/#54 (demo_sesi), lalu dikembalikan.*

### BUG-008

**Komponen:** `src/services/media.rs` (`render`: `image` crate / zune-jpeg mendekode JPEG terpotong dengan toleran).
**Rujukan:** PLAN-02 AT2-27 ("Gagal membuat salinan → 422 `errors.photo` 'Foto tidak bisa dibaca. Coba foto lain.'"), U2-02, U2-19.

**Langkah reproduksi**
1. Buat file dari 3.000 byte pertama JPG 800×600 yang sah (`head -c 3000 asli.jpg > terpotong.jpg`).
2. W13: `POST /admin/sellers/{id}/products` multipart `name`, `price`, `photos[]=terpotong.jpg` — atau W15 `stall_photo=terpotong.jpg`.

**Hasil:** 302 sukses ("… ditambahkan"), foto tersimpan; salinan `_640.jpg` 640×480 hanya berisi pita atas gambar, sisanya abu-abu rata (bukti: `scratchpad/qa-p02a/shots/truncated-copy-640.jpg`, baris "QA HTTP" di `shots/w13-1024.png`). Untuk foto lapak, salinan abu-abu inilah yang tampil di E30/E31.
**Pembanding yang benar:** file teks berekstensi .jpg → "bukan foto JPG, PNG, atau WEBP." (OK); SVG berekstensi .png → ditolak (OK); 6 MB → "lebih dari 5 MB" (OK).
**Harapan:** dekoder dijalankan ketat (mis. periksa marker EOI/galat dekode dan tolak bila data habis sebelum semua scan) → 422 dengan pesan AT2-27. Tambah test unit dengan JPEG terpotong.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** `services::media::render` kini mendekode JPEG sekali lagi dengan zune-jpeg **mode ketat** (`check_jpeg_complete`; crate `zune-jpeg`/`zune-core` sudah ada di `Cargo.lock` lewat `image`, kini dipakai langsung). Data scan terpotong/rusak → `PhotoError::Unreadable` → 422 "Foto tidak bisa dibaca. Coba foto lain." (AT2-27) tanpa file tersimpan. PNG/WEBP terpotong memang sudah gagal di dekodernya (kini dikunci test). Berlaku untuk semua jalur yang membuat salinan publik: W13 tambah/ubah/+Foto, W14 foto tempat, W15 foto lapak (original privat dihapus lagi bila salinan gagal), dan nanti E40–E47. Test: unit `truncated_photos_are_refused` (JPEG dipotong di 3.000 byte, separuh, dan tanpa EOI; PNG & WEBP separuh) dan `bug_008_a_truncated_jpeg_is_refused_everywhere` (`tests/admin_lapak.rs`, W13/W14/W15; JPEG utuh tetap diterima). Risiko: mode ketat juga menolak JPEG yang cacat ringan (mis. byte sisipan antar-header); belum diuji dengan sampel foto HP nyata — mohon QA mencoba beberapa foto kamera HP Android.

### BUG-009

**Komponen:** mount disk `media` (`src/config/filesystems.rs`, `LocalDisk::new("storage/app/public/media").mount("/media")`), penanganan galat `laravel::storage::local`.
**Rujukan:** PLAN-02 U2-56 ("Semua 404/403 … listing folder `/media/` mati"), D2-11, RK2-12.

**Langkah reproduksi:** `curl -i http://127.0.0.1:8000/media/stall/` (juga berlaku untuk `/media/products/`, `/media/spots/` bila foldernya ada).
**Hasil:** HTTP 500; dengan `APP_DEBUG` aktif halaman galat berjudul "can't read `.\storage/app/public/media\stall`: Access is denied. (os error 5)" (path disk server ikut tampil). Log: `ERROR … path="/media/stall" laravel::errors: can't read …`. Tidak ada daftar isi folder yang bocor, dan path traversal (`/media/../private/…`, `%2e%2e`, `..%2f`, `..%5c`), `/storage/…`, `/private/…`, `/sellers/stall/…`, `/.env` semuanya 404.
**Harapan:** folder/permintaan yang bukan file → 404 tanpa detail. Catatan: di produksi D2-11 Nginx melayani `/media/` langsung, tetapi bila permintaan sampai ke app (mis. S3 belum dipasang, konfigurasi Nginx salah) 500 + detail path tetap terjadi. Dicatat Tinggi sesuai aturan "temuan keamanan minimal Tinggi"; dampak nyata = kebocoran info path + galat server, bukan kebocoran foto privat.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** middleware global baru `files_only_on_mounts` (`src/http/middleware/media.rs`, dipasang di `src/app.rs`): untuk GET/HEAD ke mount disk lokal mana pun (`/media`, `/storage`, `/storage/private/local`) path dinormalkan seperti framework (percent-decode, segmen kosong/`.` dibuang, mount terpanjang menang); akar mount atau folder (`directory_exists`) → 404 polos sebelum file server jalan. Bila file server tetap menghasilkan 5xx untuk path di mount, dicatat WARN (nama disk + status saja, tanpa path) dan dijawab 404. Penyebab: di Windows membuka folder gagal "Access is denied" (bukan NotFound) → 500; di Linux framework sudah 404. Diuji di port 8091 (build sendiri, dihentikan setelahnya) dengan `APP_DEBUG=true` **dan** `false`: `/media/stall/`, `/media/`, `/media/products/`, `/storage/media/stall/`, file tak ada → semua 404, tidak ada teks path/"os error" di badan. Perilaku umum framework (docs `errors.md`): `APP_DEBUG=false` → 500 apa pun hanya "Server Error"; `APP_DEBUG=true` → halaman debug lengkap (pesan, rantai sebab, request) — karena itu `APP_DEBUG` wajib `false` di server mana pun. Test: `bug_009_folders_under_the_mounts_are_not_found` (11 varian termasuk `/media/stall%2F`, `/media/./stall/`, `/storage/private/local/…`; file sah tetap 200).

### BUG-010

**Komponen:** `resources/js/pages/Admin/Sellers/Settings.tsx` (`useForm` dengan `preserveState: true`; nilai awal form tidak diperbarui dari `settings` baru setelah redirect).
**Rujukan:** SPEC-PLAN-02-admin W15 "Kaki formulir menempel", keadaan "Normal"/"Tersimpan".

**Langkah reproduksi:** W15 → ubah satu isian (mis. nyalakan "Melayani antar") → Simpan Perubahan → toast "Pengaturan lapak disimpan…" → klik tab "Dagangan".
**Hasil:** kaki tetap "1 perubahan belum disimpan", tombol Simpan tetap aktif, titik kuning di tab, dan dialog "Tinggalkan tanpa menyimpan? 1 perubahan di Pengaturan lapak belum disimpan dan akan hilang." muncul (bukti: `shots/w15-after-save-still-dirty.png`, `shots/w15-leave-dialog-after-save.png`). Admin bisa mengira perubahan hilang atau menyimpan dua kali (audit ganda).
**Harapan:** setelah sukses, `form.setDefaults()` dari `settings` terbaru (atau muat ulang tanpa `preserveState`) → "Semua perubahan tersimpan.", tombol mati.

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** `Settings.tsx`: setelah props `settings` baru (simpan / Muat data terbaru) formulir memakai `setDefaults(fresh)` + `setData(fresh)`. Sebelumnya `reset()` membaca nilai bawaan lama (closure render sebelumnya) sehingga isian kembali ke nilai sebelum simpan. Diuji di :8001: ubah kontak → Simpan → "Semua perubahan tersimpan.", tombol mati, klik tab Dagangan langsung pindah tanpa dialog; data dikembalikan seperti semula.

### BUG-011

**Komponen:** `src/services/spots.rs` `nearest_village` / `guess_area` (hanya `level = 'KELURAHAN' AND lat IS NOT NULL`).
**Rujukan:** PLAN-02 AT2-14 ("server memberi nama kelurahan terdekat … Server juga mengisi `area_code` dari kelurahan/kecamatan terdekat"), SPEC W14 isian Daerah & Nama tempat, KPT-148.

**Langkah reproduksi:** `SELECT level, count(*), count(lat) FROM tbm_areas GROUP BY level` → KELURAHAN 83.762 baris, 0 berkoordinat (KECAMATAN 7.285 semua berkoordinat). `GET /admin/areas/nearest?lat=-6.8902&lng=107.5960` (Sukajadi) / `-7.7712,110.3778` / `-5.1477,119.4327` → semua `{"data":null}`. Di W14 tambah tempat tanpa nama → tersimpan "Tempat jualan 1", `area_code` null, isian Daerah kosong.
**Harapan:** cadangan ke kecamatan terdekat (yang punya koordinat) untuk `area_code` dan nama otomatis "Dekat {kecamatan}", atau data koordinat kelurahan dilengkapi. Dampak: semua tempat dari W14 (dan nanti dari GPS bila memakai fungsi yang sama) tanpa daerah, pembeli melihat `area_label: null`.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** dicek di DB dev: `tbm_areas` KELURAHAN 83.762 baris, **0** berkoordinat; KECAMATAN 7.285/7.285, KABKOTA 514/514, PROVINSI 38/38 berkoordinat (centroid `cahyadsn/wilayah_boundaries`, lihat `database/seeders/README.md`). Tidak ada data yang dikarang. `services::spots::resolve_area` kini rantai: (1) kelurahan terdekat ≤ 5 km → "Dekat {kelurahan}" (otomatis aktif begitu titik kelurahan diimpor); (2) daerah tempat lain milik lapak yang sama ≤ 1 km → `area_code` itu, nama "Tempat jualan {n}"; (3) kecamatan terdekat ≤ 10 km → "Dekat {kecamatan}"; (4) tidak ada → `area_code` null, "Tempat jualan {n}". Saringan bounding box + jarak haversine. Dipakai W14 Tambah Tempat dan `GET /admin/areas/nearest?lat=&lng=&seller=` (param `seller` opsional baru; respons mendapat `source`: `KELURAHAN`/`TEMPAT_LAIN`/`KECAMATAN`; didokumentasikan di SPEC "Kontrak props"). Test: `bug_011_the_automatic_area_falls_back_to_district_and_own_spots`. **Tindak lanjut data (terpisah, kl-db + pemilik):** impor titik pusat kelurahan (`wilayah_boundaries` `db/kel/**`, asal poligon perlu dikonfirmasi) atau sumber koordinat wilayah resmi lain — centroid kecamatan bisa salah di dekat batas kecamatan.

### BUG-012

**Komponen:** AdminLayout (sidebar lengket, kartu/tombol "Daftarkan pedagang" di bawah menu).
**Rujukan:** SPEC-PLAN-02-admin "Tablet & aksesibilitas" ("≤ 1099 px sidebar mode ikon (PLAN-01)"); catatan kl-web soal kartu promo di 1024.

**Langkah reproduksi:** buka `/admin/sellers/6/products` pada viewport 1024×640 dan 1024×560.
**Hasil:** sidebar tetap lebar 248 px (bukan mode ikon). Tombol "Daftarkan pedagang" (posisi tetap di bawah sidebar) menumpuk di atas menu: 1024×640 menutupi "Akun Admin"; 1024×560 menutupi "Parameter"; "Keluar" berada di bawah tombol dan tidak bisa digulir (`overflow-y: hidden`, `scrollHeight = clientHeight`). Di 1024×768 dan 1440×900 belum bertumpuk. Bukti: `shots/sidebar-1024x640.png`, `shots/w13-1024.png` (kolom Aksi W13 ikut menumpuk tiga baris karena ruang sempit).
**Harapan:** mode ikon di ≤ 1099 px, atau sidebar bisa digulir dan tombol berada dalam alur (bukan menimpa menu).

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** AdminLayout mode ikon di < 1100 px (token `--spacing-sidebar-mini`, varian `max-desk`, CSS di akhir `app.css` tanpa layer agar menang atas utilitas): logo saja, ikon 56 px dengan `title`, label tetap untuk pembaca layar, lencana Verifikasi di pojok ikon, grup Pedagang/Pengaturan menjadi tautan ke halaman pertamanya, kartu promo diganti tombol "+" 56 px (seperti mockup 22/25). Di layar pendek (< 720 px) tombol "Daftarkan pedagang" di kaki sidebar lebar disembunyikan (menu sudah memuat tautannya). Diuji 1024×640, 1024×768, 1440×900, 1440×640: tidak ada menu yang tertutup, "Keluar" terjangkau. Tombol ciutkan manual di desktop (mockup) belum dibuat.

### BUG-013

**Komponen:** `pages/Admin/Sellers/Products.tsx` `toggleAvailability` → `onError` selalu menampilkan "Belum tersimpan. Coba lagi."
**Langkah reproduksi:** produk dengan hitung stok nyala & stok 0 (Habis otomatis) → geser sakelar ke Tersedia.
**Hasil:** sakelar kembali ke Habis + toast "Belum tersimpan. Coba lagi." Server sebenarnya mengembalikan `errors.is_available = "Stok masih 0. Isi jumlah stok dulu."` (dicek lewat HTTP). Admin disuruh mencoba ulang, padahal akan gagal lagi.
**Harapan:** tampilkan pesan dari server (pesan umum hanya untuk galat jaringan).

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** `toggleAvailability`: pesan dari server ditampilkan — `errors.is_available` (atau error field pertama), atau `flash.problem.message` bila server tidak mengirim toast sendiri; pesan umum hanya untuk galat jaringan ("Belum tersimpan. Periksa koneksi lalu coba lagi."). Diuji: stok 0 → toast "Stok masih 0. Isi jumlah stok dulu.", sakelar kembali ke Habis.

**Perbaikan sisi server (kl-api, 2027-01-02) — menunggu verifikasi QA:** server sudah benar; bentuknya kini dikunci test dan didokumentasikan di SPEC "Kontrak props": error validasi Inertia `errors.is_available = "Stok masih 0. Isi jumlah stok dulu."` (padanan 422 `DATA_TIDAK_VALID`), tanpa flash `problem`/toast; halaman membaca `errors.is_available` lebih dulu lalu `flash.problem.message`. Test: `bug_013_available_with_zero_stock_names_the_reason` (lulus juga sebelum perubahan — ini uji kontrak, bukan perbaikan kode).

### BUG-014

**Komponen:** W14 dialog Hapus (`SpotPanel`/`Spots.tsx`, penentuan calon utama di klien) vs `services::spots::delete`.
**Rujukan:** AT2-15 ("tempat dengan `last_used_at` terbaru menjadi utama"), SPEC W14 "Hapus tempat biasa".
**Langkah reproduksi:** lapak dengan 10 tempat, semua `last_used_at` null; hapus tempat utama.
**Hasil:** dialog "QA touch menjadi tempat utama."; setelah hapus, toast & DB: "QA Tempat 10 menjadi tempat utama" (bukti `shots/w14-hapus-utama-dialog.png`).
**Harapan:** klien & server memakai aturan seri yang sama (mis. `last_used_at` desc, lalu `created_at` desc/id), atau nama dikirim server.

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** Dialog hapus tempat utama memakai prop server `primary_successor_id` (W14, opsional/nullable di tipe). Tanpa prop (server lama) dialog tidak menyebut nama, hanya "Tempat yang paling baru dipakai menjadi tempat utama."; `null` = tidak ada calon. Diuji dengan props disuntik di browser (server belum mengirim prop saat uji): nama di dialog = `primary_successor_id`, bukan tempat pertama di daftar. Perlu diuji ulang setelah kl-api selesai.

**Perbaikan sisi server (kl-api, 2027-01-02) — menunggu verifikasi QA:** prop halaman W14 `primary_successor_id: number | null` = `services::spots::primary_successor`, memakai `domain::spots::next_primary` yang sama dengan Hapus (`last_used_at` terbaru → `created_at` terbaru → id terbesar) atas daftar tanpa tempat utama. Test: `bug_014_the_primary_successor_matches_the_delete` (3 tempat tanpa `last_used_at`; prop = tempat yang menjadi utama setelah hapus).

### BUG-015

**Komponen:** `services::catalog::update`, `services::spots::update` (tidak membandingkan before/after).
**Langkah reproduksi:** W13 buka "Ubah" → langsung Simpan tanpa mengubah apa pun (sama untuk W14 "Simpan Tempat").
**Hasil:** toast "… disimpan.", `tbh_audit_logs` `product.update` dengan `before` = `after` (audit #67 sesi uji), `updated_by_admin_at` diperbarui (tag "Diubah Admin" muncul) dan notifikasi gabungan "Admin mengubah dagangan" ikut terpicu/diperbarui.
**Harapan:** tanpa perubahan → tidak ada audit/notifikasi (cukup toast), atau tombol Simpan mati seperti W15.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** `catalog::update` (isian + rencana foto sama), `spots::update` (nama, titik dibulatkan 7 desimal, patokan, alamat, daerah, utama, foto, jadwal sebagai himpunan) dan `stall_settings::update` (identitas, pengaturan, foto) membandingkan sebelum/sesudah; bila sama → sukses tanpa menulis apa pun (tanpa audit, tanpa `updated_by_admin_at`/`updated_at`/`settings_updated_at`, tanpa notifikasi gabungan). Toast W13/W14 tetap "{nama} disimpan."; W15 kini "Tidak ada perubahan." (`stall_settings::update` mengembalikan `bool`). Test: `bug_015_saving_without_changes_has_no_side_effects` (W13, W14 dengan jam ditulis beda format "0600" vs "06.00", W15 simpan kedua dengan isian sama).

### BUG-016

**Komponen:** `services::spots` (aksi audit).
**Rujukan:** PLAN-02 §6 daftar aksi audit (`schedule.replace`), SPEC "Aksi tulis" ("Jadwal dikirim bersama (satu simpan) → `schedule.replace`").
**Hasil:** setelah tambah/ubah jadwal hanya ada `spot.create` / `spot.update` (jadwal ada di `changes.schedules`). Query `WHERE action = 'schedule.replace'` = 0 baris. Isi jejak tetap lengkap; yang berbeda nama aksi, sehingga saringan/laporan audit berbasis aksi tidak menemukan perubahan jadwal.
**Harapan:** tulis `schedule.replace` saat jadwal berubah, atau perbarui PLAN-02 §6/SPEC bila keputusan tim memang menggabungkan.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** disamakan dengan SPEC/PLAN-02 §6 (tanpa mengubah SPEC): `schedule.replace` (dengan `changes.spot_id`, `before`, `after`) ditulis saat **tambah** tempat berjadwal (di samping `spot.create`) — sebelumnya hanya di jalur ubah, itu sebabnya uji QA (yang menambah tempat) menemukan 0 baris — dan saat ubah bila jadwal berubah (perbandingan kini tidak peka urutan). `spot.update` hanya ditulis bila isian tempat berubah, jadi ubah jadwal saja = `schedule.replace` saja. Tag "Diubah Admin" tempat kini membaca `spot.*` **dan** `schedule.*` (`lapak::admin_marks` menerima beberapa prefiks). Test: `bug_016_schedule_saves_are_audited_as_schedule_replace`.

### BUG-017

**Komponen:** W14 kartu tempat (`Spots.tsx`), dialog 409.
**Langkah reproduksi:** `db:seed demo_sesi` → `/admin/sellers/54/spots` (Gorengan Bu Euis, Mangkal di "Depan Minimarket Sukajadi").
**Hasil:** kartu bertag "Sedang dipakai" tetapi baris waktu "Belum pernah dipakai" (`last_used_at` null dari seeder). Dialog 409 setelah Hapus: "… sedang dipakai pedagang untuk mangkal." tanpa "sejak {jam}". Server sudah benar menolak (409 → dialog, data tidak berubah).
**Harapan:** bila `is_current`, tampilkan "Dipakai sejak {jam} WIB hari ini" (jam dari sesi/posisi live) dan jam yang sama di dialog (SPEC W14).

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** Kartu `is_current` tidak lagi menulis "Belum pernah dipakai": "Dipakai sejak {jam} {zona} hari ini" dari `in_use_since` (per tempat `spots[].in_use_since`, atau prop halaman `in_use_since`), atau "Sedang dipakai sekarang" bila jam belum dikirim. Dialog 409 membaca tempat dari props terbaru dan menyebut "sejak {jam}". Diuji dengan seller 54 (tanpa prop: "Sedang dipakai sekarang") dan props disuntik ("sejak 09.05 WIB hari ini" di kartu & dialog 409). Perlu diuji ulang setelah kl-api selesai.

**Perbaikan sisi server (kl-api, 2027-01-02) — menunggu verifikasi QA:** `spots[].in_use_since: string (ISO) | null` — untuk tempat `is_current`: `last_used_at` tempat bila ≥ `started_at` sesi berjalan, selain itu `started_at` sesi; tempat lain `null`. `last_used_at` tempat yang sedang dipakai tidak lagi `null`/lebih lama dari `in_use_since` (juga dipakai `primary_successor_id`). Prop halaman `in_use_since` **tidak** dibuat (hanya per item, sesuai permintaan koordinator). Test: `bug_017_the_spot_in_use_has_in_use_since` (sesi mulai 45 menit lalu, `last_used_at` dikosongkan seperti `demo_sesi`). Catatan kl-db: seeder `demo_sesi` sebaiknya mengisi `last_used_at` tempat yang dipakai.

### BUG-018

**Komponen:** `pages/Admin/Sellers/Products.tsx` (tambah cepat) & `ProductPanel.tsx`.
**Langkah reproduksi:** tambah cepat, harga `50` → Enter → error "Harga Rp100 sampai Rp10.000.000." → klik "Maksud Anda Rp50.000?".
**Hasil:** isian berubah ke `50.000` tetapi pesan merah lama tetap tampil sampai dikirim ulang (bukti `shots/w13-err-50.png`).
**Harapan:** `clearErrors('price')` saat nilai diubah/saran dipilih.

**Perbaikan (kl-web, 2027-01-02) — menunggu verifikasi QA:** Tambah cepat (`Products.tsx`) dan panel (`ProductPanel.tsx`): `clearErrors('price')` saat harga diketik dan saat saran "Maksud Anda" diklik (fokus kembali ke isian harga). Diuji: 50 → error → klik saran → isian 50.000, pesan merah hilang.

### BUG-019

**Komponen:** `http/handlers/admin/seller_settings.rs` `SettingsForm` (enum `SellerType`/`SellerTimezone` gagal di deserialisasi sebelum aturan `one_of(...).message(...)`).
**Langkah reproduksi:** `PATCH /admin/sellers/6/settings` dengan `seller_type=X` atau `timezone=UTC` (hanya lewat permintaan buatan; UI tidak bisa mengirimnya).
**Hasil:** `errors.seller_type = "Pilihan seller type tidak valid."`, `errors.timezone = "Pilihan timezone tidak valid."` (nama field mentah).
**Harapan:** "Pilih tipe lapak." / "Pilih zona waktu." sesuai tabel pesan SPEC W15.

**Perbaikan (kl-api, 2027-01-02) — menunggu verifikasi QA:** `SettingsForm` membaca `seller_type`, `timezone`, `timezone_source` sebagai teks sehingga nilai asing sampai ke `one_of(...)` dengan pesan SPEC: "Pilih tipe lapak." / "Pilih zona waktu." (`timezone_source` asing juga "Pilih zona waktu."); setelah lolos validasi diubah ke enum. Test: `bug_019_bad_type_and_zone_use_the_spec_messages`.
